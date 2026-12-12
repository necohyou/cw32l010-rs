//! UART1 / UART2 串口驱动。
//!
//! 波特率公式（PCLK 时钟源、OVER=16）：
//! `Baud = UCLK / (16*BRRI + BRRF)`，其中 `BRRF` 是 1/16 分频的小数部分。
//! OVER=8/4 时 `BRRI = round(UCLK / (8|4)*Baud)`，BRRF 不用。
//!
//! 复用引脚表来自官方 `cw32l010_gpio.h` 的 `PAxx_AFx_UARTxTXD/RXD()` 宏，
//! 全部为 AFR=1；构造 `Serial` 时会自动把引脚切成复用模式，用户不用手动配 AFR。

use core::marker::PhantomData;

use crate::gpio::{Pin, PA, PB};
use crate::pac::{self, common::RegisterValue};
use crate::rcc::{self, Clocks, Peripheral};
use crate::time::Bps;

pub use crate::pac::common::{Modify, Read, Reg, Write};

/// UART1 标记。
pub struct Uart1;
/// UART2 标记。
pub struct Uart2;

/// UART 实例（两个 UART 共用同一套寄存器定义）。
pub trait Instance {
    const PERIPH: Peripheral;
    /// 该实例对应的 PAC 句柄，用于校验传入的句柄没有张冠李戴。
    fn regs() -> pac::Uart;
}
impl Instance for Uart1 {
    const PERIPH: Peripheral = Peripheral::Uart1;
    fn regs() -> pac::Uart {
        pac::UART1
    }
}
impl Instance for Uart2 {
    const PERIPH: Peripheral = Peripheral::Uart2;
    fn regs() -> pac::Uart {
        pac::UART2
    }
}

/// 串口时钟源。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockSource {
    /// PCLK（默认）。
    Pclk,
    /// LSE 32.768 kHz，配合专用过采样可做低功耗波特率。
    Lse,
    /// LSI 约 32.8 kHz。
    Lsi,
}

/// 过采样率。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OverSampling {
    /// 16 倍过采样，支持小数波特率（默认）。
    Over16 = 0,
    Over8 = 1,
    Over4 = 2,
    /// 专用模式：`Baud = 256*UCLK/BRRI`，仅用于 LSE/LSI 低速波特率。
    Special = 3,
}

/// 校验位。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parity {
    None,
    Even,
    Odd,
}

/// 停止位。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopBits {
    One,
    OneAndHalf,
    Two,
}

/// 串口配置。
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub baudrate: Bps,
    pub parity: Parity,
    pub stopbits: StopBits,
    pub oversampling: OverSampling,
    pub source: ClockSource,
    /// MSB 优先（默认 LSB 优先）。
    pub msb_first: bool,
    /// TX 引脚输出取反。
    pub invert_tx: bool,
    /// RX 引脚输入取反。
    pub invert_rx: bool,
    /// 硬件流控 RTS/CTS。
    pub hardware_flow_control: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            baudrate: Bps::new(115_200),
            parity: Parity::None,
            stopbits: StopBits::One,
            oversampling: OverSampling::Over16,
            source: ClockSource::Pclk,
            msb_first: false,
            invert_tx: false,
            invert_rx: false,
            hardware_flow_control: false,
        }
    }
}

impl Config {
    pub const fn baudrate(mut self, baud: Bps) -> Self {
        self.baudrate = baud;
        self
    }
    pub const fn parity(mut self, p: Parity) -> Self {
        self.parity = p;
        self
    }
    pub const fn stopbits(mut self, s: StopBits) -> Self {
        self.stopbits = s;
        self
    }
    pub const fn oversampling(mut self, o: OverSampling) -> Self {
        self.oversampling = o;
        self
    }
    pub const fn clock_source(mut self, s: ClockSource) -> Self {
        self.source = s;
        self
    }
}

/// 串口错误。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Overrun,
    Noise,
    Framing,
    Parity,
}

