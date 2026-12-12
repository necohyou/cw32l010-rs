//! 实时时钟 RTC（BCD 日历 + 可编程分频）。
//!
//! 关键点：
//! - 所有寄存器写入都要先 `KEY=0xCA`、`KEY=0x53` 解锁，写完 `KEY=0xCA`、`KEY=0x55` 上锁；
//! - `CR0.START` 才让日历走时；
//! - `CR1.SOURCE` 选时钟源（LSE / HSE / LSI / HSIOSC），本板无 LSE，验证用 LSI；
//! - 运行时写 `TIME/DATE` 需要先置 `CR1.ACCESS` 并等待 `CR1.WINDOW`。
//!
//! 时间/日期都是 **BCD** 编码：`0x21` 表示 21 年、`0x59` 表示 59 分。

use crate::pac::{self, common::RegisterValue};
use crate::rcc::{self, Peripheral};

pub use crate::pac::common::{Modify, Read, Reg, Write};

const KEY1: u8 = 0xCA;
const KEY2: u8 = 0x53;
const LOCK: u8 = 0x55;

/// RTC 时钟源（`CR1.SOURCE`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockSource {
    Lse = 0,
    Hse = 1,
    Lsi = 2,
    HsiOsc = 3,
}

/// 时间（BCD）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

/// 日期（BCD）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    pub year: u8,
    pub month: u8,
    pub day: u8,
    /// 0=周日 … 6=周六
    pub week: u8,
}

/// RTC 驱动。
pub struct Rtc {
    rtc: pac::Rtc,
}

impl Rtc {
    pub fn new(rtc: pac::Rtc) -> Self {
        rcc::enable(Peripheral::Rtc);
        Self { rtc }
    }

    #[inline]
    fn unlock(&self) {
        unsafe {
            self.rtc.key().write(pac::rtc::Key::new(KEY1 as u32));
            self.rtc.key().write(pac::rtc::Key::new(KEY2 as u32));
        }
    }

    #[inline]
    fn lock(&self) {
        unsafe {
            self.rtc.key().write(pac::rtc::Key::new(KEY1 as u32));
            self.rtc.key().write(pac::rtc::Key::new(LOCK as u32));
        }
    }

    /// 选择时钟源（调用前必须先启动对应振荡器）。
    pub fn set_source(&mut self, source: ClockSource) {
        self.unlock();
        unsafe {
            self.rtc
                .cr1()
                .write(pac::rtc::Cr1::new((source as u32) << 8))
        };
        self.lock();
    }

    /// 24 小时制 + 启停。
    pub fn set_24h(&mut self, on: bool) {
        self.unlock();
        unsafe { self.rtc.cr0().modify(|r| r.h24().set(on)) };
        self.lock();
    }

    pub fn start(&mut self) {
        self.unlock();
        unsafe { self.rtc.cr0().modify(|r| r.start().set(true)) };
        self.lock();
    }

    pub fn stop(&mut self) {
        self.unlock();
        unsafe { self.rtc.cr0().modify(|r| r.start().set(false)) };
        self.lock();
    }

    pub fn is_running(&self) -> bool {
        unsafe { self.rtc.cr0().read().start().get() }
    }

    /// 设置时间（BCD）。运行中也可以写：先请求 ACCESS 并等 WINDOW。
    pub fn set_time(&mut self, t: Time) {
        self.unlock();
        unsafe {
            if self.rtc.cr0().read().start().get() {
                self.rtc.cr1().modify(|r| r.access().set(true));
                while !self.rtc.cr1().read().window().get() {}
            }
            self.rtc.time().write(pac::rtc::Time::new(
                ((t.hour as u32) << 16) | ((t.minute as u32) << 8) | t.second as u32,
            ));
            self.rtc.cr1().modify(|r| r.access().set(false));
        }
        self.lock();
    }

    /// 设置日期（BCD）。
    pub fn set_date(&mut self, d: Date) {
        self.unlock();
        unsafe {
            if self.rtc.cr0().read().start().get() {
                self.rtc.cr1().modify(|r| r.access().set(true));
                while !self.rtc.cr1().read().window().get() {}
            }
            self.rtc.date().write(pac::rtc::Date::new(
                ((d.year as u32) << 16)
                    | ((d.week as u32) << 13)
                    | ((d.month as u32) << 8)
                    | d.day as u32,
            ));
            self.rtc.cr1().modify(|r| r.access().set(false));
        }
        self.lock();
    }

    /// 读时间。寄存器可能正在更新，双读一致才采信。
    pub fn time(&self) -> Time {
        let mut raw = unsafe { self.rtc.time().read().get_raw() };
        for _ in 0..8 {
            let again = unsafe { self.rtc.time().read().get_raw() };
            if again == raw {
                break;
            }
            raw = again;
        }
        Time {
            hour: ((raw >> 16) & 0x3F) as u8,
            minute: ((raw >> 8) & 0x7F) as u8,
            second: (raw & 0x7F) as u8,
        }
    }

    /// 读日期（同样双读）。
    pub fn date(&self) -> Date {
        let mut raw = unsafe { self.rtc.date().read().get_raw() };
        for _ in 0..8 {
            let again = unsafe { self.rtc.date().read().get_raw() };
            if again == raw {
                break;
            }
            raw = again;
        }
        Date {
            year: ((raw >> 16) & 0xFF) as u8,
            week: ((raw >> 13) & 0x7) as u8,
            month: ((raw >> 8) & 0x1F) as u8,
            day: (raw & 0x3F) as u8,
        }
    }

    /// 0.5 秒 / 1 秒等周期中断（`CR0.INTERVAL`）。
    pub fn set_interval(&mut self, code: u8) {
        self.unlock();
        unsafe { self.rtc.cr0().modify(|r| r.interval().set(code & 0x7)) };
        self.lock();
    }
}

/// BCD → 二进制。
#[inline]
pub fn bcd_to_bin(v: u8) -> u8 {
    (v >> 4) * 10 + (v & 0x0F)
}

/// 二进制 → BCD。
#[inline]
pub fn bin_to_bcd(v: u8) -> u8 {
    ((v / 10) << 4) | (v % 10)
}
