//! I2C1 主机/从机驱动（主机实现 `embedded-hal 1.0` 的 `I2c`）。
//!
//! - `fSCL = PCLK / 8 / (BRR + 1)`，`BRR = (PCLK>>3)/fSCL - 1`。
//! - `CR.SI` 是事件标志，硬件置 1，软件**写 0 清除**；
//!   `STA` 置 START 前需要先写 0 再写 1；`STO` 置 STOP 时同时清 `STA`。
//! - `STAT` 状态码沿用标准 51 兼容状态机（0x08/0x10/0x18/0x28/0x40/0x50/0x58 ...）。
//! - 复用引脚：SDA/SCL 在部分引脚是 AFR=2、另一部分是 AFR=4，全部用开漏输出。

use crate::gpio::{Pin, PA, PB};
use crate::pac::common::Modify as _;
use crate::pac::{self, common::RegisterValue};
use crate::rcc::{self, Clocks, Peripheral};
use crate::time::Hertz;

pub use crate::pac::common::{Read, Write};

/// I2C 错误。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// 地址或数据无应答。
    NoAcknowledge,
    /// 仲裁丢失。
    ArbitrationLost,
    /// 总线异常 / 未知状态码。
    Bus,
    /// 等待超时（未接硬件时常见）。
    Timeout,
}

impl embedded_hal::i2c::Error for Error {
    fn kind(&self) -> embedded_hal::i2c::ErrorKind {
        embedded_hal::i2c::ErrorKind::Other
    }
}

/// I2C 配置。
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub frequency: Hertz,
    /// 等待 SI 的循环上限，避免没有从机/没有上拉时死等。
    pub timeout: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            frequency: Hertz::khz(100),
            timeout: 100_000,
        }
    }
}

/// SDA 引脚映射。
pub trait SdaPin: Sized {
    fn configure(self);
}
/// SCL 引脚映射。
pub trait SclPin: Sized {
    fn configure(self);
}

impl SdaPin for () {
    fn configure(self) {}
}
impl SclPin for () {
    fn configure(self) {}
}

macro_rules! i2c_pins {
    ($trait:ident, $(($port:ident, $n:literal, $af:literal)),* $(,)?) => {
        $(
            impl<MODE> $trait for Pin<$port, $n, MODE> {
                #[inline]
                fn configure(self) {
                    self.into_alternate_open_drain::<$af>();
                }
            }
        )*
    };
}

i2c_pins!(
    SdaPin,
    (PA, 0, 2),
    (PA, 7, 2),
    (PA, 5, 4),
    (PB, 0, 4),
    (PB, 5, 4)
);
i2c_pins!(
    SclPin,
    (PA, 1, 2),
    (PA, 8, 2),
    (PA, 6, 4),
    (PB, 1, 4),
    (PB, 6, 4)
);

/// I2C1 主机。
pub struct I2c {
    i2c: pac::I2C,
    timeout: u32,
}

impl I2c {
    pub fn new<SDA, SCL>(i2c: pac::I2C, pins: (SDA, SCL), config: Config, clocks: &Clocks) -> Self
    where
        SDA: SdaPin,
        SCL: SclPin,
    {
        rcc::enable(Peripheral::I2c1);
        debug_assert!(config.timeout > 0, "I2C timeout must be > 0");
        let (sda, scl) = pins;
        sda.configure();
        scl.configure();

        let pclk = clocks.pclk().raw().max(8);
        let target = config.frequency.raw().max(1);
        let brr = ((pclk >> 3) / target).saturating_sub(1).clamp(1, 0xFF) as u8;

        unsafe {
            // 官方 I2C_Master_Init 的顺序：BRR -> CR(源/滤波) -> BRREN -> 最后才由
            // I2C_Cmd 置 CR.EN。BRREN 晚于 EN 会导致 START 发不出去。
            i2c.brr().write(pac::i2c::Brr::new(brr as u32));
            i2c.brren().write(pac::i2c::Brren::new(1));
            i2c.cr()
                .init(|r| r.flt().set(brr <= 9).en().set(true).aa().set(true));
        }

        Self {
            i2c,
            timeout: config.timeout,
        }
    }

    pub fn release(self) -> pac::I2C {
        self.i2c
    }

    #[inline]
    fn cr_bits(&self, sta: Option<bool>, sto: Option<bool>, aa: Option<bool>, clear_si: bool) {
        let cur = unsafe { self.i2c.cr().read().get_raw() };
        let mut v = cur;
        if let Some(x) = sta {
            v = (v & !(1 << 5)) | (u32::from(x) << 5);
        }
        if let Some(x) = sto {
            v = (v & !(1 << 4)) | (u32::from(x) << 4);
        }
        if let Some(x) = aa {
            v = (v & !(1 << 2)) | (u32::from(x) << 2);
        }
        if clear_si {
            v &= !(1 << 3);
        }
        unsafe { self.i2c.cr().write(pac::i2c::Cr::new(v)) };
    }