/// UART 中断事件（对应 C 库 `UART_IT_RC/TC/TXE`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// 接收到一个字节（`IER.RC` / `ISR.RC`）。
    ReceiveComplete,
    /// 接收超时（`TIMOV`）：收到最后一个字节后超过设定时间没来新字节。
    ReceiveTimeout,
    /// 发送完成（`IER.TC` / `ISR.TC`）。
    TransmitComplete,
    /// 发送寄存器空（`IER.TXE`）。
    TxEmpty,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Overrun => f.write_str("UART overrun"),
            Error::Noise => f.write_str("UART noise"),
            Error::Framing => f.write_str("UART framing error"),
            Error::Parity => f.write_str("UART parity error"),
        }
    }
}

// embedded-io 0.7 的 `Error` 以 `core::error::Error` 为超 trait。
impl core::error::Error for Error {}

impl embedded_io::Error for Error {
    fn kind(&self) -> embedded_io::ErrorKind {
        match self {
            Error::Overrun => embedded_io::ErrorKind::Other,
            Error::Noise | Error::Framing => embedded_io::ErrorKind::InvalidData,
            Error::Parity => embedded_io::ErrorKind::InvalidData,
        }
    }
}

impl embedded_hal_nb::serial::Error for Error {
    fn kind(&self) -> embedded_hal_nb::serial::ErrorKind {
        use embedded_hal_nb::serial::ErrorKind;
        match self {
            Error::Overrun => ErrorKind::Overrun,
            Error::Framing => ErrorKind::FrameFormat,
            Error::Parity => ErrorKind::Parity,
            Error::Noise => ErrorKind::Noise,
        }
    }
}

/// 串口驱动。
pub struct Serial<U> {
    uart: pac::Uart,
    _uart: PhantomData<U>,
}

/// 只发送的半边（由 [`Serial::split`] 得到）。
pub struct Tx<U> {
    uart: pac::Uart,
    _uart: PhantomData<U>,
}

/// 只接收的半边（由 [`Serial::split`] 得到）。
pub struct Rx<U> {
    uart: pac::Uart,
    _uart: PhantomData<U>,
}

/// 引脚到 UART 功能的映射（由库实现，用户只需要把 `split()` 得到的引脚传进来）。
pub trait TxPin<U>: Sized {
    fn configure(self);
}
pub trait RxPin<U>: Sized {
    fn configure(self);
}

impl<U> TxPin<U> for () {
    #[inline]
    fn configure(self) {}
}
impl<U> RxPin<U> for () {
    #[inline]
    fn configure(self) {}
}

macro_rules! impl_uart_pins {
    ($uart:ty, tx: [$(($tx_port:ident, $tx_n:literal, $tx_af:literal)),* $(,)?],
              rx: [$(($rx_port:ident, $rx_n:literal, $rx_af:literal)),* $(,)?]) => {
        $(
            impl<MODE> TxPin<$uart> for Pin<$tx_port, $tx_n, MODE> {
                #[inline]
                fn configure(self) {
                    self.into_alternate_push_pull::<$tx_af>();
                }
            }
        )*
        $(
            impl<MODE> RxPin<$uart> for Pin<$rx_port, $rx_n, MODE> {
                #[inline]
                fn configure(self) {
                    self.into_alternate_input::<$rx_af>();
                }
            }
        )*
    };
}

impl_uart_pins!(
    Uart1,
    tx: [(PA, 1, 1), (PA, 6, 1), (PA, 8, 1), (PB, 1, 1)],
    rx: [(PA, 0, 1), (PA, 5, 1), (PA, 7, 1), (PB, 0, 1)]
);
impl_uart_pins!(
    Uart2,
    tx: [(PA, 3, 1), (PB, 2, 1), (PB, 4, 1), (PB, 5, 1)],
    rx: [(PA, 4, 1), (PB, 3, 1), (PB, 6, 1)]
);

impl<U: Instance> Serial<U> {
    /// 配置并使能串口。
    ///
    /// `pins` 可以传 `(tx_pin, rx_pin)`；只发/只收时另一端传 `()`。
    pub fn new<TX, RX>(uart: pac::Uart, pins: (TX, RX), config: Config, clocks: &Clocks) -> Self
    where
        TX: TxPin<U>,
        RX: RxPin<U>,
    {
        debug_assert_eq!(
            uart.cr1().ptr() as usize,
            U::regs().cr1().ptr() as usize,
            "Serial instance type does not match the passed UART peripheral"
        );
        rcc::enable(U::PERIPH);
        let (tx, rx) = pins;
        tx.configure();
        rx.configure();
        configure(uart, &config, clocks);
        Self {
            uart,
            _uart: PhantomData,
        }
    }

