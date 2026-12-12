/*
MIT License

Copyright (c) 2026 cw32l010-rs contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

*/
// Generated from SVD 1.2, with svd2pac 0.8.0 on Tue, 10 Nov 2026 17:28:20 +0000
#![no_std]
#![allow(non_camel_case_types)]
#![doc = "CW32L010x8xx"]
#[doc(hidden)]
pub mod common;
#[doc(hidden)]
pub use crate::common::{
    AsPtr as _, Modify as _, NoBitfieldReg as _, Read as _, Reg as _, RegisterValue as _,
    ResetValue as _, Write as _,
};

#[cfg(feature = "adc")]
pub mod adc;
#[cfg(feature = "atim")]
pub mod atim;
#[cfg(feature = "btim1")]
pub mod btim;
#[cfg(feature = "crc")]
pub mod crc;
#[cfg(feature = "flash")]
pub mod flash;
#[cfg(feature = "gpioa")]
pub mod gpio;
#[cfg(feature = "gpiob")]
pub mod gpiob;
#[cfg(feature = "gtim1")]
pub mod gtim;
#[cfg(feature = "i2c1")]
pub mod i2c;
#[cfg(feature = "irmod")]
pub mod irmod;
#[cfg(feature = "iwdt")]
pub mod iwdt;
#[cfg(feature = "lptim")]
pub mod lptim;
#[cfg(feature = "lvd")]
pub mod lvd;
#[cfg(feature = "ram")]
pub mod ram;
#[cfg(feature = "rtc")]
pub mod rtc;
#[cfg(feature = "spi")]
pub mod spi;
#[cfg(feature = "sysctrl")]
pub mod sysctrl;
#[cfg(feature = "uart1")]
pub mod uart;
#[cfg(feature = "vc1")]
pub mod vc;
#[cfg(feature = "vcdiv")]
pub mod vcdiv;

#[cfg(feature = "adc")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Adc {
    ptr: *mut u8,
}
#[cfg(feature = "adc")]
pub const ADC: self::Adc = self::Adc {
    ptr: 0x40000000u32 as _,
};

#[cfg(feature = "atim")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Atim {
    ptr: *mut u8,
}
#[cfg(feature = "atim")]
pub const ATIM: self::Atim = self::Atim {
    ptr: 0x40001400u32 as _,
};

#[cfg(feature = "btim1")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Btim {
    ptr: *mut u8,
}
#[cfg(feature = "btim1")]
pub const BTIM1: self::Btim = self::Btim {
    ptr: 0x40004800u32 as _,
};

#[cfg(feature = "btim2")]
pub const BTIM2: self::Btim = self::Btim {
    ptr: 0x40004840u32 as _,
};

#[cfg(feature = "btim3")]
pub const BTIM3: self::Btim = self::Btim {
    ptr: 0x40004880u32 as _,
};

#[cfg(feature = "crc")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Crc {
    ptr: *mut u8,
}
#[cfg(feature = "crc")]
pub const CRC: self::Crc = self::Crc {
    ptr: 0x40023000u32 as _,
};

#[cfg(feature = "flash")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Flash {
    ptr: *mut u8,
}
#[cfg(feature = "flash")]
pub const FLASH: self::Flash = self::Flash {
    ptr: 0x40022000u32 as _,
};

#[cfg(feature = "gpioa")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpio {
    ptr: *mut u8,
}
#[cfg(feature = "gpioa")]
pub const GPIOA: self::Gpio = self::Gpio {
    ptr: 0x48000000u32 as _,
};

#[cfg(feature = "gpiob")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpiob {
    ptr: *mut u8,
}
#[cfg(feature = "gpiob")]
pub const GPIOB: self::Gpiob = self::Gpiob {
    ptr: 0x48000100u32 as _,
};

#[cfg(feature = "gtim1")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gtim {
    ptr: *mut u8,
}
#[cfg(feature = "gtim1")]
pub const GTIM1: self::Gtim = self::Gtim {
    ptr: 0x40001800u32 as _,
};

#[cfg(feature = "i2c1")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct I2C {
    ptr: *mut u8,
}
#[cfg(feature = "i2c1")]
pub const I2C1: self::I2C = self::I2C {
    ptr: 0x40005800u32 as _,
};

