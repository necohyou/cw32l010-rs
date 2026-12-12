//! GPIO：typestate 引脚 + `embedded-hal 1.0` 数字 IO。
//!
//! ## 与 STM32 的重要差异
//! - `DIR`：**0 = 输出，1 = 输入**（和 STM32 相反）。
//! - `ANALOG`：1 = 模拟，0 = 数字；复位后除 SWD 引脚外都是模拟高阻输入。
//! - `OPENDRAIN`：0 = 推挽，1 = 开漏。
//! - 端口位数不对称：**GPIOA 有 PA00..PA08（9 个），GPIOB 有 PB00..PB07（8 个）**；
//!   PA08 的复用功能在 `AFRH[2:0]`，其余引脚在 `AFRL[4n+2:4n]`。
//! - 只有 GPIOB 有下拉寄存器 `PDR`；GPIOA 没有。
//! - `BSRR` 低半字写 1 置高、高半字（bit 16+n）写 1 置低；`BRR`/`TOG` 也可直接写。
//!
//! 寄存器偏移来自厂商 SVD；基地址通过 PAC 的 `Reg::ptr()` 取得，
//! 这样引脚号可以在运行时/常量泛型下动态索引，而不必为每个引脚生成一堆访问器。
//!
//! 固有方法 `set_high()` / `set_low()` / `toggle()` 返回 `()`，方便直接调用；
//! 需要 `embedded-hal` 的 `Result` 语义时，用 `OutputPin` trait 的版本即可。

use core::convert::Infallible;
use core::marker::PhantomData;

use crate::pac::{self, common::Reg};
use crate::rcc::{Peripheral, Rcc};

// ---------------------------------------------------------------------------
// 端口抽象
// ---------------------------------------------------------------------------

mod sealed {
    pub trait Sealed {}
}

/// 端口底层寄存器基址（由 PAC 提供，避免硬编码地址）。
pub trait PortOps: sealed::Sealed {
    fn base(&self) -> usize;
}

impl sealed::Sealed for pac::Gpio {}
impl sealed::Sealed for pac::Gpiob {}
impl PortOps for pac::Gpio {
    #[inline]
    fn base(&self) -> usize {
        self.dir().ptr() as usize
    }
}
impl PortOps for pac::Gpiob {
    #[inline]
    fn base(&self) -> usize {
        self.dir().ptr() as usize
    }
}

/// 端口身份（A / B）。
pub trait PortId: sealed::Sealed {
    type Regs: PortOps;
    /// 引脚数量：A=9，B=8。
    const PINS: u8;
    /// 是否有 `PDR` 下拉寄存器（仅 GPIOB）。
    const HAS_PDR: bool;
    /// 是否有 `AFRH`（仅 GPIOA 的 PA08）。
    const HAS_AFRH: bool;
    fn regs() -> Self::Regs;
}

/// GPIOA 端口标记。
pub struct PA;
/// GPIOB 端口标记。
pub struct PB;

impl sealed::Sealed for PA {}
impl sealed::Sealed for PB {}
impl PortId for PA {
    type Regs = pac::Gpio;
    const PINS: u8 = 9;
    const HAS_PDR: bool = false;
    const HAS_AFRH: bool = true;
    #[inline]
    fn regs() -> Self::Regs {
        pac::GPIOA
    }
}
impl PortId for PB {
    type Regs = pac::Gpiob;
    const PINS: u8 = 8;
    const HAS_PDR: bool = true;
    const HAS_AFRH: bool = false;
    #[inline]
    fn regs() -> Self::Regs {
        pac::GPIOB
    }
}

/// 支持下拉输入的端口（只有 GPIOB）。
pub trait HasPullDown: PortId {}
impl HasPullDown for PB {}

