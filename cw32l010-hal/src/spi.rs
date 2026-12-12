//! SPI1 主机驱动（实现 `embedded-hal 1.0` 的 `SpiBus<u8>`）。
//!
//! - `CR1.WIDTH` 字段值 3..=15 对应 4..16 位，8 位数据用 `WIDTH = 7`。
//! - `fSCK = PCLK / 2^(BR+1)`，`BR` 取值 0..=7。
//! - `CR2.EN` 才真正使能 SPI；`SSI=1` 释放软件片选。
//! - 复用引脚均为 AFR=3（见官方 `PAxx_AFx_SPI1*` / `PBxx_AFx_SPI1*` 宏）。

use crate::gpio::{Pin, PA, PB};
use crate::pac::{self, common::RegisterValue};
use crate::rcc::{self, Clocks, Peripheral};
use crate::time::Hertz;

pub use crate::pac::common::{Read, Write};
pub use embedded_hal::spi::{Mode, Phase, Polarity, MODE_0, MODE_1, MODE_2, MODE_3};

/// SPI 数据位序。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitOrder {
    MsbFirst,
    LsbFirst,
}

/// SPI 错误。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Overrun,
    ModeFault,
    Underrun,
}

impl embedded_hal::spi::Error for Error {
    fn kind(&self) -> embedded_hal::spi::ErrorKind {
        embedded_hal::spi::ErrorKind::Other
    }
}

/// SPI 主机驱动。
pub struct Spi {
    spi: pac::Spi,
    hclk: u32,
}

/// 引脚到 SPI 功能的映射。
pub trait SckPin: Sized {
    fn configure(self);
}
pub trait MisoPin: Sized {
    fn configure(self);
}
pub trait MosiPin: Sized {
    fn configure(self);
}

impl SckPin for () {
    fn configure(self) {}
}
impl MisoPin for () {
    fn configure(self) {}
}
impl MosiPin for () {
    fn configure(self) {}
}

macro_rules! spi_pins {
    ($trait:ident, $method:ident, $(($port:ident, $n:literal, $af:literal)),* $(,)?) => {
        $(
            impl<MODE> $trait for Pin<$port, $n, MODE> {
                #[inline]
                fn configure(self) {
                    self.$method::<$af>();
                }
            }
        )*
    };
}

spi_pins!(
    SckPin,
    into_alternate_push_pull,
    (PA, 0, 3),
    (PA, 5, 3),
    (PB, 0, 3)
);
spi_pins!(
    MisoPin,
    into_alternate_input,
    (PA, 3, 3),
    (PA, 7, 3),
    (PB, 2, 3),
    (PB, 5, 3)
);
spi_pins!(
    MosiPin,
    into_alternate_push_pull,
    (PA, 4, 3),
    (PA, 6, 3),
    (PB, 3, 3),
    (PB, 6, 3)
);
// NSS 由软件控制：`Spi::new` 里已置 SSM=1、SSI=1，CS 请用普通 GPIO 拉低/拉高。
// 这样不做硬件 NSS 的多主机仲裁，也避免和 GPIO 所有权冲突。