#[cfg(feature = "irmod")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Irmod {
    ptr: *mut u8,
}
#[cfg(feature = "irmod")]
pub const IRMOD: self::Irmod = self::Irmod {
    ptr: 0x40004080u32 as _,
};

#[cfg(feature = "iwdt")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Iwdt {
    ptr: *mut u8,
}
#[cfg(feature = "iwdt")]
pub const IWDT: self::Iwdt = self::Iwdt {
    ptr: 0x40005000u32 as _,
};

#[cfg(feature = "lptim")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lptim {
    ptr: *mut u8,
}
#[cfg(feature = "lptim")]
pub const LPTIM: self::Lptim = self::Lptim {
    ptr: 0x40006000u32 as _,
};

#[cfg(feature = "ram")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ram {
    ptr: *mut u8,
}
#[cfg(feature = "ram")]
pub const RAM: self::Ram = self::Ram {
    ptr: 0x40022400u32 as _,
};

#[cfg(feature = "uart1")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Uart {
    ptr: *mut u8,
}
#[cfg(feature = "uart1")]
pub const UART1: self::Uart = self::Uart {
    ptr: 0x40000c00u32 as _,
};

#[cfg(feature = "uart2")]
pub const UART2: self::Uart = self::Uart {
    ptr: 0x40001000u32 as _,
};

#[cfg(feature = "lvd")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lvd {
    ptr: *mut u8,
}
#[cfg(feature = "lvd")]
pub const LVD: self::Lvd = self::Lvd {
    ptr: 0x400000d0u32 as _,
};

#[cfg(feature = "rtc")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rtc {
    ptr: *mut u8,
}
#[cfg(feature = "rtc")]
pub const RTC: self::Rtc = self::Rtc {
    ptr: 0x40004400u32 as _,
};

#[cfg(feature = "spi")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Spi {
    ptr: *mut u8,
}
#[cfg(feature = "spi")]
pub const SPI: self::Spi = self::Spi {
    ptr: 0x40000800u32 as _,
};

#[cfg(feature = "sysctrl")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sysctrl {
    ptr: *mut u8,
}
#[cfg(feature = "sysctrl")]
pub const SYSCTRL: self::Sysctrl = self::Sysctrl {
    ptr: 0x40004000u32 as _,
};

#[cfg(feature = "vc1")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Vc {
    ptr: *mut u8,
}
#[cfg(feature = "vc1")]
pub const VC1: self::Vc = self::Vc {
    ptr: 0x400000a4u32 as _,
};

#[cfg(feature = "vc2")]
pub const VC2: self::Vc = self::Vc {
    ptr: 0x400000b4u32 as _,
};

#[cfg(feature = "vcdiv")]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Vcdiv {
    ptr: *mut u8,
}
#[cfg(feature = "vcdiv")]
pub const VCDIV: self::Vcdiv = self::Vcdiv {
    ptr: 0x400000a0u32 as _,
};