    #[inline]
    fn clear_si(&self) {
        self.cr_bits(None, None, None, true);
    }

    /// 产生（重复）START。
    ///
    /// 关键点：`STA=1` 和清 `SI` 必须写在**同一次** CR 写入里。如果先把 SI 清 0，
    /// 硬件会立刻把 DR 里残留的上一字节再发一遍；等下一拍再置 STA 时总线已进入
    /// 数据帧中间，硬件判为总线错误（STAT=00H）。
    /// 第一次写只清 STA（不动 SI），因为手册要求 START 完成后由软件手动清 STA。
    #[inline]
    fn start(&self) {
        self.cr_bits(Some(false), Some(false), Some(true), false);
        self.cr_bits(Some(true), Some(false), Some(true), true);
    }

    /// 产生 STOP：`STO=1` 与清 `SI` 同样要在一次写入里完成。
    #[inline]
    fn stop(&self) {
        self.cr_bits(Some(false), Some(true), None, true);
    }

    #[inline]
    fn status(&self) -> Result<u8, Error> {
        for _ in 0..self.timeout {
            if unsafe { self.i2c.cr().read().si().get() } {
                return Ok(unsafe { self.i2c.stat().read().stat().get() });
            }
            core::hint::spin_loop();
        }
        Err(Error::Timeout)
    }

    #[inline]
    fn put(&self, byte: u8) {
        unsafe { self.i2c.dr().write(pac::i2c::Dr::new(byte as u32)) };
    }

    #[inline]
    fn get(&self) -> u8 {
        unsafe { self.i2c.dr().read().dr().get() }
    }

    fn master_write(&mut self, address: u8, bytes: &[u8], last: bool) -> Result<(), Error> {
        self.start();
        let mut index = 0usize;
        loop {
            let state = match self.status() {
                Ok(state) => state,
                Err(e) => {
                    // 超时也要发 STOP，避免把总线留在 START 状态。
                    self.stop();
                    return Err(e);
                }
            };
            match state {
                0x08 | 0x10 => {
                    self.cr_bits(Some(false), None, None, false);
                    self.put(address << 1);
                }
                0x18 | 0x28 => {
                    if index >= bytes.len() {
                        if last {
                            self.stop();
                        }
                        // 非最后一段：保持 SI=1，让随后的 start() 用“STA=1 + 清 SI”
                        // 一次写入产生 Repeated START，避免硬件重发 DR 残留字节。
                        return Ok(());
                    }
                    self.put(bytes[index]);
                    index += 1;
                }
                0x20 | 0x30 => {
                    self.stop();
                    return Err(Error::NoAcknowledge);
                }
                0x38 => {
                    self.stop();
                    return Err(Error::ArbitrationLost);
                }
                _ => {
                    return {
                        self.stop();
                        Err(Error::Bus)
                    }
                }
            }
            self.clear_si();
        }
    }

    fn master_read(&mut self, address: u8, buffer: &mut [u8], last: bool) -> Result<(), Error> {
        let len = buffer.len();
        if len == 0 {
            // 空读不应该在总线上产生 START/STOP；直接返回。
            return Ok(());
        }
        self.start();
        let mut index = 0usize;
        loop {
            let state = match self.status() {
                Ok(state) => state,
                Err(e) => {
                    self.stop();
                    return Err(e);
                }
            };
            match state {
                0x08 | 0x10 => {
                    self.cr_bits(Some(false), None, None, false);
                    self.put((address << 1) | 1);
                }
                0x40 => {
                    // 最后一个字节之前把 AA 清 0，以 NACK 结束。
                    let ack = len > 1;
                    self.cr_bits(None, None, Some(ack), false);
                }
                0x50 => {
                    if index < len {
                        buffer[index] = self.get();
                        index += 1;
                    }
                    let ack = index + 1 < len;
                    self.cr_bits(None, None, Some(ack), false);
                }
                0x58 => {
                    if index < len {
                        buffer[index] = self.get();
                    }
                    if last {
                        self.stop();
                    }
                    // 非最后一段保留 SI，交由下一次 start() 一起清。
                    return Ok(());
                }
                0x48 => {
                    self.stop();
                    return Err(Error::NoAcknowledge);
                }
                0x38 => {
                    self.stop();
                    return Err(Error::ArbitrationLost);
                }
                _ => {
                    self.stop();
                    return Err(Error::Bus);
                }
            }
            self.clear_si();
        }
    }