impl Spi {
    /// 创建 SPI 主机。
    ///
    /// `pins` = `(sck, miso, mosi)`；只发送/只接收时对应位置传 `()`。
    /// `freq` 是期望的 SCK 频率，会自动选择最接近且不超过它的分频。
    pub fn new<SCK, MISO, MOSI>(
        spi: pac::Spi,
        pins: (SCK, MISO, MOSI),
        mode: Mode,
        freq: Hertz,
        bit_order: BitOrder,
        clocks: &Clocks,
    ) -> Self
    where
        SCK: SckPin,
        MISO: MisoPin,
        MOSI: MosiPin,
    {
        rcc::enable(Peripheral::Spi1);
        let (sck, miso, mosi) = pins;
        sck.configure();
        miso.configure();
        mosi.configure();

        let pclk = clocks.pclk().raw().max(1);
        let target = freq.raw().max(1);
        let mut br = 7u8;
        for candidate in 0..=7u8 {
            if pclk >> (candidate + 1) <= target {
                br = candidate;
                break;
            }
        }

        unsafe {
            spi.cr1().init(|r| {
                r.mode()
                    .set(0) // 2 线全双工
                    .width()
                    .set(7) // 8 位数据
                    .br()
                    .set(br)
                    .cpol()
                    .set(mode.polarity == Polarity::IdleHigh)
                    .cpha()
                    .set(mode.phase == Phase::CaptureOnSecondTransition)
                    .lsbf()
                    .set(bit_order == BitOrder::LsbFirst)
                    .ssm()
                    .set(true)
                    .mstr()
                    .set(true)
            });
            spi.ssi().write(pac::spi::Ssi::new(1));
            // 本芯片 ICR 是“写 0 清除/生效”：FLUSH=0 清空发送缓冲，同时清掉所有标志。
            spi.icr().write(pac::spi::Icr::new(0));
            spi.cr2().init(|r| r.en().set(true));
        }

        Self {
            spi,
            hclk: clocks.hclk().raw().max(1),
        }
    }

    /// 用 `embedded-hal` 的 Mode 常量创建（默认 MSB 优先、8 位）。
    pub fn new_default<SCK, MISO, MOSI>(
        spi: pac::Spi,
        pins: (SCK, MISO, MOSI),
        mode: Mode,
        freq: Hertz,
        clocks: &Clocks,
    ) -> Self
    where
        SCK: SckPin,
        MISO: MisoPin,
        MOSI: MosiPin,
    {
        Self::new(spi, pins, mode, freq, BitOrder::MsbFirst, clocks)
    }

    /// 软件拉低/拉高片选（配合 `GPIO` 手动控制 CS 时使用）。
    pub fn set_ssi(&mut self, high: bool) {
        unsafe { self.spi.ssi().write(pac::spi::Ssi::new(u32::from(high))) };
    }

    /// 发送并接收一个字节。
    #[inline]
    pub fn transfer_byte(&mut self, byte: u8) -> Result<u8, Error> {
        let isr = self.spi.isr();
        let dr = self.spi.dr();
        while !unsafe { isr.read().txe().get() } {}
        unsafe { dr.write(pac::spi::Dr::new(byte as u32)) };
        while !unsafe { isr.read().rxne().get() } {}
        let flags = unsafe { isr.read() };
        let value = unsafe { dr.read().dr().get() } as u8;
        if flags.ov().get() {
            // ICR 写 0 才清除 OV；写 1 无效。只清 OV（bit5），不动其他标志。
            unsafe { self.spi.icr().write(pac::spi::Icr::new(!(1 << 5))) };
            Err(Error::Overrun)
        } else {
            Ok(value)
        }
    }

    /// 等待发送/接收全部结束。
    pub fn flush(&mut self) -> Result<(), Error> {
        while unsafe { self.spi.isr().read().busy().get() } {}
        Ok(())
    }

    pub fn release(self) -> pac::Spi {
        self.spi
    }

    #[allow(dead_code)]
    fn delay_ns(&self, ns: u32) {
        // 粗略的 CPU 周期延时，用于 SpiBus::Operation::DelayNs。
        let cycles = (self.hclk as u64 * ns as u64 / 1_000_000_000).min(u32::MAX as u64) as u32;
        cortex_m::asm::delay(cycles.max(1));
    }
}

impl embedded_hal::spi::ErrorType for Spi {
    type Error = Error;
}

impl embedded_hal::spi::SpiBus<u8> for Spi {
    fn read(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        for w in words.iter_mut() {
            *w = self.transfer_byte(0x00)?;
        }
        Ok(())
    }

    fn write(&mut self, words: &[u8]) -> Result<(), Self::Error> {
        for &w in words {
            self.transfer_byte(w)?;
        }
        Ok(())
    }

    fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Self::Error> {
        // embedded-hal 1.0 规定：传输长度 = max(read.len(), write.len())。
        // write 较短时 MOSI 补 0x00；read 较短时丢弃多出来的 MISO 数据。
        let n = core::cmp::max(read.len(), write.len());
        for i in 0..n {
            let byte = write.get(i).copied().unwrap_or(0x00);
            let received = self.transfer_byte(byte)?;
            if let Some(slot) = read.get_mut(i) {
                *slot = received;
            }
        }
        Ok(())
    }

    fn transfer_in_place(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        for w in words.iter_mut() {
            *w = self.transfer_byte(*w)?;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        Spi::flush(self)
    }
}

impl Spi {
    /// 执行一串 `embedded-hal` SPI 操作（含 `DelayNs`）。
    pub fn transaction(
        &mut self,
        operations: &mut [embedded_hal::spi::Operation<'_, u8>],
    ) -> Result<(), Error> {
        use embedded_hal::spi::{Operation, SpiBus};
        for op in operations {
            match op {
                Operation::Read(buf) => self.read(buf)?,
                Operation::Write(buf) => self.write(buf)?,
                Operation::Transfer(read, write) => self.transfer(read, write)?,
                Operation::TransferInPlace(buf) => self.transfer_in_place(buf)?,
                Operation::DelayNs(ns) => self.delay_ns(*ns),
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// 从机模式
// ---------------------------------------------------------------------------

/// 从机 SCK 引脚映射（**复用输入**，从机不能驱动 SCK）。
pub trait SlaveSckPin: Sized {
    fn configure(self);
}
/// 从机 MISO 引脚映射（复用推挽输出）。
pub trait SlaveMisoPin: Sized {
    fn configure(self);
}
/// 从机 MOSI 引脚映射（**复用输入**）。
pub trait SlaveMosiPin: Sized {
    fn configure(self);
}

macro_rules! spi_slave_pins {
    ($trait:ident, $method:ident, $(($port:ident, $n:literal, $af:literal)),* $(,)?) => {
        $(
            impl<MODE> $trait for Pin<$port, $n, MODE> {
                #[inline]
                fn configure(self) {
                    self.$method::<$af>();
                }
            }
        )*
    };
}

spi_slave_pins!(
    SlaveSckPin,
    into_alternate_input,
    (PA, 0, 3),
    (PA, 5, 3),
    (PB, 0, 3)
);
spi_slave_pins!(
    SlaveMisoPin,
    into_alternate_push_pull,
    (PA, 3, 3),
    (PA, 7, 3),
    (PB, 2, 3),
    (PB, 5, 3)
);
spi_slave_pins!(
    SlaveMosiPin,
    into_alternate_input,
    (PA, 4, 3),
    (PA, 6, 3),
    (PB, 3, 3),
    (PB, 6, 3)
);

/// SPI1 从机（全双工）。
///
/// `MSTR=0`、`SSM=1`、`SSI=0`：软件片选，内部常选中。主机拉时钟即可收发，
/// 与官方 `SPI_Slave_1LineHalfDuplex_Polling_8bit` 的从机配置一致（该示例用
/// 单线半双工，本驱动走全双工，语义相同）。
///
/// **收发时序**：SPI 是同步移位，从机必须在主机时钟到来**之前**把要发的字节
/// 写进 `DR`。因此 `send()` 会先装填再等 `TXE`，`receive()` 等 `RXNE` 后读走。
pub struct SpiSlave {
    spi: pac::Spi,
}

impl SpiSlave {
    /// 创建 SPI1 从机。`pins` = `(sck, miso, mosi)`，只收/只发时对应位置传 `()`。
    ///
    /// SCK/MOSI 配成复用输入、MISO 配成复用输出；`br`（分频）从机侧不影响时序，
    /// 只决定 `busy` 判定的粒度，保留默认即可。
    pub fn new<SCK, MISO, MOSI>(spi: pac::Spi, pins: (SCK, MISO, MOSI), mode: Mode) -> Self
    where
        SCK: SlaveSckPin,
        MISO: SlaveMisoPin,
        MOSI: SlaveMosiPin,
    {
        rcc::enable(Peripheral::Spi1);
        let (sck, miso, mosi) = pins;
        sck.configure();
        miso.configure();
        mosi.configure();

        unsafe {
            spi.cr1().init(|r| {
                r.mode()
                    .set(0) // 2 线全双工
                    .width()
                    .set(7) // 8 位数据
                    .br()
                    .set(0) // 从机不产生时钟，取最小分频
                    .cpol()
                    .set(mode.polarity == Polarity::IdleHigh)
                    .cpha()
                    .set(mode.phase == Phase::CaptureOnSecondTransition)
                    .lsbf()
                    .set(false)
                    .flten()
                    .set(true) // 从机侧开数字滤波（与官方示例一致）
                    .ssm()
                    .set(true)
                    .mstr()
                    .set(false) // 从机
            });
            spi.ssi().write(pac::spi::Ssi::new(0)); // SSM=1 时 SSI=0 表示始终选中
            spi.icr().write(pac::spi::Icr::new(0)); // FLUSH：清空收发缓冲与标志
            spi.cr2().init(|r| r.en().set(true));
        }

        Self { spi }
    }

    pub fn release(self) -> pac::Spi {
        self.spi
    }

    /// 接收一个字节（阻塞到 `RXNE`）。
    #[inline]
    pub fn read_byte(&mut self) -> Result<u8, Error> {
        let isr = self.spi.isr();
        while !unsafe { isr.read().rxne().get() } {}
        let flags = unsafe { isr.read() };
        let value = unsafe { self.spi.dr().read().dr().get() } as u8;
        if flags.ov().get() {
            unsafe { self.spi.icr().write(pac::spi::Icr::new(!(1 << 5))) };
            return Err(Error::Overrun);
        }
        Ok(value)
    }

    /// 发送一个字节（阻塞到 `TXE`）。
    #[inline]
    pub fn write_byte(&mut self, byte: u8) -> Result<(), Error> {
        let isr = self.spi.isr();
        while !unsafe { isr.read().txe().get() } {}
        unsafe { self.spi.dr().write(pac::spi::Dr::new(byte as u32)) };
        Ok(())
    }

    /// 全双工交换一个字节：先装填 TX，再等 RX。
    #[inline]
    pub fn transfer_byte(&mut self, byte: u8) -> Result<u8, Error> {
        self.write_byte(byte)?;
        self.read_byte()
    }

    /// 接收 `buf.len()` 个字节。主机必须提供恰好这么多时钟。
    ///
    /// 开头先排空 RX FIFO 的残留字节（上一轮主机哑时钟灌进来的），
    /// 只清 RX 不动 TX，避免把已装填的回传数据销毁。
    pub fn receive(&mut self, buf: &mut [u8]) -> Result<(), Error> {
        while unsafe { self.spi.isr().read().rxne().get() } {
            let _ = unsafe { self.spi.dr().read().dr().get() };
        }
        for b in buf.iter_mut() {
            *b = self.read_byte()?;
        }
        Ok(())
    }

    /// 发送 `data` 全部字节。
    pub fn send(&mut self, data: &[u8]) -> Result<(), Error> {
        for &b in data {
            self.write_byte(b)?;
        }
        // 等最后一字节移出，避免主机拉高 CS 时还有残留。
        self.flush()
    }

    /// 等待收发全部结束。
    pub fn flush(&mut self) -> Result<(), Error> {
        while unsafe { self.spi.isr().read().busy().get() } {}
        Ok(())
    }

    /// 清空收发缓冲（`ICR.FLUSH`，写 0 生效）。
    pub fn flush_fifo(&mut self) {
        unsafe { self.spi.icr().write(pac::spi::Icr::new(0)) };
    }
}
