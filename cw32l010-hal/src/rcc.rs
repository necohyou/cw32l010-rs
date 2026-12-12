//! 复位与时钟控制（芯片里叫 `SYSCTRL`，手册里也叫 RCC）。
//!
//! ## 关键约定（来自官方标准外设库 V1.0.9）
//! - HSIOSC = 48 MHz，`HSI.DIV` 字段 0=÷16、n=÷n；复位值 12 → 默认 SYSCLK/HCLK/PCLK = 4 MHz。
//! - `CR0.SYSCLK`: 0=HSI, 1=HSE, 3=LSI, 4=LSE。
//! - `CR0.HCLKPRS` = n → ÷2^n；`CR0.PCLKPRS` = n → ÷2^n。
//! - **所有带 KEY 的 SYSCTRL 寄存器，每次写都必须带 `0x5A5A << 16`**。
//! - HSI/LSI 的校准值在信息区 `0x0010_07C0` / `0x0010_07C2`；
//!   C 库在 `SystemInit()` 里装载它们，Rust 侧没有 CMSIS 启动代码，所以这里补上。
//! - HSE 频率必须由用户配置（C 库把 `HSE_VALUE=16MHz` 硬编码进 `GetHClkFreq()`，是缺陷）。

use crate::pac::{self, common::RegisterValue};
use crate::time::Hertz;

pub use crate::pac::common::{Modify, Read, Write};

/// HSI 振荡器频率。
pub const HSIOSC: u32 = 48_000_000;
/// LSI 频率（约 32.8 kHz）。
pub const LSI_FREQ: u32 = 32_800;
/// LSE 频率（32.768 kHz）。
pub const LSE_FREQ: u32 = 32_768;
/// HSE 默认频率，可通过 [`Config::hse_freq`] 覆盖。
///
/// 板上实际焊接 32 MHz 晶振（C 库硬编码 16 MHz 是缺陷），故默认取 32 MHz。
pub const DEFAULT_HSE_FREQ: u32 = 32_000_000;
/// SYSCTRL 寄存器解锁键。
pub const SYSCTRL_KEY: u16 = 0x5A5A;
/// FLASH 寄存器解锁键（写 `CR1/CR2/PAGELOCK` 时放在 bit31:16）。
pub const FLASH_KEY: u16 = 0x5A5A;

const HSI_TRIM_ADDR: usize = 0x0010_07C0;
const LSI_TRIM_ADDR: usize = 0x0010_07C2;
/// `HSI.DIV` 字段值 → 实际分频系数。
const HSI_PRS: [u32; 16] = [16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

/// 系统时钟源。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SysClkSrc {
    Hsi = 0,
    Hse = 1,
    Lsi = 3,
    Lse = 4,
}

/// HSE 输入模式：晶体振荡器 / 外部时钟输入。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HseMode {
    /// 晶振，使用 PA00/PA01（模拟模式）。
    Oscillator,
    /// 外部有源时钟从 PA00 输入。
    ClockIn,
}

/// LSE 输入模式：晶体振荡器 / 外部时钟输入。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LseMode {
    /// 晶振，使用 PB00/PB01（模拟模式）。
    Oscillator,
    /// 外部时钟从 PB01 输入。
    ClockIn,
}

/// 时钟树配置。
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub sysclk: SysClkSrc,
    /// HSI 分频系数，取值 1..=16（16 对应 `HSI.DIV = 0`）。
    pub hsi_div: u8,
    /// 外部高速晶振频率，**必须与实际硬件一致**。
    pub hse_freq: Hertz,
    pub hse_mode: HseMode,
    /// HSE 驱动能力 0..=15。
    pub hse_driver: u8,
    pub lse_mode: LseMode,
    /// LSE 驱动能力 0..=15，官方建议 2。
    pub lse_driver: u8,
    /// HCLK 分频指数 n → ÷2^n，0..=7。
    pub hclk_prescaler: u8,
    /// PCLK 分频指数 n → ÷2^n，0..=3。
    pub pclk_prescaler: u8,
    /// 即使 SYSCLK 不是 LSI，也把 LSI 打开（供 UART 等外设做时钟源）。
    pub enable_lsi: bool,
    /// 即使 SYSCLK 不是 LSE，也把 LSE 打开（供 UART/RTC 等做时钟源）。
    pub enable_lse: bool,
}

impl Default for Config {
    /// 与芯片复位状态一致：HSI/12 = 4 MHz，HCLK/PCLK 不分频。
    fn default() -> Self {
        Self {
            sysclk: SysClkSrc::Hsi,
            hsi_div: 12,
            hse_freq: Hertz::hz(DEFAULT_HSE_FREQ),
            hse_mode: HseMode::Oscillator,
            hse_driver: 5, // 对齐 C 库 rcc_hsi_hse 的 DRIVER_LEVEL5
            lse_mode: LseMode::Oscillator,
            lse_driver: 5, // 对齐 C 库 rcc_hsi_lse 的 DRIVER_LEVEL5
            hclk_prescaler: 0,
            pclk_prescaler: 0,
            enable_lsi: false,
            enable_lse: false,
        }
    }
}