    /// 拆成独立的发送/接收半边（PAC 句柄是 `Copy` 的，两边各持一份）。
    pub fn split(self) -> (Tx<U>, Rx<U>) {
        (
            Tx {
                uart: self.uart,
                _uart: PhantomData,
            },
            Rx {
                uart: self.uart,
                _uart: PhantomData,
            },
        )
    }

    /// 重新配置波特率等参数。
    pub fn reconfigure(&mut self, config: Config, clocks: &Clocks) {
        configure(self.uart, &config, clocks);
    }

    /// 阻塞写一个字节。
    #[inline]
    pub fn write_byte(&mut self, byte: u8) {
        while !tx_empty(self.uart) {}
        unsafe { self.uart.tdr().write(pac::uart::Tdr::new(byte as u32)) };
    }

    /// 阻塞读一个字节。
    #[inline]
    pub fn read_byte(&mut self) -> Result<u8, Error> {
        loop {
            let isr = unsafe { self.uart.isr().read() };
            if isr.rc().get() {
                let word = unsafe { self.uart.rdr().read().rdr().get() } as u8;
                clear_rc(self.uart);
                return Ok(word);
            }
            if let Some(e) = check_errors(&isr) {
                clear_errors(self.uart);
                return Err(e);
            }
        }
    }

    /// 非阻塞读：RDR 有新字节时返回 `Some` 并清 RC 标志，否则 `None`。
    #[inline]
    pub fn read_byte_nb(&mut self) -> Option<u8> {
        let isr = unsafe { self.uart.isr().read() };
        if isr.rc().get() {
            let word = unsafe { self.uart.rdr().read().rdr().get() } as u8;
            clear_rc(self.uart);
            if let Some(e) = check_errors(&isr) {
                let _ = e;
                clear_errors(self.uart);
            }
            Some(word)
        } else {
            None
        }
    }

    /// 等待发送完成。
    #[inline]
    pub fn flush_tx(&mut self) {
        while !unsafe { self.uart.isr().read().tc().get() } {}
    }

    /// UART 中断事件（`IER` 位定义，与 C 库 `UART_IT_XXX` 一致）。
    #[inline]
    pub fn listen(&mut self, ev: Event) {
        unsafe {
            self.uart.ier().modify(|r| match ev {
                Event::ReceiveComplete => r.rc().set(true),
                Event::ReceiveTimeout => r.timov().set(true),
                Event::TransmitComplete => r.tc().set(true),
                Event::TxEmpty => r.txe().set(true),
            });
        }
    }

    /// 关闭某个中断事件。
    #[inline]
    pub fn unlisten(&mut self, ev: Event) {
        unsafe {
            self.uart.ier().modify(|r| match ev {
                Event::ReceiveComplete => r.rc().set(false),
                Event::ReceiveTimeout => r.timov().set(false),
                Event::TransmitComplete => r.tc().set(false),
                Event::TxEmpty => r.txe().set(false),
            });
        }
    }

    /// 查询某个事件标志（`ISR`）。
    #[inline]
    pub fn is_event(&self, ev: Event) -> bool {
        let isr = unsafe { self.uart.isr().read() };
        match ev {
            Event::ReceiveComplete => isr.rc().get(),
            Event::ReceiveTimeout => isr.timov().get(),
            Event::TransmitComplete => isr.tc().get(),
            Event::TxEmpty => isr.txe().get(),
        }
    }

    /// 清除某个事件标志（`ICR`，本芯片写 0 清标志）。
    #[inline]
    pub fn clear_event(&mut self, ev: Event) {
        let bit = match ev {
            Event::ReceiveComplete => 1 << 2,
            Event::TransmitComplete => 1 << 1,
            Event::TxEmpty => 0,             // TXE 是状态位，无法清除
            Event::ReceiveTimeout => 1 << 3, // TIMOV
        };
        unsafe { self.uart.icr().write(pac::uart::Icr::new(!bit)) };
    }