pub use cortex_m::peripheral::Peripherals as CorePeripherals;
pub use cortex_m::peripheral::{CBP, CPUID, DCB, DWT, FPB, ITM, NVIC, SCB, SYST, TPIU};
#[doc = "Number available in the NVIC for configuring priority"]
pub const NVIC_PRIO_BITS: u8 = 2;
#[doc(hidden)]
pub union Vector {
    _handler: unsafe extern "C" fn(),
    _reserved: u32,
}
#[cfg(feature = "rt")]
pub use self::Interrupt as interrupt;
#[cfg(feature = "rt")]
pub use cortex_m_rt::interrupt;
#[cfg(feature = "rt")]
pub mod interrupt_handlers {
    extern "C" {
        pub fn WDT();
        pub fn LVD();
        pub fn RTC();
        pub fn FLASHRAM();
        pub fn SYSCTRL();
        pub fn GPIOA();
        pub fn GPIOB();
        pub fn ADC();
        pub fn ATIM();
        pub fn VC1();
        pub fn VC2();
        pub fn GTIM1();
        pub fn LPTIM();
        pub fn BTIM1();
        pub fn BTIM2();
        pub fn BTIM3();
        pub fn I2C1();
        pub fn SPI();
        pub fn UART1();
        pub fn UART2();
        pub fn CLKFAULT();
    }
}
#[cfg(feature = "rt")]
#[doc(hidden)]
#[link_section = ".vector_table.interrupts"]
#[no_mangle]
pub static __INTERRUPTS: [Vector; 32] = [
    Vector {
        _handler: interrupt_handlers::WDT,
    },
    Vector {
        _handler: interrupt_handlers::LVD,
    },
    Vector {
        _handler: interrupt_handlers::RTC,
    },
    Vector {
        _handler: interrupt_handlers::FLASHRAM,
    },
    Vector {
        _handler: interrupt_handlers::SYSCTRL,
    },
    Vector {
        _handler: interrupt_handlers::GPIOA,
    },
    Vector {
        _handler: interrupt_handlers::GPIOB,
    },
    Vector { _reserved: 0 },
    Vector { _reserved: 0 },
    Vector { _reserved: 0 },
    Vector { _reserved: 0 },
    Vector { _reserved: 0 },
    Vector {
        _handler: interrupt_handlers::ADC,
    },
    Vector {
        _handler: interrupt_handlers::ATIM,
    },
    Vector {
        _handler: interrupt_handlers::VC1,
    },
    Vector {
        _handler: interrupt_handlers::VC2,
    },
    Vector {
        _handler: interrupt_handlers::GTIM1,
    },
    Vector { _reserved: 0 },
    Vector { _reserved: 0 },
    Vector {
        _handler: interrupt_handlers::LPTIM,
    },
    Vector {
        _handler: interrupt_handlers::BTIM1,
    },
    Vector {
        _handler: interrupt_handlers::BTIM2,
    },
    Vector {
        _handler: interrupt_handlers::BTIM3,
    },
    Vector {
        _handler: interrupt_handlers::I2C1,
    },
    Vector { _reserved: 0 },
    Vector {
        _handler: interrupt_handlers::SPI,
    },
    Vector { _reserved: 0 },
    Vector {
        _handler: interrupt_handlers::UART1,
    },
    Vector {
        _handler: interrupt_handlers::UART2,
    },
    Vector { _reserved: 0 },
    Vector { _reserved: 0 },
    Vector {
        _handler: interrupt_handlers::CLKFAULT,
    },
];
#[doc = "Enumeration of all the interrupts."]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Interrupt {
    #[doc = "Watch Dog Timer Interrupt"]
    WDT = 0,

    #[doc = "Low Voltage Detect Interrupt"]
    LVD = 1,

    #[doc = "Real Time Clock Interrupt"]
    RTC = 2,

    #[doc = "Flash/RAM Interrupt"]
    FLASHRAM = 3,

    #[doc = "SYSCTRL Interupt"]
    SYSCTRL = 4,

    #[doc = "GPIOA Interrupt"]
    GPIOA = 5,

    #[doc = "GPIOB Interrupt"]
    GPIOB = 6,

    #[doc = "ADC Interrupt"]
    ADC = 12,

    #[doc = "Advanced Timer Interrupt"]
    ATIM = 13,

    #[doc = "Voltage Comparator 1 Interrupt"]
    VC1 = 14,

    #[doc = "Voltage Comparator 2 Interrupt"]
    VC2 = 15,

    #[doc = "General Timer1 Interrupt"]
    GTIM1 = 16,

    #[doc = "LPTIM Interrupt"]
    LPTIM = 19,

    #[doc = "Base Timer1 Interrupt"]
    BTIM1 = 20,

    #[doc = "Base Timer2 Interrupt"]
    BTIM2 = 21,

    #[doc = "Base Timer3 Interrupt"]
    BTIM3 = 22,

    #[doc = "I2C1 Interrupt"]
    I2C1 = 23,

    #[doc = "SPI Interrupt"]
    SPI = 25,

    #[doc = "UART1 Interrupt"]
    UART1 = 27,

    #[doc = "UART2 Interrupt"]
    UART2 = 28,

    #[doc = "Clock Fault Interupt"]
    CLKFAULT = 31,
}
unsafe impl cortex_m::interrupt::InterruptNumber for Interrupt {
    #[inline(always)]
    fn number(self) -> u16 {
        self as u16
    }
}