impl Config {
    /// 常用快捷配置：HSI 48 MHz（不分频，需 1 个 FLASH 等待周期）。
    pub const fn hsi_48mhz() -> Self {
        Self {
            sysclk: SysClkSrc::Hsi,
            hsi_div: 1,
            hse_freq: Hertz::hz(DEFAULT_HSE_FREQ),
            hse_mode: HseMode::Oscillator,
            hse_driver: 5, // 对齐 C 库 rcc_hsi_hse 的 DRIVER_LEVEL5
            lse_mode: LseMode::Oscillator,
            lse_driver: 5, // 对齐 C 库 rcc_hsi_lse 的 DRIVER_LEVEL5
            hclk_prescaler: 0,
            pclk_prescaler: 0,
            enable_lsi: false,
            enable_lse: false,
        }
    }

    /// 常用快捷配置：SYSCLK = HSE 32 MHz（板上焊接 32 MHz 晶振），HCLK/PCLK 不分频。
    ///
    /// 对应 C 库 `rcc_hsi_hse`：`HSE_Enable(OSC, 32MHz, DRIVER_LEVEL5)` → `SysClk_Switch(HSE)`。
    pub const fn hse_32mhz() -> Self {
        Self {
            sysclk: SysClkSrc::Hse,
            hsi_div: 1,
            hse_freq: Hertz::hz(32_000_000),
            hse_mode: HseMode::Oscillator,
            hse_driver: 5,
            lse_mode: LseMode::Oscillator,
            lse_driver: 5,
            hclk_prescaler: 0,
            pclk_prescaler: 0,
            enable_lsi: false,
            enable_lse: false,
        }
    }

    /// 常用快捷配置：SYSCLK = LSE 32.768 kHz（低功耗），HCLK/PCLK 不分频。
    ///
    /// 对应 C 库 `rcc_hsi_lse`。注意此频率下 UART 无法工作（需 ≥16×波特率），
    /// 调试输出要在切到 LSE 之前完成。
    pub const fn lse_32k() -> Self {
        Self {
            sysclk: SysClkSrc::Lse,
            hsi_div: 1,
            hse_freq: Hertz::hz(DEFAULT_HSE_FREQ),
            hse_mode: HseMode::Oscillator,
            hse_driver: 5,
            lse_mode: LseMode::Oscillator,
            lse_driver: 5,
            hclk_prescaler: 0,
            pclk_prescaler: 0,
            enable_lsi: false,
            enable_lse: false,
        }
    }

    pub const fn sysclk(mut self, src: SysClkSrc) -> Self {
        self.sysclk = src;
        self
    }
    pub const fn hsi_div(mut self, div: u8) -> Self {
        self.hsi_div = div;
        self
    }
    pub const fn hse_freq(mut self, freq: Hertz) -> Self {
        self.hse_freq = freq;
        self
    }
    pub const fn hse_mode(mut self, mode: HseMode) -> Self {
        self.hse_mode = mode;
        self
    }
    pub const fn hse_driver(mut self, level: u8) -> Self {
        self.hse_driver = level;
        self
    }
    pub const fn lse_mode(mut self, mode: LseMode) -> Self {
        self.lse_mode = mode;
        self
    }
    pub const fn lse_driver(mut self, level: u8) -> Self {
        self.lse_driver = level;
        self
    }
    pub const fn hclk_div(mut self, n: u8) -> Self {
        self.hclk_prescaler = n;
        self
    }
    pub const fn pclk_div(mut self, n: u8) -> Self {
        self.pclk_prescaler = n;
        self
    }
    pub const fn enable_lsi(mut self, on: bool) -> Self {
        self.enable_lsi = on;
        self
    }
    pub const fn enable_lse(mut self, on: bool) -> Self {
        self.enable_lse = on;
        self
    }
}

/// 冻结后的时钟频率快照，所有外设驱动都用它计算波特率/分频。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clocks {
    sysclk: Hertz,
    hclk: Hertz,
    pclk: Hertz,
    hsi: Hertz,
    hse: Hertz,
    lsi: Hertz,
    lse: Hertz,
}

impl Clocks {
    pub const fn sysclk(&self) -> Hertz {
        self.sysclk
    }
    pub const fn hclk(&self) -> Hertz {
        self.hclk
    }
    pub const fn pclk(&self) -> Hertz {
        self.pclk
    }
    /// SysTick / 处理器时钟，等于 HCLK。
    pub const fn coreclk(&self) -> Hertz {
        self.hclk
    }
    pub const fn hsi(&self) -> Hertz {
        self.hsi
    }
    pub const fn hse(&self) -> Hertz {
        self.hse
    }
    pub const fn lsi(&self) -> Hertz {
        self.lsi
    }
    pub const fn lse(&self) -> Hertz {
        self.lse
    }
}