    /// 释放底层 PAC 句柄。
    /// 使能接收超时（`CR2.TIMCR` + `TIMARR`）。
    ///
    /// `mode`：0=禁止，1=2 bit，2=4 bit，3=10 bit（见 C 库 `UART_RecvTimeoutConfig`）。
    /// `arr`：超时计数初值（10 bit 时间 @9600 ≈ 20）。
    pub fn enable_receive_timeout(&mut self, mode: u8, arr: u16) {
        unsafe {
            self.uart.cr2().modify(|r| r.timcr().set(mode & 7));
            self.uart.timarr().write(pac::uart::Timarr::new(arr as u32));
        }
    }

    /// 禁止接收超时。
    pub fn disable_receive_timeout(&mut self) {
        unsafe { self.uart.cr2().modify(|r| r.timcr().set(0)) };
    }

    pub fn release(self) -> pac::Uart {
        self.uart
    }
}

/// 固有方法优先于 trait 方法，避免同时导入 `core::fmt::Write` 与
/// `embedded_io::Write` 时 `writeln!` 出现 `write_fmt` 歧义。
impl<U: Instance> Serial<U> {
    pub fn write_fmt(&mut self, args: core::fmt::Arguments<'_>) -> core::fmt::Result {
        core::fmt::Write::write_fmt(self, args)
    }
}

impl<U> Tx<U> {
    pub fn write_fmt(&mut self, args: core::fmt::Arguments<'_>) -> core::fmt::Result {
        core::fmt::Write::write_fmt(self, args)
    }
}

#[inline]
fn tx_empty(uart: pac::Uart) -> bool {
    unsafe { uart.isr().read().txe().get() }
}

// UART 的 ICR 是“写 0 清除”：写 1 的位保持不变。只清目标位，
// 避免 Rx 清 RC 时把 Tx 正在等待的 TC 一起清掉（Tx/Rx 拆开后尤其重要）。
const ICR_RC: u32 = 1 << 2;
const ICR_ERR: u32 = 0xF << 8; // ORE | NE | PE | FE

#[inline]
fn clear_rc(uart: pac::Uart) {
    unsafe { uart.icr().write(pac::uart::Icr::new(!ICR_RC)) };
}

#[inline]
fn clear_errors(uart: pac::Uart) {
    unsafe { uart.icr().write(pac::uart::Icr::new(!ICR_ERR)) };
}

/// 清接收完成 + 全部错误标志，**不动 TC**，以免影响另一半的 `flush`。
#[inline]
fn clear_rx(uart: pac::Uart) {
    unsafe { uart.icr().write(pac::uart::Icr::new(!(ICR_RC | ICR_ERR))) };
}

fn check_errors(isr: &pac::uart::Isr) -> Option<Error> {
    // ISR 位定义：ORE=11, NE=10, PE=9, FE=8。
    // 这里直接读原始值，避开 PAC 里 `ne()` 字段与 `PartialEq::ne` 的方法名冲突。
    let raw = isr.get_raw();
    if raw & (1 << 11) != 0 {
        Some(Error::Overrun)
    } else if raw & (1 << 8) != 0 {
        Some(Error::Framing)
    } else if raw & (1 << 9) != 0 {
        Some(Error::Parity)
    } else if raw & (1 << 10) != 0 {
        Some(Error::Noise)
    } else {
        None
    }
}

