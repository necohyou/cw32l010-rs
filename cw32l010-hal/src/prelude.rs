//! 常用 trait 一次性导入：`use cw32l010_hal::prelude::*;`

pub use crate::gpio::GpioExt as _cw32l010_GpioExt;
pub use crate::rcc::RccExt as _cw32l010_RccExt;
pub use crate::time::U32Ext as _cw32l010_U32Ext;

pub use core::fmt::Write as _;
pub use embedded_hal::delay::DelayNs as _;
pub use embedded_hal::digital::{InputPin as _, OutputPin as _};
pub use embedded_hal::i2c::I2c as _;
pub use embedded_hal::spi::SpiBus as _;
pub use embedded_io::{Read as _, Write as _};