// SVD 中的寄存器偏移（GPIOA / GPIOB 一致的公共部分）。
const OFF_DIR: usize = 0x00;
const OFF_OPENDRAIN: usize = 0x04;
const OFF_PDR: usize = 0x0C; // 仅 GPIOB
const OFF_PUR: usize = 0x10;
const OFF_AFRH: usize = 0x14; // 仅 GPIOA，PA08
const OFF_AFRL: usize = 0x18;
const OFF_ANALOG: usize = 0x1C;
const OFF_RISEIE: usize = 0x24;
const OFF_FALLIE: usize = 0x28;
const OFF_ISR: usize = 0x34;
const OFF_ICR: usize = 0x38;
const OFF_FILTER: usize = 0x40;
const OFF_IDR: usize = 0x50;
const OFF_ODR: usize = 0x54;
const OFF_BRR: usize = 0x58;
const OFF_BSRR: usize = 0x5C;
const OFF_TOG: usize = 0x60;

#[inline]
fn read_reg<P: PortId>(offset: usize) -> u32 {
    let addr = P::regs().base() + offset;
    unsafe { core::ptr::read_volatile(addr as *const u32) }
}

#[inline]
fn write_reg<P: PortId>(offset: usize, value: u32) {
    let addr = P::regs().base() + offset;
    unsafe { core::ptr::write_volatile(addr as *mut u32, value) }
}

/// 端口寄存器的读-改-写。
///
/// 放在临界区里：同一个端口的不同 `Pin` 可能被分别移到主循环和中断里，
/// 两个 `into_*()` 同时改 DIR/PUR/AFR 时，普通 RMW 会丢掉其中一个位。
/// 运行时的 `set_high`/`set_low`/`toggle` 是单 bit 写（BSRR/BRR/TOG），
/// 不需要临界区。
#[inline]
fn rmw_bits<P: PortId>(offset: usize, mask: u32, set: bool) {
    cortex_m::interrupt::free(|_| {
        let cur = read_reg::<P>(offset);
        write_reg::<P>(offset, if set { cur | mask } else { cur & !mask });
    });
}

#[inline]
fn rmw_field<P: PortId>(offset: usize, mask: u32, value: u32) {
    cortex_m::interrupt::free(|_| {
        let cur = read_reg::<P>(offset);
        write_reg::<P>(offset, (cur & !mask) | (value & mask));
    });
}

// ---------------------------------------------------------------------------
// 模式 typestate
// ---------------------------------------------------------------------------

/// 浮空输入。
pub struct Floating;
/// 上拉输入。
pub struct PullUp;
/// 下拉输入（仅 GPIOB）。
pub struct PullDown;
/// 推挽输出。
pub struct PushPull;
/// 开漏输出。
pub struct OpenDrain;

/// 输入模式。
pub struct Input<PULL = Floating>(PhantomData<PULL>);
/// 输出模式。
pub struct Output<OTYPE = PushPull>(PhantomData<OTYPE>);
/// 模拟模式（ADC / 晶振引脚等）。
pub struct Analog;
/// 复用功能模式，`AF` 为该引脚的 AFR 编码 0..=7。
pub struct Alternate<const AF: u8>;

/// 一个引脚：`P` = 端口，`N` = 引脚号，`MODE` = 模式 typestate。
pub struct Pin<P, const N: u8, MODE> {
    _port: PhantomData<P>,
    _mode: PhantomData<MODE>,
}

impl<P: PortId, const N: u8, MODE> Pin<P, N, MODE> {
    const MASK: u32 = 1u32 << N;

    #[inline]
    fn new() -> Self {
        debug_assert!(N < P::PINS, "pin number out of range for this port");
        Self {
            _port: PhantomData,
            _mode: PhantomData,
        }
    }

    /// 引脚号。
    pub const fn pin_number(&self) -> u8 {
        N
    }

    /// 读取 IDR 上本引脚的电平（所有模式共用，避免同名方法歧义）。
    #[inline]
    fn input_level(&self) -> bool {
        read_reg::<P>(OFF_IDR) & Self::MASK != 0
    }

    #[inline]
    fn af(af: u8) {
        let a = (af & 7) as u32;
        if N == 8 && P::HAS_AFRH {
            rmw_field::<P>(OFF_AFRH, 0x7, a);
        } else {
            let shift = 4 * N as usize;
            rmw_field::<P>(OFF_AFRL, 0x7u32 << shift, a << shift);
        }
    }

    #[inline]
    fn analog(enable: bool) {
        rmw_bits::<P>(OFF_ANALOG, Self::MASK, enable);
    }