/// 外设时钟门控项。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Peripheral {
    GpioA,
    GpioB,
    Crc,
    Flash,
    Adc,
    Vc,
    Spi1,
    Uart1,
    Uart2,
    Atim,
    Gtim1,
    Rtc,
    Btim123,
    Iwdt,
    I2c1,
    Lptim,
}

/// MCO 输出时钟源（`SYSCTRL.MCO.SOURCE`，编码同 C 库 `SYSCTRL_MCO_SRC_XXX`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum McoSource {
    /// 关闭输出
    None = 0,
    /// HCLK
    Hclk = 1,
    /// PCLK
    Pclk = 2,
    /// HSI 振荡器
    Hsi = 3,
    /// LSI 振荡器
    Lsi = 4,
    /// HSE 振荡器（本板未焊晶振）
    Hse = 5,
    /// LSE 振荡器（本板未焊晶振）
    Lse = 6,
}

/// MCO 输出分频（`SYSCTRL.MCO.DIV`，编码同 C 库 `SYSCTRL_MCO_DIV_XXX`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum McoDiv {
    /// /1
    _1 = 0,
    /// /2
    _2 = 1,
    /// /8
    _8 = 2,
    /// /64
    _64 = 3,
    /// /128
    _128 = 4,
    /// /256
    _256 = 5,
    /// /512
    _512 = 6,
    /// /1024
    _1024 = 7,
}

/// 使能某个外设时钟（带 KEY 的寄存器每次写都要带解锁键）。
pub fn enable(p: Peripheral) {
    let s = pac::SYSCTRL;
    unsafe {
        match p {
            Peripheral::GpioA => s
                .ahben()
                .modify(|r| r.key().set(SYSCTRL_KEY).gpioa().set(true)),
            Peripheral::GpioB => s
                .ahben()
                .modify(|r| r.key().set(SYSCTRL_KEY).gpiob().set(true)),
            Peripheral::Crc => s
                .ahben()
                .modify(|r| r.key().set(SYSCTRL_KEY).crc().set(true)),
            Peripheral::Flash => s
                .ahben()
                .modify(|r| r.key().set(SYSCTRL_KEY).flash().set(true)),
            Peripheral::Adc => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).adc().set(true)),
            Peripheral::Vc => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).vc().set(true)),
            Peripheral::Spi1 => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).spi1().set(true)),
            Peripheral::Uart1 => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).uart1().set(true)),
            Peripheral::Uart2 => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).uart2().set(true)),
            Peripheral::Atim => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).atim().set(true)),
            Peripheral::Gtim1 => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).gtim1().set(true)),
            Peripheral::Rtc => s
                .apben2()
                .modify(|r| r.key().set(SYSCTRL_KEY).rtc().set(true)),
            Peripheral::Btim123 => s
                .apben2()
                .modify(|r| r.key().set(SYSCTRL_KEY).btim123().set(true)),
            Peripheral::Iwdt => s
                .apben2()
                .modify(|r| r.key().set(SYSCTRL_KEY).iwdt().set(true)),
            Peripheral::I2c1 => s
                .apben2()
                .modify(|r| r.key().set(SYSCTRL_KEY).i2c1().set(true)),
            Peripheral::Lptim => s
                .apben2()
                .modify(|r| r.key().set(SYSCTRL_KEY).lptim().set(true)),
        }
    }
}

/// 关闭某个外设时钟。
pub fn disable(p: Peripheral) {
    let s = pac::SYSCTRL;
    unsafe {
        match p {
            Peripheral::GpioA => s
                .ahben()
                .modify(|r| r.key().set(SYSCTRL_KEY).gpioa().set(false)),
            Peripheral::GpioB => s
                .ahben()
                .modify(|r| r.key().set(SYSCTRL_KEY).gpiob().set(false)),
            Peripheral::Crc => s
                .ahben()
                .modify(|r| r.key().set(SYSCTRL_KEY).crc().set(false)),
            Peripheral::Flash => s
                .ahben()
                .modify(|r| r.key().set(SYSCTRL_KEY).flash().set(false)),
            Peripheral::Adc => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).adc().set(false)),
            Peripheral::Vc => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).vc().set(false)),
            Peripheral::Spi1 => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).spi1().set(false)),
            Peripheral::Uart1 => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).uart1().set(false)),
            Peripheral::Uart2 => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).uart2().set(false)),
            Peripheral::Atim => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).atim().set(false)),
            Peripheral::Gtim1 => s
                .apben1()
                .modify(|r| r.key().set(SYSCTRL_KEY).gtim1().set(false)),
            Peripheral::Rtc => s
                .apben2()
                .modify(|r| r.key().set(SYSCTRL_KEY).rtc().set(false)),
            Peripheral::Btim123 => s
                .apben2()
                .modify(|r| r.key().set(SYSCTRL_KEY).btim123().set(false)),
            Peripheral::Iwdt => s
                .apben2()
                .modify(|r| r.key().set(SYSCTRL_KEY).iwdt().set(false)),
            Peripheral::I2c1 => s
                .apben2()
                .modify(|r| r.key().set(SYSCTRL_KEY).i2c1().set(false)),
            Peripheral::Lptim => s
                .apben2()
                .modify(|r| r.key().set(SYSCTRL_KEY).lptim().set(false)),
        }
    }
}

