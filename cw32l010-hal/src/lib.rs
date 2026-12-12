#![no_std]
#![doc = include_str!("../../README.md")]

//! # cw32l010-rs
//!
//! 武汉芯源（WHXY）**CW32L010** 单芯片 HAL：Cortex-M0+，64 KiB Flash / 4 KiB SRAM。
//! API 风格参考 `rp-hal` / `stm32f1xx-hal`：typestate GPIO、所有权式外设驱动、`embedded-hal 1.0`。
//!
//! 寄存器层由 `svd2pac` 从厂商 CMSIS-SVD 生成，见 [`pac`]。

pub use cw32l010_rs_pac as pac;

pub mod adc;
pub mod atim;
pub mod crc;
pub mod delay;
pub mod flash;
pub mod gpio;
pub mod gtimer;
pub mod i2c;
pub mod iwdt;
pub mod lptim;
pub mod rcc;
pub mod rtc;
pub mod spi;
pub mod time;
pub mod timer;
pub mod uart;
pub mod vc;

pub mod prelude;

pub use time::{Bps, Hertz};

use core::cell::Cell;

/// svd2pac 生成的外设句柄是 `Copy` 的。如果直接暴露 `pub` 字段，用户可以
/// 把同一个句柄复制两份，然后把同一个端口 split 两次，得到两个控制同一组
/// 寄存器的 `Pin`。
///
/// 这里把每个外设放进 `Option`，只提供 `&mut self` 的取用方法：取走一次后
/// 就是 `None`，从 API 层面保证“一个外设只有一个所有者”。
macro_rules! peripherals {
    ($(($name:ident, $ty:ty, $const:expr)),+ $(,)?) => {
        /// 全部外设的单例集合。
        pub struct Peripherals {
            $( $name: Option<$ty>, )+
        }

        impl Peripherals {
            $(
                /// 取走该外设；重复取用会 panic。
                #[inline]
                pub fn $name(&mut self) -> $ty {
                    self.$name
                        .take()
                        .expect(concat!(stringify!($name), " was already taken"))
                }
            )+

            /// 绕过单例检查，直接构造全部外设。
            ///
            /// # Safety
            /// 调用者必须保证不会对同一外设产生冲突的别名访问。
            pub unsafe fn steal() -> Self {
                Self {
                    $( $name: Some($const), )+
                }
            }
        }
    };
}

peripherals! {
    (adc,     pac::Adc,    pac::ADC),
    (atim,    pac::Atim,   pac::ATIM),
    (btim1,   pac::Btim,   pac::BTIM1),
    (btim2,   pac::Btim,   pac::BTIM2),
    (btim3,   pac::Btim,   pac::BTIM3),
    (crc,     pac::Crc,    pac::CRC),
    (flash,   pac::Flash,  pac::FLASH),
    (gpioa,   crate::gpio::GpioA, crate::gpio::GpioA(pac::GPIOA)),
    (gpiob,   crate::gpio::GpioB, crate::gpio::GpioB(pac::GPIOB)),
    (gtim1,   pac::Gtim,   pac::GTIM1),
    (i2c1,    pac::I2C,    pac::I2C1),
    (irmod,   pac::Irmod,  pac::IRMOD),
    (iwdt,    pac::Iwdt,   pac::IWDT),
    (lptim,   pac::Lptim,  pac::LPTIM),
    (ram,     pac::Ram,    pac::RAM),
    (uart1,   pac::Uart,   pac::UART1),
    (uart2,   pac::Uart,   pac::UART2),
    (lvd,     pac::Lvd,    pac::LVD),
    (rtc,     pac::Rtc,    pac::RTC),
    (spi,     pac::Spi,    pac::SPI),
    (sysctrl, pac::Sysctrl, pac::SYSCTRL),
    (vc1,     pac::Vc,     pac::VC1),
    (vc2,     pac::Vc,     pac::VC2),
    (vcdiv,   pac::Vcdiv,  pac::VCDIV),
}

static TAKEN: cortex_m::interrupt::Mutex<Cell<bool>> =
    cortex_m::interrupt::Mutex::new(Cell::new(false));

impl Peripherals {
    /// 取得全部外设（进程生命周期内只能成功一次）。
    ///
    /// 用临界区保护标志位：即使主循环和中断同时调用，也只有一个能成功。
    pub fn take() -> Option<Self> {
        cortex_m::interrupt::free(|cs| {
            let taken = TAKEN.borrow(cs);
            if taken.get() {
                None
            } else {
                taken.set(true);
                // SAFETY: 上面的标志位保证只会执行一次。
                Some(unsafe { Self::steal() })
            }
        })
    }
}

/// 复位后默认时钟：HSI 48 MHz / 12 = 4 MHz，HCLK/PCLK 不分频。
pub const DEFAULT_SYSCLK_HZ: u32 = 4_000_000;
/// Flash 容量（CW32L010x8）。
pub const FLASH_SIZE: u32 = 64 * 1024;
/// SRAM 容量（注意只有 4 KiB，同系列 CW32L012 是 8 KiB）。
pub const SRAM_SIZE: u32 = 4 * 1024;