    #[inline]
    fn digital(enable: bool) {
        // ANALOG=0 才是数字功能
        Self::analog(!enable);
    }

    /// 浮空输入。
    pub fn into_floating_input(self) -> Pin<P, N, Input<Floating>> {
        Self::digital(true);
        rmw_bits::<P>(OFF_DIR, Self::MASK, true); // 1 = 输入
        rmw_bits::<P>(OFF_PUR, Self::MASK, false);
        if P::HAS_PDR {
            rmw_bits::<P>(OFF_PDR, Self::MASK, false);
        }
        Pin::new()
    }

    /// 上拉输入。
    pub fn into_pull_up_input(self) -> Pin<P, N, Input<PullUp>> {
        Self::digital(true);
        rmw_bits::<P>(OFF_DIR, Self::MASK, true);
        rmw_bits::<P>(OFF_PUR, Self::MASK, true);
        if P::HAS_PDR {
            rmw_bits::<P>(OFF_PDR, Self::MASK, false);
        }
        Pin::new()
    }

    /// 推挽输出。
    pub fn into_push_pull_output(self) -> Pin<P, N, Output<PushPull>> {
        Self::digital(true);
        rmw_bits::<P>(OFF_DIR, Self::MASK, false); // 0 = 输出
        rmw_bits::<P>(OFF_OPENDRAIN, Self::MASK, false);
        rmw_bits::<P>(OFF_PUR, Self::MASK, false);
        if P::HAS_PDR {
            rmw_bits::<P>(OFF_PDR, Self::MASK, false);
        }
        Pin::new()
    }

    /// 开漏输出，并打开内部上拉。
    ///
    /// 开漏输出只能主动拉低，高电平靠上拉电阻。本板（和多数 I2C 从板）没有外挂
    /// 上拉，所以默认打开内部上拉；外部已有上拉时并联也不影响。
    pub fn into_open_drain_output(self) -> Pin<P, N, Output<OpenDrain>> {
        Self::digital(true);
        rmw_bits::<P>(OFF_DIR, Self::MASK, false);
        rmw_bits::<P>(OFF_OPENDRAIN, Self::MASK, true);
        rmw_bits::<P>(OFF_PUR, Self::MASK, true);
        if P::HAS_PDR {
            rmw_bits::<P>(OFF_PDR, Self::MASK, false);
        }
        Pin::new()
    }

    /// 模拟功能（ADC 输入、HSE/LSE 晶振脚）。
    pub fn into_analog(self) -> Pin<P, N, Analog> {
        Self::analog(true);
        rmw_bits::<P>(OFF_DIR, Self::MASK, true);
        rmw_bits::<P>(OFF_PUR, Self::MASK, false);
        if P::HAS_PDR {
            rmw_bits::<P>(OFF_PDR, Self::MASK, false);
        }
        Pin::new()
    }

    /// 复用功能（数字输入方向，用于 UART RX / SPI MISO 等）。
    pub fn into_alternate_input<const AF: u8>(self) -> Pin<P, N, Alternate<AF>> {
        Self::digital(true);
        Self::af(AF);
        rmw_bits::<P>(OFF_DIR, Self::MASK, true);
        rmw_bits::<P>(OFF_OPENDRAIN, Self::MASK, false);
        // 官方示例把 UART RX 配成 INPUT_PULLUP：总线空闲时保持高电平。
        rmw_bits::<P>(OFF_PUR, Self::MASK, true);
        Pin::new()
    }

    /// 复用功能（推挽输出方向，用于 UART TX / SPI SCK/MOSI/NSS 等）。
    pub fn into_alternate_push_pull<const AF: u8>(self) -> Pin<P, N, Alternate<AF>> {
        Self::digital(true);
        Self::af(AF);
        rmw_bits::<P>(OFF_DIR, Self::MASK, false);
        rmw_bits::<P>(OFF_OPENDRAIN, Self::MASK, false);
        Pin::new()
    }