/// 复位某个外设（置位后清零，产生一个复位脉冲）。
pub fn reset(p: Peripheral) {
    let s = pac::SYSCTRL;
    unsafe {
        match p {
            Peripheral::GpioA => pulse(s.ahbrst(), 1 << 4),
            Peripheral::GpioB => pulse(s.ahbrst(), 1 << 5),
            Peripheral::Crc => pulse(s.ahbrst(), 1 << 2),
            Peripheral::Flash => pulse(s.ahbrst(), 1 << 1),
            Peripheral::Adc => pulse(s.apbrst1(), 1 << 0),
            Peripheral::Vc => pulse(s.apbrst1(), 1 << 1),
            Peripheral::Spi1 => pulse(s.apbrst1(), 1 << 2),
            Peripheral::Uart1 => pulse(s.apbrst1(), 1 << 3),
            Peripheral::Uart2 => pulse(s.apbrst1(), 1 << 4),
            Peripheral::Atim => pulse(s.apbrst1(), 1 << 5),
            Peripheral::Gtim1 => pulse(s.apbrst1(), 1 << 6),
            Peripheral::Rtc => pulse(s.apbrst2(), 1 << 1),
            Peripheral::Btim123 => pulse(s.apbrst2(), 1 << 2),
            Peripheral::Iwdt => pulse(s.apbrst2(), 1 << 4),
            Peripheral::I2c1 => pulse(s.apbrst2(), 1 << 6),
            Peripheral::Lptim => pulse(s.apbrst2(), 1 << 7),
        }
    }
}

#[inline]
unsafe fn pulse<T, V>(reg: &T, mask: u32)
where
    T: Write<V> + Read<V>,
    V: RegisterValue<DataType = u32>,
{
    let cur = reg.read().get_raw();
    reg.write(V::new(cur | mask));
    reg.write(V::new(cur & !mask));
}

/// RCC 句柄。
pub struct Rcc {
    sysctrl: pac::Sysctrl,
    clocks: Clocks,
}

impl Rcc {
    /// 读取当前硬件状态构造 `Rcc`。
    ///
    /// 同时装载信息区里的 HSI/LSI 校准值（C 库 `SystemInit()` 做的事）。
    /// 如果跳过这一步，未调用 `freeze()` 时 HSI 可能偏离 48 MHz，UART 波特率会不准。
    pub fn new(sysctrl: pac::Sysctrl) -> Self {
        load_trim(&sysctrl);
        let cr0 = unsafe { sysctrl.cr0().read().get_raw() };
        let cr1 = unsafe { sysctrl.cr1().read().get_raw() };
        let hsi = unsafe { sysctrl.hsi().read().get_raw() };
        let hsi_div = ((hsi >> 11) & 0xF) as usize;
        let hsi_freq = HSIOSC / HSI_PRS[hsi_div];
        let hse = if cr1 & (1 << 1) != 0 {
            DEFAULT_HSE_FREQ
        } else {
            0
        };
        let lsi = if cr1 & (1 << 3) != 0 { LSI_FREQ } else { 0 };
        let lse = if cr1 & (1 << 4) != 0 { LSE_FREQ } else { 0 };
        let base = match cr0 & 7 {
            0 => hsi_freq,
            1 => hse,
            3 => lsi,
            4 => lse,
            _ => hsi_freq,
        };
        let hclk = base >> ((cr0 >> 5) & 7);
        let pclk = hclk >> ((cr0 >> 3) & 3);
        let clocks = Clocks {
            sysclk: Hertz::hz(base),
            hclk: Hertz::hz(hclk),
            pclk: Hertz::hz(pclk),
            hsi: Hertz::hz(hsi_freq),
            hse: Hertz::hz(hse),
            lsi: Hertz::hz(lsi),
            lse: Hertz::hz(lse),
        };
        Self { sysctrl, clocks }
    }

