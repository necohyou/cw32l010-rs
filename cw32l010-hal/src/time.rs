//! 频率、波特率等轻量数值类型。
//!
//! 不引入 `fugit` 之类的依赖，保持 HAL 依赖树精简；用法与 `stm32f1xx-hal` 一致：
//! ```ignore
//! let clocks = rcc.freeze(Config::default().hsi_div(6));   // 48/6 = 8 MHz
//! let serial = Serial::new(uart, pins, 115200.bps(), &clocks);
//! ```

/// 频率（Hz）。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Hertz(pub u32);

impl Hertz {
    pub const fn hz(hz: u32) -> Self {
        Self(hz)
    }
    pub const fn khz(khz: u32) -> Self {
        Self(khz * 1_000)
    }
    pub const fn mhz(mhz: u32) -> Self {
        Self(mhz * 1_000_000)
    }
    pub const fn raw(self) -> u32 {
        self.0
    }
}

impl From<u32> for Hertz {
    fn from(v: u32) -> Self {
        Self(v)
    }
}

impl From<Hertz> for u32 {
    fn from(v: Hertz) -> Self {
        v.0
    }
}

/// 波特率（bit/s）。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Bps(pub u32);

impl Bps {
    pub const fn new(bps: u32) -> Self {
        Self(bps)
    }
    pub const fn raw(self) -> u32 {
        self.0
    }
}

impl From<u32> for Bps {
    fn from(v: u32) -> Self {
        Self(v)
    }
}

impl From<Bps> for u32 {
    fn from(v: Bps) -> Self {
        v.0
    }
}

/// `u32` 的频率/波特率扩展方法，导入 prelude 后可用 `48.MHz()`、`9600.bps()`。
#[allow(non_snake_case)]
pub trait U32Ext {
    fn Hz(self) -> Hertz;
    fn kHz(self) -> Hertz;
    fn MHz(self) -> Hertz;
    fn bps(self) -> Bps;
}

impl U32Ext for u32 {
    #[inline]
    fn Hz(self) -> Hertz {
        Hertz::hz(self)
    }
    #[inline]
    fn kHz(self) -> Hertz {
        Hertz::khz(self)
    }
    #[inline]
    fn MHz(self) -> Hertz {
        Hertz::mhz(self)
    }
    #[inline]
    fn bps(self) -> Bps {
        Bps::new(self)
    }
}