    /// 复用功能（开漏输出 + 内部上拉，I2C 的 SDA/SCL 用这个）。
    ///
    /// I2C 总线空闲时靠上拉保持高电平；官方示例也把 SDA/SCL 配成开漏并依赖上拉。
    pub fn into_alternate_open_drain<const AF: u8>(self) -> Pin<P, N, Alternate<AF>> {
        Self::digital(true);
        Self::af(AF);
        rmw_bits::<P>(OFF_DIR, Self::MASK, false);
        rmw_bits::<P>(OFF_OPENDRAIN, Self::MASK, true);
        rmw_bits::<P>(OFF_PUR, Self::MASK, true);
        Pin::new()
    }
}

/// 下拉输入（只有带 `PDR` 的 GPIOB 支持，编译期约束）。
impl<P, const N: u8, MODE> Pin<P, N, MODE>
where
    P: HasPullDown,
{
    pub fn into_pull_down_input(self) -> Pin<P, N, Input<PullDown>> {
        Self::digital(true);
        rmw_bits::<P>(OFF_DIR, Self::MASK, true);
        rmw_bits::<P>(OFF_PUR, Self::MASK, false);
        rmw_bits::<P>(OFF_PDR, Self::MASK, true);
        Pin::new()
    }
}

// ---------------------------------------------------------------------------
// 输入输出操作
// ---------------------------------------------------------------------------

impl<P: PortId, const N: u8, OTYPE> Pin<P, N, Output<OTYPE>> {
    /// 置高（写 BSRR 的置位半字，不影响其他引脚）。
    #[inline]
    pub fn set_high(&mut self) {
        write_reg::<P>(OFF_BSRR, Self::MASK);
    }
    /// 置低（写 BRR）。
    #[inline]
    pub fn set_low(&mut self) {
        write_reg::<P>(OFF_BRR, Self::MASK);
    }
    /// 翻转（写 TOG）。
    #[inline]
    pub fn toggle(&mut self) {
        write_reg::<P>(OFF_TOG, Self::MASK);
    }
    #[inline]
    pub fn is_set_high(&self) -> bool {
        read_reg::<P>(OFF_ODR) & Self::MASK != 0
    }
    #[inline]
    pub fn is_set_low(&self) -> bool {
        !self.is_set_high()
    }
    /// 按状态设置。
    #[inline]
    pub fn set_state(&mut self, state: embedded_hal::digital::PinState) {
        match state {
            embedded_hal::digital::PinState::Low => self.set_low(),
            embedded_hal::digital::PinState::High => self.set_high(),
        }
    }
}

impl<P: PortId, const N: u8, PULL> Pin<P, N, Input<PULL>> {
    #[inline]
    pub fn is_high(&self) -> bool {
        self.input_level()
    }
    #[inline]
    pub fn is_low(&self) -> bool {
        !self.input_level()
    }
}

impl<P: PortId, const N: u8, const AF: u8> Pin<P, N, Alternate<AF>> {
    /// 读取引脚电平（复用为输入的场合）。
    #[inline]
    pub fn is_high(&self) -> bool {
        self.input_level()
    }
    #[inline]
    pub fn is_low(&self) -> bool {
        !self.input_level()
    }
}

/// 外部中断配置（上升沿 / 下降沿）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Rising,
    Falling,
    RisingFalling,
}

impl<P: PortId, const N: u8, PULL> Pin<P, N, Input<PULL>> {
    /// 使能该引脚的外部中断并指定触发沿。
    pub fn enable_interrupt(&mut self, edge: Edge) {
        let (rise, fall) = match edge {
            Edge::Rising => (true, false),
            Edge::Falling => (false, true),
            Edge::RisingFalling => (true, true),
        };
        rmw_bits::<P>(OFF_RISEIE, Self::MASK, rise);
        rmw_bits::<P>(OFF_FALLIE, Self::MASK, fall);
    }
    pub fn disable_interrupt(&mut self) {
        rmw_bits::<P>(OFF_RISEIE, Self::MASK, false);
        rmw_bits::<P>(OFF_FALLIE, Self::MASK, false);
    }
    pub fn interrupt_pending(&self) -> bool {
        read_reg::<P>(OFF_ISR) & Self::MASK != 0
    }
    /// 清除中断标志。
    ///
    /// 官方宏是 `GPIOx->ICR = ~Mask`：目标位写 0 清除，其余位写 1 保持不变。
    /// 不能做读-改-写，否则 ICR 读回 0 会把**所有**引脚的中断标志一起清掉。
    pub fn clear_interrupt(&mut self) {
        write_reg::<P>(OFF_ICR, !Self::MASK);
    }
}