    /// 按 `cfg` 配置时钟树，返回冻结后的频率。
    ///
    /// 取 `&mut self` 而不是消费 `self`，这样之后还能把 `rcc` 传给 `GPIOx::split()`。
    ///
    /// # 调用顺序
    /// 如果 `cfg.sysclk` 是 HSE/LSE，本函数会直接配置 PA00/PA01 或 PB00/PB01，
    /// 所以**必须在 `GPIOx::split()` 之前调用**，否则会绕过 `Pin` 的所有权、
    /// 把已经借出的引脚改回模拟模式。同理，它还会写 `FLASH.CR2` 和 `SYSCTRL.CR2`，
    /// 请在取用 FLASH 外设之前调用。
    ///
    /// # 失败回退
    /// 晶振在超时内没有稳定时自动回退到 HSI，并如实反映在返回的 [`Clocks`] 中。
    pub fn freeze(&mut self, cfg: Config) -> Clocks {
        let s = self.sysctrl;
        debug_assert!(
            cfg.sysclk != SysClkSrc::Hse || cfg.hse_freq.raw() > 0,
            "HSE frequency must be configured"
        );
        debug_assert!(
            cfg.sysclk != SysClkSrc::Hse || (4_000_000..=32_000_000).contains(&cfg.hse_freq.raw()),
            "HSE must be 4..=32 MHz (datasheet)"
        );
        let div = cfg.hsi_div.clamp(1, 16);
        let hsi_div_field = if div == 16 { 0u8 } else { div };
        let hsi_freq = HSIOSC / div as u32;
        let hclk_shift = cfg.hclk_prescaler.min(7);
        let pclk_shift = cfg.pclk_prescaler.min(3);
        let old_hclk = self.clocks.hclk.raw();

        // 先按理想目标频率把 FLASH 等待周期设好，避免切到高速时钟时宕机。
        let nominal_base = match cfg.sysclk {
            SysClkSrc::Hsi => hsi_freq,
            SysClkSrc::Hse => cfg.hse_freq.raw(),
            SysClkSrc::Lsi => LSI_FREQ,
            SysClkSrc::Lse => LSE_FREQ,
        };
        set_flash_latency(old_hclk.max(nominal_base >> hclk_shift));

        // HSI 始终打开：既是 SYSCLK 候选，也是 HSE/LSE 起振失败时的回退时钟。
        let hsi_trim = read_trim(HSI_TRIM_ADDR, 0x7FF);
        unsafe {
            s.hsi().write(pac::sysctrl::Hsi::new(
                ((hsi_div_field as u32) << 11) | hsi_trim as u32,
            ));
            s.cr1()
                .modify(|r| r.key().set(SYSCTRL_KEY).hsien().set(true));
        }
        let hsi_ok = wait(|| unsafe { s.hsi().read().stable().get() });

        // 保留“上一次 freeze 已经打开、这次没重新配置”的振荡器状态，
        // 否则第二次 freeze 会把它们误报成 0 Hz。
        let cr1 = unsafe { s.cr1().read().get_raw() };
        let mut hse_ok = cr1 & (1 << 1) != 0 && unsafe { s.hse().read().stable().get() };
        let mut lse_ok = cr1 & (1 << 4) != 0 && unsafe { s.lse().read().stable().get() };
        let mut lsi_ok = cr1 & (1 << 3) != 0 && unsafe { s.lsi().read().stable().get() };

        // 按需启动目标振荡器；LSI/LSE 也可以只为外设时钟而打开。
        if cfg.sysclk == SysClkSrc::Hse {
            // PA00/PA01 用于 HSE：晶振时设模拟，时钟输入时 PA00 设数字输入。
            enable(Peripheral::GpioA);
            let gpioa = pac::GPIOA;
            unsafe {
                let analog = gpioa.analog().read().get_raw();
                match cfg.hse_mode {
                    HseMode::Oscillator => {
                        gpioa.analog().write(pac::gpio::Analog::new(analog | 0b11))
                    }
                    HseMode::ClockIn => {
                        gpioa.analog().write(pac::gpio::Analog::new(analog & !0b01));
                        let dir = gpioa.dir().read().get_raw();
                        gpioa.dir().write(pac::gpio::Dir::new(dir | 0b01));
                        let pur = gpioa.pur().read().get_raw();
                        gpioa.pur().write(pac::gpio::Pur::new(pur & !0b01));
                    }
                }
                let detcnt = (8_000_000_000u64 / cfg.hse_freq.raw().max(1) as u64) as u32;
                let raw = 0x0020_0000
                    | ((detcnt & 0x7FF) << 8)
                    | match cfg.hse_mode {
                        HseMode::Oscillator => 0,
                        HseMode::ClockIn => 1 << 6,
                    }
                    | (2 << 4) // WAITCYCLE_131072
                    | (cfg.hse_driver.min(15) as u32); // DIGFLT 保持关闭（对齐 C 库 FLT_CLOSE 默认值）
                s.hse().write(pac::sysctrl::Hse::new(raw));
                s.cr1().modify(|r| {
                    r.key()
                        .set(SYSCTRL_KEY)
                        .clkccs()
                        .set(true)
                        .hseccs()
                        .set(true)
                        .hseen()
                        .set(true)
                });
            }
            hse_ok = wait(|| unsafe { s.hse().read().stable().get() });
            if !hse_ok {
                // 起振失败就关掉 HSE，避免时钟失效检测一直重试。
                unsafe {
                    s.cr1()
                        .modify(|r| r.key().set(SYSCTRL_KEY).hseen().set(false))
                };
            }
        }

        if cfg.sysclk == SysClkSrc::Lsi || cfg.enable_lsi {
            let lsi_trim = read_trim(LSI_TRIM_ADDR, 0x3FF);
            unsafe {
                s.lsi()
                    .write(pac::sysctrl::Lsi::new(lsi_trim as u32 | (3 << 10))); // WAITCYCLE_258
                s.cr1()
                    .modify(|r| r.key().set(SYSCTRL_KEY).lsien().set(true));
            }
            lsi_ok = wait_slow(|| unsafe { s.lsi().read().stable().get() });
            if !lsi_ok {
                unsafe {
                    s.cr1()
                        .modify(|r| r.key().set(SYSCTRL_KEY).lsien().set(false))
                };
            }
        }

        if cfg.sysclk == SysClkSrc::Lse || cfg.enable_lse {
            enable(Peripheral::GpioB);
            let gpiob = pac::GPIOB;
            unsafe {
                let analog = gpiob.analog().read().get_raw();
                match cfg.lse_mode {
                    LseMode::Oscillator => {
                        gpiob.analog().write(pac::gpiob::Analog::new(analog | 0b11))
                    }
                    LseMode::ClockIn => {
                        gpiob
                            .analog()
                            .write(pac::gpiob::Analog::new(analog & !0b10));
                        let dir = gpiob.dir().read().get_raw();
                        gpiob.dir().write(pac::gpiob::Dir::new(dir | 0b10));
                        // C 库 SYSCTRL_LSE_Enable 的 ClockIn 分支还会清 PB01 上拉。
                        let pur = gpiob.pur().read().get_raw();
                        gpiob.pur().write(pac::gpiob::Pur::new(pur & !0b10));
                    }
                }
                let raw = 0x0000_0A20
                    | match cfg.lse_mode {
                        LseMode::Oscillator => 0,
                        LseMode::ClockIn => 1 << 6,
                    }
                    | cfg.lse_driver.min(15) as u32;
                s.lse().write(pac::sysctrl::Lse::new(raw));
                s.cr1().modify(|r| {
                    r.key()
                        .set(SYSCTRL_KEY)
                        .clkccs()
                        .set(true)
                        .lseccs()
                        .set(true)
                        .lseen()
                        .set(true)
                });
            }
            lse_ok = wait_slow(|| unsafe { s.lse().read().stable().get() });
            if !lse_ok {
                unsafe {
                    s.cr1()
                        .modify(|r| r.key().set(SYSCTRL_KEY).lseen().set(false))
                };
            }
        }

        // 目标振荡器没起来就回退到 HSI，绝不把 SYSCLK 切到未稳定的时钟。
        let effective = match cfg.sysclk {
            SysClkSrc::Hse if hse_ok => SysClkSrc::Hse,
            SysClkSrc::Lsi if lsi_ok => SysClkSrc::Lsi,
            SysClkSrc::Lse if lse_ok => SysClkSrc::Lse,
            _ => SysClkSrc::Hsi,
        };
        let base = match effective {
            // HSI 都没稳定的话，如实报告 0，让上层驱动能发现时钟异常。
            SysClkSrc::Hsi => {
                if hsi_ok {
                    hsi_freq
                } else {
                    0
                }
            }
            SysClkSrc::Hse => cfg.hse_freq.raw(),
            SysClkSrc::Lsi => LSI_FREQ,
            SysClkSrc::Lse => LSE_FREQ,
        };
        let new_hclk = base >> hclk_shift;
        set_flash_latency(old_hclk.max(new_hclk));

        unsafe {
            s.cr0().modify(|r| {
                r.key()
                    .set(SYSCTRL_KEY)
                    .sysclk()
                    .set(effective as u8)
                    .hclkprs()
                    .set(hclk_shift)
                    .pclkprs()
                    .set(pclk_shift)
            });
        }

        set_flash_latency(new_hclk);

        self.clocks = Clocks {
            sysclk: Hertz::hz(base),
            hclk: Hertz::hz(new_hclk),
            pclk: Hertz::hz(new_hclk >> pclk_shift),
            hsi: Hertz::hz(if hsi_ok { hsi_freq } else { 0 }),
            hse: Hertz::hz(if hse_ok { cfg.hse_freq.raw() } else { 0 }),
            lsi: Hertz::hz(if lsi_ok { LSI_FREQ } else { 0 }),
            lse: Hertz::hz(if lse_ok { LSE_FREQ } else { 0 }),
        };
        self.clocks
    }