fn configure(uart: pac::Uart, config: &Config, clocks: &Clocks) {
    // 重新配置前先关收发，避免在发送中途改波特率/帧格式造成半个字节。
    unsafe {
        uart.cr1().modify(|r| r.txen().set(false).rxen().set(false));
    }
    // 专用过采样模式只用于 LSE/LSI 的低速波特率（见用户手册）。
    debug_assert!(
        config.oversampling != OverSampling::Special
            || matches!(config.source, ClockSource::Lse | ClockSource::Lsi),
        "OverSampling::Special requires LSE/LSI clock source"
    );
    let baud = config.baudrate.raw().max(1);
    let uclk = match config.source {
        ClockSource::Pclk => clocks.pclk().raw(),
        ClockSource::Lse => clocks.lse().raw(),
        ClockSource::Lsi => clocks.lsi().raw(),
    };
    debug_assert!(
        uclk > 0,
        "UART clock source is not enabled; set rcc::Config::enable_lse/enable_lsi"
    );
    let uclk = uclk.max(1);

    // 整数 + 小数波特率分频，全部用整数运算，避免引入浮点。
    let (brri, brrf) = match config.oversampling {
        OverSampling::Over16 => {
            let den = 16u64 * baud as u64;
            let num = uclk as u64;
            let mut int = (num / den).min(u16::MAX as u64) as u16;
            let rem = num % den;
            // BRRF 是 1/16 的小数位；四舍五入到 16 时要进位到 BRRI。
            let mut frac = ((rem * 16 + den / 2) / den) as u8;
            if frac >= 16 {
                int = int.saturating_add(1);
                frac = 0;
            }
            (int.max(1), frac)
        }
        OverSampling::Over8 => {
            let den = 8u64 * baud as u64;
            let int = ((uclk as u64 + den / 2) / den).min(u16::MAX as u64) as u16;
            (int.max(1), 0)
        }
        OverSampling::Over4 => {
            let den = 4u64 * baud as u64;
            let int = ((uclk as u64 + den / 2) / den).min(u16::MAX as u64) as u16;
            (int.max(1), 0)
        }
        OverSampling::Special => {
            let int =
                ((uclk as u64 * 256 + (baud as u64 / 2)) / baud as u64).min(u16::MAX as u64) as u16;
            (int.max(1), 0)
        }
    };

    let (parity_en, parity) = match config.parity {
        Parity::None => (false, false),
        Parity::Even => (true, false),
        Parity::Odd => (true, true),
    };
    // 有校验时数据位为 9 位（CHLEN=1），否则 8 位。
    let chlen = parity_en;
    let stop = match config.stopbits {
        StopBits::One => 0u8,
        StopBits::OneAndHalf => 1,
        StopBits::Two => 2,
    };
    let source = match config.source {
        ClockSource::Pclk => 0u8,
        ClockSource::Lse => 2,
        ClockSource::Lsi => 3,
    };

    unsafe {
        // CR1 从复位值开始写，避免残留配置；SYNC 明确置 0（C 库的 UART_Clock_Enable 宏有 bug）。
        uart.cr1().init(|r| {
            r.source()
                .set(source)
                .over()
                .set(config.oversampling as u8)
                .stop()
                .set(stop)
                .parityen()
                .set(parity_en)
                .parity()
                .set(parity)
                .chlen()
                .set(chlen)
                .msbf()
                .set(config.msb_first)
                .sync()
                .set(false)
                .rxen()
                .set(true)
                .txen()
                .set(true)
        });
        uart.cr2().init(|r| {
            r.txinv()
                .set(config.invert_tx)
                .rxinv()
                .set(config.invert_rx)
                .rtsen()
                .set(config.hardware_flow_control)
                .ctsen()
                .set(config.hardware_flow_control)
        });
        uart.brri().write(pac::uart::Brri::new(brri as u32));
        uart.brrf().write(pac::uart::Brrf::new(brrf as u32));
    }
}

// ---------------------------------------------------------------------------
// trait 实现
// ---------------------------------------------------------------------------

impl<U> embedded_io::ErrorType for Serial<U> {
    type Error = Error;
}
impl<U> embedded_io::ErrorType for Tx<U> {
    type Error = Error;
}
impl<U> embedded_io::ErrorType for Rx<U> {
    type Error = Error;
}

impl<U: Instance> embedded_io::Write for Serial<U> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
        for &b in buf {
            self.write_byte(b);
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> Result<(), Self::Error> {
        self.flush_tx();
        Ok(())
    }
}

impl<U: Instance> embedded_io::Read for Serial<U> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
        if buf.is_empty() {
            return Ok(0);
        }
        // 先阻塞等第一个字节，然后把接收缓冲里已有的数据一起搬走，减少调用开销。
        buf[0] = self.read_byte()?;
        let mut n = 1;
        while n < buf.len() {
            let isr = unsafe { self.uart.isr().read() };
            if isr.rc().get() {
                buf[n] = (unsafe { self.uart.rdr().read().rdr().get() }) as u8;
                clear_rx(self.uart);
                n += 1;
            } else if check_errors(&isr).is_some() {
                clear_rx(self.uart);
                // 已经读到至少一个字节，按 embedded-io 语义返回已读长度，
                // 错误留给下一次 read() 暴露。
                return Ok(n);
            } else {
                break;
            }
        }
        Ok(n)
    }
}