/// 打开/关闭引脚输入滤波器（FLTCLK 分频见用户手册）。
pub fn set_filter<P: PortId, const N: u8, MODE>(_pin: &Pin<P, N, MODE>, enable: bool, fltclk: u8) {
    rmw_bits::<P>(OFF_FILTER, 1u32 << N, enable);
    if enable {
        rmw_field::<P>(OFF_FILTER, 0x7 << 16, ((fltclk & 7) as u32) << 16);
    }
}

/// 把 PA07/PA08 从 SWD 功能释放为 GPIO。
///
/// **警告**：调用后调试器会失去连接，仅在没有用 SWD 调试时调用。
pub fn disable_swd() {
    use crate::pac::common::Modify;
    use crate::rcc::SYSCTRL_KEY;
    unsafe {
        pac::SYSCTRL
            .cr2()
            .modify(|r| r.key().set(SYSCTRL_KEY).swdio().set(true));
    }
}

// ---------------------------------------------------------------------------
// embedded-hal 1.0 数字 IO
// ---------------------------------------------------------------------------

impl<P: PortId, const N: u8, MODE> embedded_hal::digital::ErrorType for Pin<P, N, MODE> {
    type Error = Infallible;
}

impl<P: PortId, const N: u8, OTYPE> embedded_hal::digital::OutputPin for Pin<P, N, Output<OTYPE>> {
    #[inline]
    fn set_high(&mut self) -> Result<(), Self::Error> {
        Pin::set_high(self);
        Ok(())
    }
    #[inline]
    fn set_low(&mut self) -> Result<(), Self::Error> {
        Pin::set_low(self);
        Ok(())
    }
}

impl<P: PortId, const N: u8, OTYPE> embedded_hal::digital::StatefulOutputPin
    for Pin<P, N, Output<OTYPE>>
{
    #[inline]
    fn is_set_high(&mut self) -> Result<bool, Self::Error> {
        Ok(Pin::is_set_high(self))
    }
    #[inline]
    fn is_set_low(&mut self) -> Result<bool, Self::Error> {
        Ok(Pin::is_set_low(self))
    }
}

// 注意：embedded-hal 1.0 的 digital 模块不再包含 ToggleableOutputPin，
// 翻转功能通过上面的固有方法 `Pin::toggle()` 提供。

// 开漏输出也可以回读引脚电平：这是软件 I2C（用 GPIO 位模拟 SDA）的必要能力，
// 官方 `gpio_sw_i2c_cw24c02_poll` 示例就依赖它判断 ACK。
impl<P: PortId, const N: u8> embedded_hal::digital::InputPin for Pin<P, N, Output<OpenDrain>> {
    #[inline]
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok(self.input_level())
    }
    #[inline]
    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok(!self.input_level())
    }
}

impl<P: PortId, const N: u8, PULL> embedded_hal::digital::InputPin for Pin<P, N, Input<PULL>> {
    #[inline]
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok(self.input_level())
    }
    #[inline]
    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok(!self.input_level())
    }
}

// ---------------------------------------------------------------------------
// split()
// ---------------------------------------------------------------------------

/// `GPIOA.split(&mut rcc)` / `GPIOB.split(&mut rcc)`。
///
/// 每个端口只能 split 一次；返回值 `Parts` 持有该端口的全部引脚。
/// 引脚可以按需逐个 `move` 出去，**不影响同端口其他引脚**。
pub trait GpioExt {
    type Parts;
    fn split(self, rcc: &mut Rcc) -> Self::Parts;
}

/// GPIOA 的所有权令牌。
///
/// 与 PAC 的 `pac::Gpio` 不同，它是**非 `Copy`** 的：`split()` 消费令牌后，
/// 编译期就不可能再把同一个端口 split 第二次（不会出现两个 `Pin` 控制同一引脚）。
pub struct GpioA(pub(crate) pac::Gpio);