    /// 当前（或上次 `freeze` 后）的时钟频率快照。
    #[inline]
    pub fn clocks(&self) -> Clocks {
        self.clocks
    }

    /// 使能外设时钟（`GPIOx::split` 等驱动内部也走这里）。
    #[inline]
    pub fn enable(&mut self, p: Peripheral) {
        enable(p);
    }

    /// 关闭外设时钟。
    #[inline]
    pub fn disable(&mut self, p: Peripheral) {
        disable(p);
    }

    /// 复位外设。
    #[inline]
    pub fn reset(&mut self, p: Peripheral) {
        reset(p);
    }

    /// 配置 MCO 引脚输出（PA04，AF 复用码 4，需先用
    /// `gpioa.pa4.into_alternate_push_pull::<4>()` 切好引脚）。
    ///
    /// 对应官方 C 库 `SYSCTRL_MCO_OUT(Source, Div)`；MCO 寄存器部分无需 KEY。
    pub fn enable_mco(&mut self, source: McoSource, div: McoDiv) {
        let raw = (source as u32) | ((div as u32) << 4);
        unsafe { self.sysctrl.mco().write(pac::sysctrl::Mco::new(raw)) };
    }

    /// 关闭 MCO 输出（引脚仍留在复用态，需要用户自己恢复）。
    pub fn disable_mco(&mut self) {
        unsafe { self.sysctrl.mco().write(pac::sysctrl::Mco::new(0)) };
    }