    /// `embedded-hal` transaction 的单步实现；非最后一段不发 STOP，从而产生重复 START。
    fn op(
        &mut self,
        address: u8,
        operation: &mut embedded_hal::i2c::Operation<'_>,
        last: bool,
    ) -> Result<(), Error> {
        match operation {
            embedded_hal::i2c::Operation::Read(buf) => self.master_read(address, buf, last),
            embedded_hal::i2c::Operation::Write(buf) => self.master_write(address, buf, last),
        }
    }
}

impl embedded_hal::i2c::ErrorType for I2c {
    type Error = Error;
}

impl embedded_hal::i2c::I2c for I2c {
    fn transaction(
        &mut self,
        address: u8,
        operations: &mut [embedded_hal::i2c::Operation<'_>],
    ) -> Result<(), Self::Error> {
        if operations.is_empty() {
            return Ok(());
        }
        let last = operations.len() - 1;
        for (i, op) in operations.iter_mut().enumerate() {
            self.op(address, op, i == last)?;
        }
        Ok(())
    }

    fn read(&mut self, address: u8, buffer: &mut [u8]) -> Result<(), Self::Error> {
        self.master_read(address, buffer, true)
    }

    fn write(&mut self, address: u8, bytes: &[u8]) -> Result<(), Self::Error> {
        self.master_write(address, bytes, true)
    }

    fn write_read(
        &mut self,
        address: u8,
        bytes: &[u8],
        buffer: &mut [u8],
    ) -> Result<(), Self::Error> {
        self.master_write(address, bytes, false)?;
        self.master_read(address, buffer, true)
    }
}

// ---------------------------------------------------------------------------
// 从机模式
// ---------------------------------------------------------------------------

/// I2C1 从机。
///
/// 状态机沿用标准 51 兼容状态码（与官方 `I2C_SlaveRecDataFromMaster` /
/// `I2C_SlaveSendDataToMaster` 一致）：
///
/// | STAT | 含义 |
/// |------|------|
/// | 0x60/0x68/0x70/0x78 | 被寻址（写），已回 ACK |
/// | 0x80/0x90 | 收到 1 字节数据，已回 ACK |
/// | 0x88/0x98 | 收到 1 字节数据，已回 NACK |
/// | 0xA0 | 收到 STOP 或重复 START |
/// | 0xA8/0xB0 | 被寻址（读），已回 ACK |
/// | 0xB8 | 已发 1 字节，收到 ACK |
/// | 0xC0 | 已发 1 字节，收到 NACK（正常结束） |
/// | 0xC8 | 最后一字节（AA=0）已发，收到 ACK |
pub struct I2cSlave {
    i2c: pac::I2C,
    timeout: u32,
}

impl I2cSlave {
    /// 创建 I2C1 从机。
    ///
    /// `addr0`/`addr1`/`addr2` 是 7 位从机地址（不含 R/W 位）；不需要的传 `None`。
    /// `Config::frequency` 决定 SCL 上限（从机被主机拉速率，这里只影响滤波阈值）。
    pub fn new<SDA, SCL>(
        i2c: pac::I2C,
        pins: (SDA, SCL),
        addr0: u8,
        addr1: Option<u8>,
        addr2: Option<u8>,
        config: Config,
        clocks: &Clocks,
    ) -> Self
    where
        SDA: SdaPin,
        SCL: SclPin,
    {
        rcc::enable(Peripheral::I2c1);
        debug_assert!(config.timeout > 0, "I2C timeout must be > 0");
        let (sda, scl) = pins;
        sda.configure();
        scl.configure();

        let pclk = clocks.pclk().raw().max(8);
        let target = config.frequency.raw().max(1);
        let brr = ((pclk >> 3) / target).saturating_sub(1).clamp(1, 0xFF) as u8;

        unsafe {
            i2c.brr().write(pac::i2c::Brr::new(brr as u32));
            i2c.brren().write(pac::i2c::Brren::new(1));
            // ADDR 寄存器的 addr 字段在 bit 7:1，PAC 字段值即 7 位地址。
            i2c.addr0().write(pac::i2c::Addr0::new((addr0 as u32) << 1));
            if let Some(a) = addr1 {
                i2c.addr1().write(pac::i2c::Addr1::new((a as u32) << 1));
            }
            if let Some(a) = addr2 {
                i2c.addr2().write(pac::i2c::Addr2::new((a as u32) << 1));
            }
            i2c.cr()
                .init(|r| r.flt().set(brr <= 9).en().set(true).aa().set(true));
        }

        Self {
            i2c,
            timeout: config.timeout,
        }
    }