#[allow(non_snake_case)]
/// Required for compatibility with RTIC and other frameworks
pub struct Peripherals {
    #[cfg(feature = "adc")]
    pub ADC: self::Adc,
    #[cfg(feature = "atim")]
    pub ATIM: self::Atim,
    #[cfg(feature = "btim1")]
    pub BTIM1: self::Btim,
    #[cfg(feature = "btim2")]
    pub BTIM2: self::Btim,
    #[cfg(feature = "btim3")]
    pub BTIM3: self::Btim,
    #[cfg(feature = "crc")]
    pub CRC: self::Crc,
    #[cfg(feature = "flash")]
    pub FLASH: self::Flash,
    #[cfg(feature = "gpioa")]
    pub GPIOA: self::Gpio,
    #[cfg(feature = "gpiob")]
    pub GPIOB: self::Gpiob,
    #[cfg(feature = "gtim1")]
    pub GTIM1: self::Gtim,
    #[cfg(feature = "i2c1")]
    pub I2C1: self::I2C,
    #[cfg(feature = "irmod")]
    pub IRMOD: self::Irmod,
    #[cfg(feature = "iwdt")]
    pub IWDT: self::Iwdt,
    #[cfg(feature = "lptim")]
    pub LPTIM: self::Lptim,
    #[cfg(feature = "ram")]
    pub RAM: self::Ram,
    #[cfg(feature = "uart1")]
    pub UART1: self::Uart,
    #[cfg(feature = "uart2")]
    pub UART2: self::Uart,
    #[cfg(feature = "lvd")]
    pub LVD: self::Lvd,
    #[cfg(feature = "rtc")]
    pub RTC: self::Rtc,
    #[cfg(feature = "spi")]
    pub SPI: self::Spi,
    #[cfg(feature = "sysctrl")]
    pub SYSCTRL: self::Sysctrl,
    #[cfg(feature = "vc1")]
    pub VC1: self::Vc,
    #[cfg(feature = "vc2")]
    pub VC2: self::Vc,
    #[cfg(feature = "vcdiv")]
    pub VCDIV: self::Vcdiv,
}

impl Peripherals {
    /// Returns Peripheral struct multiple times
    /// Required for compatibility with RTIC and other frameworks
    #[inline]
    pub fn take() -> Option<Self> {
        Some(Self::steal())
    }

    /// Returns Peripheral struct multiple times
    /// Required for compatibility with RTIC and other frameworks
    #[inline]
    pub fn steal() -> Self {
        Peripherals {
            #[cfg(feature = "adc")]
            ADC: crate::ADC,
            #[cfg(feature = "atim")]
            ATIM: crate::ATIM,
            #[cfg(feature = "btim1")]
            BTIM1: crate::BTIM1,
            #[cfg(feature = "btim2")]
            BTIM2: crate::BTIM2,
            #[cfg(feature = "btim3")]
            BTIM3: crate::BTIM3,
            #[cfg(feature = "crc")]
            CRC: crate::CRC,
            #[cfg(feature = "flash")]
            FLASH: crate::FLASH,
            #[cfg(feature = "gpioa")]
            GPIOA: crate::GPIOA,
            #[cfg(feature = "gpiob")]
            GPIOB: crate::GPIOB,
            #[cfg(feature = "gtim1")]
            GTIM1: crate::GTIM1,
            #[cfg(feature = "i2c1")]
            I2C1: crate::I2C1,
            #[cfg(feature = "irmod")]
            IRMOD: crate::IRMOD,
            #[cfg(feature = "iwdt")]
            IWDT: crate::IWDT,
            #[cfg(feature = "lptim")]
            LPTIM: crate::LPTIM,
            #[cfg(feature = "ram")]
            RAM: crate::RAM,
            #[cfg(feature = "uart1")]
            UART1: crate::UART1,
            #[cfg(feature = "uart2")]
            UART2: crate::UART2,
            #[cfg(feature = "lvd")]
            LVD: crate::LVD,
            #[cfg(feature = "rtc")]
            RTC: crate::RTC,
            #[cfg(feature = "spi")]
            SPI: crate::SPI,
            #[cfg(feature = "sysctrl")]
            SYSCTRL: crate::SYSCTRL,
            #[cfg(feature = "vc1")]
            VC1: crate::VC1,
            #[cfg(feature = "vc2")]
            VC2: crate::VC2,
            #[cfg(feature = "vcdiv")]
            VCDIV: crate::VCDIV,
        }
    }
}