    /// 读取复位来源标志（POR/LVD/IWDT/PIN/LOCKUP/SYSRESETREQ），
    /// 位定义与 C 库 `SYSCTRL_RESETFLAG_XXX` 一致。
    pub fn reset_flags(&self) -> u32 {
        unsafe { self.sysctrl.resetflag().read().get_raw() }
    }

    /// 清除复位来源标志（写对应位 0 清零，同 C 库 `RESETFLAG &= ~flag`）。
    pub fn clear_reset_flags(&mut self, mask: u32) {
        let cur = self.reset_flags();
        unsafe {
            self.sysctrl
                .resetflag()
                .write(pac::sysctrl::Resetflag::new(cur & !mask));
        }
    }

    /// 使能内部 LSI（若未开启）并等待稳定，返回是否成功。
    ///
    /// IWDT / RTC / 部分滤波时钟以 LSI 为源；`freeze` 之外也可单独调用。
    /// 实现与 `freeze` 内部一致：装载出厂校准值后置 `CR1.LSIEN`。
    pub fn enable_lsi(&mut self) -> bool {
        let s = self.sysctrl;
        unsafe {
            if !s.cr1().read().lsien().get() {
                let lsi_trim = read_trim(LSI_TRIM_ADDR, 0x3FF);
                s.lsi()
                    .write(pac::sysctrl::Lsi::new(lsi_trim as u32 | (3 << 10)));
                s.cr1()
                    .modify(|r| r.key().set(SYSCTRL_KEY).lsien().set(true));
            }
            wait_slow(|| s.lsi().read().stable().get())
        }
    }

    /// 使能外部低速晶振 LSE（若未开启）并等待稳定，返回是否成功。
    ///
    /// 对应 C 库 `SYSCTRL_LSE_Enable(SYSCTRL_LSE_MODE_OSC, driver)`。
    /// 与 `freeze` 内部一致：PB00/PB01 设模拟、装载固定参数 `0x0000_0A20`、
    /// 同时开 CLKCCS+LSECCS 做失效自动切换。可用 `lse_mode()` / `lse_driver()`
    /// 配置前先用 `set_lse_config()`。
    pub fn enable_lse(&mut self) -> bool {
        let s = self.sysctrl;
        unsafe {
            if !s.cr1().read().lseen().get() {
                enable(Peripheral::GpioB);
                let gpiob = pac::GPIOB;
                let analog = gpiob.analog().read().get_raw();
                gpiob.analog().write(pac::gpiob::Analog::new(analog | 0b11));
                let raw = 0x0000_0A20u32 | 5; // DRIVER_LEVEL5（C 库 rcc_hsi_lse）
                s.lse().write(pac::sysctrl::Lse::new(raw));
                s.cr1().modify(|r| {
                    r.key()
                        .set(SYSCTRL_KEY)
                        .clkccs()
                        .set(true)
                        .lseccs()
                        .set(true)
                        .lseen()
                        .set(true)
                });
            }
            wait_slow(|| s.lse().read().stable().get())
        }
    }

    /// 关闭 LSE（对应 C 库 `SYSCTRL_LSE_Disable`）。
    pub fn disable_lse(&mut self) {
        unsafe {
            self.sysctrl
                .cr1()
                .modify(|r| r.key().set(SYSCTRL_KEY).lseen().set(false));
        }
    }