    pub fn release(self) -> pac::I2C {
        self.i2c
    }

    /// 使能/禁止 ACK（`CR.AA`）。读传输发完最后一字节前必须关掉 ACK。
    #[inline]
    pub fn set_acknowledge(&mut self, on: bool) {
        unsafe { self.i2c.cr().modify(|r| r.aa().set(on)) };
    }

    #[inline]
    fn clear_si(&self) {
        // SI 写 0 清除；其它位保持原值。
        let cur = unsafe { self.i2c.cr().read().get_raw() };
        unsafe { self.i2c.cr().write(pac::i2c::Cr::new(cur & !(1 << 3))) };
    }

    #[inline]
    fn status(&self) -> Result<u8, Error> {
        for _ in 0..self.timeout {
            if unsafe { self.i2c.cr().read().si().get() } {
                return Ok(unsafe { self.i2c.stat().read().stat().get() });
            }
            core::hint::spin_loop();
        }
        Err(Error::Timeout)
    }

    #[inline]
    fn get(&self) -> u8 {
        unsafe { self.i2c.dr().read().dr().get() }
    }

    #[inline]
    fn put(&self, byte: u8) {
        unsafe { self.i2c.dr().write(pac::i2c::Dr::new(byte as u32)) };
    }

    /// 等待主机写数据（对应官方 `I2C_SlaveRecDataFromMaster`）。
    ///
    /// 阻塞直到收到 STOP/重复 START 或自身回了 NACK；返回实际收到的字节数。
    /// 缓冲区满时会对后续字节回 NACK 并结束本次接收。
    ///
    /// 返回 `Ok(0)` 表示"被寻址读"（主机想读但还没写过），此时应紧接着调用
    /// [`send`](Self::send)——本方法特意不清 `SI`，`send` 能无缝接手。
    pub fn receive(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        self.set_acknowledge(true);
        let mut n = 0usize;
        loop {
            let state = self.status()?;
            match state {
                0x60 | 0x68 | 0x70 | 0x78 => {
                    // 被寻址（写），已 ACK：准备收数据。
                    self.clear_si();
                }
                0x80 | 0x90 => {
                    // 收到 1 字节，已 ACK。
                    if n < buf.len() {
                        buf[n] = self.get();
                        n += 1;
                        self.clear_si();
                    } else {
                        // 缓冲区满：读走数据但回 NACK（AA=0），让主机停止发送。
                        let _ = self.get();
                        self.set_acknowledge(false);
                        self.clear_si();
                    }
                }
                0x88 | 0x98 => {
                    // 收到 1 字节，已 NACK（自己关了 AA 或主机要求停止）。
                    if n < buf.len() {
                        buf[n] = self.get();
                        n += 1;
                    } else {
                        let _ = self.get();
                    }
                    self.clear_si();
                    self.set_acknowledge(true);
                    return Ok(n);
                }
                0xA8 | 0xB0 => {
                    // 被寻址（读）：没有写数据，但需要让 send() 接手。
                    // **不清 SI** —— send() 会读到同一状态并装填首字节。
                    return Ok(n);
                }
                0xA0 => {
                    // STOP 或重复 START：本次接收结束。
                    self.clear_si();
                    self.set_acknowledge(true);
                    return Ok(n);
                }
                _ => {
                    self.clear_si();
                    return Err(Error::Bus);
                }
            }
        }
    }

    /// 等待主机读数据（对应官方 `I2C_SlaveSendDataToMaster`）。
    ///
    /// 阻塞直到主机 NACK 最后一字节或自己发完并收到 ACK。
    pub fn send(&mut self, data: &[u8]) -> Result<(), Error> {
        if data.is_empty() {
            return Ok(());
        }
        self.set_acknowledge(true);
        let mut i = 0usize;
        loop {
            let state = self.status()?;
            match state {
                0xA8 | 0xB0 | 0xB8 => {
                    // 被寻址（读）或上一字节已 ACK：装填下一字节。
                    self.put(data[i]);
                    i += 1;
                    if i >= data.len() {
                        // 最后一字节：发完后不再 ACK，让主机用 NACK 结束。
                        self.set_acknowledge(false);
                    }
                    self.clear_si();
                }
                0xC0 => {
                    // 已发字节被主机 NACK：正常结束（主机读完了它要的长度）。
                    self.clear_si();
                    self.set_acknowledge(true);
                    return Ok(());
                }
                0xC8 => {
                    // 最后一字节（AA=0）已发且收到 ACK：也结束。
                    self.clear_si();
                    self.set_acknowledge(true);
                    return Ok(());
                }
                _ => {
                    self.clear_si();
                    return Err(Error::Bus);
                }
            }
        }
    }
}