impl<U> embedded_io::Write for Tx<U> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
        for &b in buf {
            while !tx_empty(self.uart) {}
            unsafe { self.uart.tdr().write(pac::uart::Tdr::new(b as u32)) };
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> Result<(), Self::Error> {
        while !unsafe { self.uart.isr().read().tc().get() } {}
        Ok(())
    }
}

impl<U> embedded_io::Read for Rx<U> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
        if buf.is_empty() {
            return Ok(0);
        }
        let mut n = 0;
        loop {
            let isr = unsafe { self.uart.isr().read() };
            if isr.rc().get() {
                buf[n] = (unsafe { self.uart.rdr().read().rdr().get() }) as u8;
                clear_rx(self.uart);
                n += 1;
                if n == buf.len() {
                    return Ok(n);
                }
                continue; // 把接收缓冲里已经到达的字节一起读走
            }
            if let Some(e) = check_errors(&isr) {
                clear_rx(self.uart);
                return if n == 0 { Err(e) } else { Ok(n) };
            }
            if n > 0 {
                return Ok(n);
            }
            // n == 0：还没有数据，继续阻塞等待。
        }
    }
}

impl<U> embedded_hal_nb::serial::ErrorType for Serial<U> {
    type Error = Error;
}
impl<U> embedded_hal_nb::serial::ErrorType for Tx<U> {
    type Error = Error;
}
impl<U> embedded_hal_nb::serial::ErrorType for Rx<U> {
    type Error = Error;
}

impl<U> embedded_hal_nb::serial::Write<u8> for Serial<U> {
    fn write(&mut self, word: u8) -> nb::Result<(), Self::Error> {
        if tx_empty(self.uart) {
            unsafe { self.uart.tdr().write(pac::uart::Tdr::new(word as u32)) };
            Ok(())
        } else {
            Err(nb::Error::WouldBlock)
        }
    }
    fn flush(&mut self) -> nb::Result<(), Self::Error> {
        if unsafe { self.uart.isr().read().tc().get() } {
            Ok(())
        } else {
            Err(nb::Error::WouldBlock)
        }
    }
}

impl<U> embedded_hal_nb::serial::Read<u8> for Serial<U> {
    fn read(&mut self) -> nb::Result<u8, Self::Error> {
        let isr = unsafe { self.uart.isr().read() };
        if isr.rc().get() {
            let word = unsafe { self.uart.rdr().read().rdr().get() } as u8;
            clear_rx(self.uart);
            Ok(word)
        } else if let Some(e) = check_errors(&isr) {
            clear_rx(self.uart);
            Err(nb::Error::Other(e))
        } else {
            Err(nb::Error::WouldBlock)
        }
    }
}

impl<U> embedded_hal_nb::serial::Write<u8> for Tx<U> {
    fn write(&mut self, word: u8) -> nb::Result<(), Self::Error> {
        if tx_empty(self.uart) {
            unsafe { self.uart.tdr().write(pac::uart::Tdr::new(word as u32)) };
            Ok(())
        } else {
            Err(nb::Error::WouldBlock)
        }
    }
    fn flush(&mut self) -> nb::Result<(), Self::Error> {
        if unsafe { self.uart.isr().read().tc().get() } {
            Ok(())
        } else {
            Err(nb::Error::WouldBlock)
        }
    }
}

impl<U> embedded_hal_nb::serial::Read<u8> for Rx<U> {
    fn read(&mut self) -> nb::Result<u8, Self::Error> {
        let isr = unsafe { self.uart.isr().read() };
        if isr.rc().get() {
            let word = unsafe { self.uart.rdr().read().rdr().get() } as u8;
            clear_rx(self.uart);
            Ok(word)
        } else if let Some(e) = check_errors(&isr) {
            clear_rx(self.uart);
            Err(nb::Error::Other(e))
        } else {
            Err(nb::Error::WouldBlock)
        }
    }
}

impl<U: Instance> core::fmt::Write for Serial<U> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for &b in s.as_bytes() {
            self.write_byte(b);
        }
        Ok(())
    }
}

impl<U> core::fmt::Write for Tx<U> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let _ = embedded_io::Write::write(self, s.as_bytes());
        Ok(())
    }
}