    /// 使能外部高速晶振 HSE（若未开启）并等待稳定，返回是否成功。
    ///
    /// 默认按 32 MHz 晶振配置（DETCNT = 8e9/32e6），驱动强度 5。
    /// 若实际晶振频率不同，请改用 `freeze(Config::default().hse_freq(...))`。
    pub fn enable_hse(&mut self) -> bool {
        let s = self.sysctrl;
        unsafe {
            if !s.cr1().read().hseen().get() {
                enable(Peripheral::GpioA);
                let gpioa = pac::GPIOA;
                let analog = gpioa.analog().read().get_raw();
                gpioa.analog().write(pac::gpio::Analog::new(analog | 0b11));
                let detcnt = (8_000_000_000u64 / DEFAULT_HSE_FREQ as u64) as u32;
                let raw = 0x0020_0000 | ((detcnt & 0x7FF) << 8) | (2 << 4) | 5;
                s.hse().write(pac::sysctrl::Hse::new(raw));
                s.cr1().modify(|r| {
                    r.key()
                        .set(SYSCTRL_KEY)
                        .clkccs()
                        .set(true)
                        .hseccs()
                        .set(true)
                        .hseen()
                        .set(true)
                });
            }
            wait(|| s.hse().read().stable().get())
        }
    }

    /// 关闭 HSE（对应 C 库 `SYSCTRL_HSE_Disable`）。
    pub fn disable_hse(&mut self) {
        unsafe {
            self.sysctrl
                .cr1()
                .modify(|r| r.key().set(SYSCTRL_KEY).hseen().set(false));
        }
    }

    /// 查询各振荡器稳定/失效状态：`(hsi, hse, lsi, lse)` 四位布尔。
    ///
    /// 直接读 `SYSCTRL.ISR`（无 KEY），对应 C 库 `SYSCTRL_GetFlagStatus`。
    pub fn oscillator_status(&self) -> (bool, bool, bool, bool) {
        unsafe {
            let isr = self.sysctrl.isr().read();
            (
                isr.hsistable().get(),
                isr.hsestable().get(),
                isr.lsistable().get(),
                isr.lsestable().get(),
            )
        }
    }

    /// 释放 SYSCTRL 句柄。
    pub fn free(self) -> pac::Sysctrl {
        self.sysctrl
    }
}

/// FLASH 等待周期：<= 24 MHz 为 0，> 24 MHz 为 1。
/// 手册里 `FLASH.CR2.WAIT` 与 `SYSCTRL.CR2.FLASHWAIT` 功能相同，两者都写。
fn set_flash_latency(hclk: u32) {
    let wait = u32::from(hclk > 24_000_000);
    enable(Peripheral::Flash);
    let flash = pac::FLASH;
    let s = pac::SYSCTRL;
    unsafe {
        flash
            .cr2()
            .write(pac::flash::Cr2::new(((FLASH_KEY as u32) << 16) | wait));
        s.cr2()
            .modify(|r| r.key().set(SYSCTRL_KEY).flashwait().set(wait as u8));
    }
}

/// 有界忙等。返回 `true` 表示条件在超时前满足，`false` 表示超时。
///
/// 用有界等待而不是死循环：晶振没焊/没起振时 `freeze()` 会回退到 HSI，
/// 而不是把整个芯片卡在这里。
#[inline]
fn wait(mut f: impl FnMut() -> bool) -> bool {
    for _ in 0..0x4_FFFF {
        if f() {
            return true;
        }
        core::hint::spin_loop();
    }
    false
}

/// 低速晶振（LSE 32.768 kHz / LSI）专用有界等待。
///
/// 32 kHz 晶振起振通常要 0.3~1 s，而 `wait()` 的 0x4FFFF 次循环在 48 MHz 下
/// 只有几十毫秒，会导致第一次 `enable_lse()` 误报失败。`wait_slow()` 放宽到
/// 约 1200 万次循环（48 MHz 下 ~250 ms，低速 HCLK 下更久），足以覆盖起振时间。
#[inline]
fn wait_slow(mut f: impl FnMut() -> bool) -> bool {
    for _ in 0..0xC0_0000 {
        if f() {
            return true;
        }
        core::hint::spin_loop();
    }
    false
}

#[inline]
fn read_trim(addr: usize, mask: u16) -> u16 {
    // 信息区里的校准值；读取是只读的，不会影响其他状态。
    unsafe { core::ptr::read_volatile(addr as *const u16) & mask }
}

/// 装载信息区的 HSI/LSI 校准值（等价于 C 库 `SystemInit()`），保留原分频位。
fn load_trim(s: &pac::Sysctrl) {
    let hsi_trim = read_trim(HSI_TRIM_ADDR, 0x7FF) as u32;
    let lsi_trim = read_trim(LSI_TRIM_ADDR, 0x3FF) as u32;
    unsafe {
        let hsi = s.hsi().read().get_raw();
        s.hsi()
            .write(pac::sysctrl::Hsi::new((hsi & !0x7FF) | hsi_trim));
        let lsi = s.lsi().read().get_raw();
        s.lsi()
            .write(pac::sysctrl::Lsi::new((lsi & !0x3FF) | lsi_trim));
    }
}

/// `SYSCTRL.constrain()` 扩展，和 `stm32f1xx-hal` 的用法一致。
pub trait RccExt {
    fn constrain(self) -> Rcc;
}

impl RccExt for pac::Sysctrl {
    fn constrain(self) -> Rcc {
        Rcc::new(self)
    }
}