/// GPIOB 的所有权令牌，语义同 [`GpioA`]。
pub struct GpioB(pub(crate) pac::Gpiob);

impl GpioA {
    /// 取回底层 PAC 句柄（一般不需要；用于需要直接访问 `GPIOA` 寄存器的场合）。
    pub fn release(self) -> pac::Gpio {
        self.0
    }
}

impl GpioB {
    /// 取回底层 PAC 句柄。
    pub fn release(self) -> pac::Gpiob {
        self.0
    }
}

macro_rules! pin_alias {
    ($name:ident, $port:ident, $n:literal) => {
        pub type $name<MODE> = Pin<$port, $n, MODE>;
    };
}

pin_alias!(PA0, PA, 0);
pin_alias!(PA1, PA, 1);
pin_alias!(PA2, PA, 2);
pin_alias!(PA3, PA, 3);
pin_alias!(PA4, PA, 4);
pin_alias!(PA5, PA, 5);
pin_alias!(PA6, PA, 6);
pin_alias!(PA7, PA, 7);
pin_alias!(PA8, PA, 8);
pin_alias!(PB0, PB, 0);
pin_alias!(PB1, PB, 1);
pin_alias!(PB2, PB, 2);
pin_alias!(PB3, PB, 3);
pin_alias!(PB4, PB, 4);
pin_alias!(PB5, PB, 5);
pin_alias!(PB6, PB, 6);
pin_alias!(PB7, PB, 7);

pub mod gpioa {
    use super::*;

    /// `GPIOA.split()` 返回的 9 个引脚（复位后默认为模拟态）。
    ///
    /// 整个端口一次性返回。保留 `Parts` 可以按需 `move` 出单个字段，
    /// 同端口的多个 `Pin` 能同时存在并各自切换模式（Rust 的部分 move）。
    /// 未取用的字段会随 `Parts` 一起 drop，之后无法再从该端口获取
    /// （`GpioA` 令牌已被 `split()` 消费）。
    pub struct Parts {
        pub pa0: PA0<Analog>,
        pub pa1: PA1<Analog>,
        pub pa2: PA2<Analog>,
        pub pa3: PA3<Analog>,
        pub pa4: PA4<Analog>,
        pub pa5: PA5<Analog>,
        pub pa6: PA6<Analog>,
        pub pa7: PA7<Analog>,
        pub pa8: PA8<Analog>,
    }

    impl Parts {
        fn new() -> Self {
            Self {
                pa0: Pin::new(),
                pa1: Pin::new(),
                pa2: Pin::new(),
                pa3: Pin::new(),
                pa4: Pin::new(),
                pa5: Pin::new(),
                pa6: Pin::new(),
                pa7: Pin::new(),
                pa8: Pin::new(),
            }
        }
    }

    impl GpioExt for GpioA {
        type Parts = Parts;
        fn split(self, rcc: &mut Rcc) -> Self::Parts {
            rcc.enable(Peripheral::GpioA);
            Parts::new()
        }
    }
}

pub mod gpiob {
    use super::*;

    /// `GPIOB.split()` 返回的 8 个引脚。
    ///
    /// 语义同 [`super::gpioa::Parts`]：整个端口一次性返回，字段可独立 `move`。
    pub struct Parts {
        pub pb0: PB0<Analog>,
        pub pb1: PB1<Analog>,
        pub pb2: PB2<Analog>,
        pub pb3: PB3<Analog>,
        pub pb4: PB4<Analog>,
        pub pb5: PB5<Analog>,
        pub pb6: PB6<Analog>,
        pub pb7: PB7<Analog>,
    }

    impl Parts {
        fn new() -> Self {
            Self {
                pb0: Pin::new(),
                pb1: Pin::new(),
                pb2: Pin::new(),
                pb3: Pin::new(),
                pb4: Pin::new(),
                pb5: Pin::new(),
                pb6: Pin::new(),
                pb7: Pin::new(),
            }
        }
    }

    impl GpioExt for GpioB {
        type Parts = Parts;
        fn split(self, rcc: &mut Rcc) -> Self::Parts {
            rcc.enable(Peripheral::GpioB);
            Parts::new()
        }
    }
}
