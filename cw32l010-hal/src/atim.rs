//! 高级定时器 ATIM：时基、PWM（含互补输出与死区）、PWM 输入、正交编码、外部 ETR 计数。
//!
//! 与 GTIM 的差别：
//! - 有 `BDTR.MOE` 主输出使能，**不开 MOE 引脚不会有波形**（最容易踩的坑）；
//! - 有 CH1N/CH2N/CH3N 互补输出与 `BDTR.DTG` 死区；
//! - 有重复计数器 `RCR`；
//! - 支持正交编码（`SMCR.SMS=1..3`）与外部时钟（`SMS=7 + TS=ETRF`）。
//!
//! 引脚复用由调用方完成，例如 ATIM_CH1 = PB04(AF7) / PB00(AF7)，ATIM_CH1N = PA02(AF7)。

use crate::pac::{self, common::RegisterValue};
use crate::rcc::{self, Clocks, Peripheral};
use crate::time::Hertz;

pub use crate::pac::common::{Modify, Read, Reg, Write};

/// PWM / 捕获通道。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Ch1,
    Ch2,
    Ch3,
    Ch4,
}

/// 计数方向。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

/// 对齐方式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    /// 边沿对齐（向上/向下计数）。
    Edge,
    /// 中心对齐，比较中断发生在上下计数两端。
    CenterBoth,
    CenterUp,
    CenterDown,
}

/// ETR 有效边沿。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Etp {
    Rising,
    Falling,
}

/// ATIM 驱动。
pub struct Atim {
    tim: pac::Atim,
    pclk: u32,
}

impl Atim {
    pub fn new(tim: pac::Atim, clocks: &Clocks) -> Self {
        rcc::enable(Peripheral::Atim);
        Self {
            tim,
            pclk: clocks.pclk().raw().max(1),
        }
    }

    pub fn free(self) -> pac::Atim {
        self.tim
    }

    fn pclk(&self) -> u32 {
        self.pclk
    }

    // ---- 时基 ----

    pub fn set_direction(&mut self, dir: Direction) {
        unsafe {
            self.tim
                .cr1()
                .modify(|r| r.dir().set(matches!(dir, Direction::Down)));
        }
    }

    /// 设置对齐方式（`CR1.CMS`）。
    pub fn set_align(&mut self, align: Align) {
        let cms = match align {
            Align::Edge => 0,
            Align::CenterBoth => 1,
            Align::CenterUp => 2,
            Align::CenterDown => 3,
        };
        unsafe { self.tim.cr1().modify(|r| r.cms().set(cms)) }
    }

    /// 设置重复计数（`RCR`）：每 `rcr+1` 次溢出产生一次更新事件。
    pub fn set_repetition(&mut self, rcr: u8) {
        unsafe { self.tim.rcr().write(pac::atim::Rcr::new(rcr as u32)) }
    }

    /// 按频率启动连续计数。
    pub fn start_frequency(&mut self, freq: Hertz) {
        let ticks = (self.pclk() / freq.raw().max(1)).max(1);
        let (psc, arr) = split_divider(ticks);
        self.configure(psc, arr, false);
        unsafe { self.tim.cr1().modify(|r| r.cen().set(true)) }
    }

    /// 单次计数（`OPM`）。
    pub fn start_one_shot(&mut self, cycles: u32) {
        let (psc, arr) = split_divider(cycles.max(1));
        self.configure(psc, arr, true);
        unsafe { self.tim.cr1().modify(|r| r.cen().set(true)) }
    }

    fn configure(&mut self, psc: u16, arr: u16, one_pulse: bool) {
        unsafe {
            self.tim.psc().write(pac::atim::Psc::new(psc as u32));
            self.tim.arr().write(pac::atim::Arr::new(arr as u32));
            self.tim.cnt().write(pac::atim::Cnt::new(0));
            self.tim.icr().write(pac::atim::Icr::new(0));
            self.tim.cr1().modify(|r| {
                r.arpe()
                    .set(false)
                    .opm()
                    .set(one_pulse)
                    .udis()
                    .set(false)
                    .cms()
                    .set(0)
                    .dir()
                    .set(false)
            });
            self.tim.egr().write(pac::atim::Egr::new(1));
            self.tim.icr().write(pac::atim::Icr::new(0));
        }
    }

    pub fn start(&mut self) {
        unsafe { self.tim.cr1().modify(|r| r.cen().set(true)) }
    }

    pub fn stop(&mut self) {
        unsafe { self.tim.cr1().modify(|r| r.cen().set(false)) }
    }

    /// 配置主模式 TRGO 输出源（`CR2.MMS`）。
    ///
    /// - `0` = 禁止
    /// - `2` = 更新事件（常用于触发 ADC）
    /// - `3` = CC1 比较匹配
    pub fn set_master_trgo(&mut self, mode: u8) {
        unsafe {
            self.tim.cr2().modify(|r| r.mms().set(mode & 7));
        }
    }

    #[inline]
    pub fn counter(&self) -> u16 {
        unsafe { self.tim.cnt().read().cnt().get() }
    }

    pub fn reset_counter(&mut self) {
        unsafe { self.tim.cnt().write(pac::atim::Cnt::new(0)) }
    }

    pub fn set_reload(&mut self, arr: u16) {
        unsafe { self.tim.arr().write(pac::atim::Arr::new(arr as u32)) }
    }

    // ---- PWM 输出 ----

    /// 单路 PWM（PWM 模式 1）。
    pub fn start_pwm(&mut self, channel: Channel, freq: Hertz, permille: u16) {
        let (psc, arr) = self.setup_pwm_timebase(freq);
        let compare = ((arr as u32 + 1) * permille.min(1000) as u32 / 1000) as u16;
        self.set_compare(channel, compare);
        self.config_output(channel, false);
        self.enable_main_outputs(true);
        unsafe {
            let _ = psc;
            self.tim.egr().write(pac::atim::Egr::new(1));
            self.tim.cr1().modify(|r| r.cen().set(true));
        }
    }

    /// 互补 PWM：主输出 + 反相输出，插入 `dead_time` 个计数时钟的死区。
    ///
    /// `dead_time` 会按手册公式编码进 `BDTR.DTG`（1..=1008 个计数时钟）。
    pub fn start_pwm_complementary(
        &mut self,
        channel: Channel,
        freq: Hertz,
        permille: u16,
        dead_time: u16,
    ) {
        let (_, arr) = self.setup_pwm_timebase(freq);
        let compare = ((arr as u32 + 1) * permille.min(1000) as u32 / 1000) as u16;
        self.set_compare(channel, compare);
        self.config_output(channel, true);
        self.set_dead_time(dead_time);
        unsafe {
            // AOE=1：刹车解除后自动恢复输出（与官方示例一致）。
            self.tim
                .bdtr()
                .modify(|r| r.moe().set(true).aoe().set(true));
            self.tim.egr().write(pac::atim::Egr::new(1));
            self.tim.cr1().modify(|r| r.cen().set(true));
        }
    }

    fn setup_pwm_timebase(&mut self, freq: Hertz) -> (u16, u16) {
        let ticks = (self.pclk() / freq.raw().max(1)).max(2);
        let (psc, arr) = split_divider(ticks);
        unsafe {
            self.tim.psc().write(pac::atim::Psc::new(psc as u32));
            self.tim.arr().write(pac::atim::Arr::new(arr as u32));
            self.tim.cnt().write(pac::atim::Cnt::new(0));
            self.tim
                .cr1()
                .modify(|r| r.arpe().set(true).cms().set(0).dir().set(false));
        }
        (psc, arr)
    }

    /// 主输出总开关（`BDTR.MOE`）。互补输出必须打开它。
    #[inline]
    pub fn enable_main_outputs(&mut self, on: bool) {
        unsafe { self.tim.bdtr().modify(|r| r.moe().set(on)) }
    }

    /// 死区（单位：计数时钟）。`dead_time` 为 0 时关闭死区。
    pub fn set_dead_time(&mut self, dead_time: u16) {
        let dtg = encode_dead_time(dead_time);
        unsafe { self.tim.bdtr().modify(|r| r.dtg().set(dtg)) }
    }

    /// 运行中修改占空比。
    pub fn set_duty(&mut self, channel: Channel, permille: u16) {
        let arr = unsafe { self.tim.arr().read().arr().get() } as u32;
        let compare = ((arr + 1) * permille.min(1000) as u32 / 1000) as u16;
        self.set_compare(channel, compare);
    }

    pub fn set_compare(&mut self, channel: Channel, value: u16) {
        unsafe {
            match channel {
                Channel::Ch1 => self.tim.ccr1().write(pac::atim::Ccr1::new(value as u32)),
                Channel::Ch2 => self.tim.ccr2().write(pac::atim::Ccr2::new(value as u32)),
                Channel::Ch3 => self.tim.ccr3().write(pac::atim::Ccr3::new(value as u32)),
                Channel::Ch4 => self.tim.ccr4().write(pac::atim::Ccr4::new(value as u32)),
            }
        }
    }

    pub fn pwm_frequency(&self) -> u32 {
        let psc = unsafe { self.tim.psc().read().psc().get() } as u32 + 1;
        let arr = unsafe { self.tim.arr().read().arr().get() } as u32 + 1;
        self.pclk() / (psc * arr)
    }

    fn config_output(&mut self, channel: Channel, complementary: bool) {
        unsafe {
            match channel {
                Channel::Ch1 => self
                    .tim
                    .ccmr1cmp()
                    .modify(|r| r.cc1s().set(0).oc1pe().set(true).oc1m().set(OC_MODE_PWM1)),
                Channel::Ch2 => self
                    .tim
                    .ccmr1cmp()
                    .modify(|r| r.cc2s().set(0).oc2pe().set(true).oc2m().set(OC_MODE_PWM1)),
                Channel::Ch3 => self
                    .tim
                    .ccmr2cmp()
                    .modify(|r| r.cc3s().set(0).oc3pe().set(true).oc3m().set(OC_MODE_PWM1)),
                Channel::Ch4 => self
                    .tim
                    .ccmr2cmp()
                    .modify(|r| r.cc4s().set(0).oc4pe().set(true).oc4m().set(OC_MODE_PWM1)),
            }
            self.tim.ccer().modify(|r| match channel {
                Channel::Ch1 => r
                    .cc1e()
                    .set(true)
                    .cc1p()
                    .set(false)
                    .cc1ne()
                    .set(complementary),
                Channel::Ch2 => r
                    .cc2e()
                    .set(true)
                    .cc2p()
                    .set(false)
                    .cc2ne()
                    .set(complementary),
                Channel::Ch3 => r
                    .cc3e()
                    .set(true)
                    .cc3p()
                    .set(false)
                    .cc3ne()
                    .set(complementary),
                Channel::Ch4 => r.cc4e().set(true).cc4p().set(false),
            });
        }
    }

    pub fn disable_output(&mut self, channel: Channel) {
        unsafe {
            self.tim.ccer().modify(|r| match channel {
                Channel::Ch1 => r.cc1e().set(false).cc1ne().set(false),
                Channel::Ch2 => r.cc2e().set(false).cc2ne().set(false),
                Channel::Ch3 => r.cc3e().set(false).cc3ne().set(false),
                Channel::Ch4 => r.cc4e().set(false),
            });
        }
    }

    // ---- PWM 输入 ----

    /// CH1 上的 PWM 输入：TI1 上升沿进 CCR1（周期），下降沿进 CCR2（高电平宽度）。
    pub fn pwm_input(&mut self) {
        unsafe {
            self.tim.psc().write(pac::atim::Psc::new(0));
            self.tim.arr().write(pac::atim::Arr::new(0xFFFF));
            self.tim.cnt().write(pac::atim::Cnt::new(0));
            self.tim.icr().write(pac::atim::Icr::new(0));
            self.tim.ccmr1cap().modify(|r| {
                r.cc1s()
                    .set(1)
                    .ic1psc()
                    .set(0)
                    .ic1f()
                    .set(0)
                    .cc2s()
                    .set(2)
                    .ic2psc()
                    .set(0)
                    .ic2f()
                    .set(0)
            });
            self.tim.ccer().modify(|r| {
                r.cc1e()
                    .set(true)
                    .cc1p()
                    .set(false)
                    .cc2e()
                    .set(true)
                    .cc2p()
                    .set(true)
            });
            self.tim.smcr().modify(|r| r.ts().set(5).sms().set(4));
            self.tim.cr1().modify(|r| r.cen().set(true));
        }
    }

    #[inline]
    pub fn captured_period(&self) -> u16 {
        unsafe { self.tim.ccr1().read().ccr1().get() }
    }

    #[inline]
    pub fn captured_width(&self) -> u16 {
        unsafe { self.tim.ccr2().read().ccr2().get() }
    }

    #[inline]
    pub fn tick_hz(&self) -> u32 {
        let psc = unsafe { self.tim.psc().read().psc().get() } as u32 + 1;
        self.pclk() / psc
    }

    // ---- 正交编码 ----

    /// 正交编码模式（4 倍频）：CH1/CH2 接编码器 A/B 相，`CNT` 随方向加减。
    pub fn start_encoder(&mut self) {
        unsafe {
            // ARR 设满量程，避免正常转动时溢出。
            self.tim.arr().write(pac::atim::Arr::new(0xFFFF));
            self.tim.psc().write(pac::atim::Psc::new(0));
            self.tim.cnt().write(pac::atim::Cnt::new(0));
            // 两路输入都映射到各自 TIx，无滤波、无分频、不反相。
            self.tim.ccmr1cap().modify(|r| {
                r.cc1s()
                    .set(1)
                    .ic1psc()
                    .set(0)
                    .ic1f()
                    .set(0)
                    .cc2s()
                    .set(1)
                    .ic2psc()
                    .set(0)
                    .ic2f()
                    .set(0)
            });
            self.tim.ccer().modify(|r| {
                r.cc1e()
                    .set(true)
                    .cc1p()
                    .set(false)
                    .cc2e()
                    .set(true)
                    .cc2p()
                    .set(false)
            });
            // SMS=3：在 TI1/TI2 的上下沿都计数（x4）。
            self.tim.smcr().modify(|r| r.sms().set(3).ts().set(0));
            self.tim.cr1().modify(|r| r.cen().set(true));
        }
    }

    // ---- 外部 ETR 计数 ----

    /// 用 ETR 引脚的有效边沿作为计数时钟（外部时钟模式 1）。
    ///
    /// 官方 `atim_counter_etr` 的做法：`SMS=7` + `TS=ETRF`，再按需设置
    /// `ETR` 极性 / 预分频 / 滤波。
    pub fn start_etr_count(&mut self, polarity: Etp, prescaler: u8, filter: u8) {
        unsafe {
            self.tim.psc().write(pac::atim::Psc::new(0));
            self.tim.arr().write(pac::atim::Arr::new(0xFFFF));
            self.tim.cnt().write(pac::atim::Cnt::new(0));
            self.tim.smcr().modify(|r| {
                r.etp()
                    .set(matches!(polarity, Etp::Falling))
                    .etps()
                    .set(prescaler & 0x3)
                    .etf()
                    .set(filter & 0xF)
                    .ts()
                    .set(7) // ETRF
                    .sms()
                    .set(7) // 外部时钟模式 1
            });
            self.tim.cr1().modify(|r| r.cen().set(true));
        }
    }

    // ---- 中断 ----

    pub fn enable_update_interrupt(&mut self) {
        unsafe { self.tim.ier().modify(|r| r.uie().set(true)) }
    }

    #[inline]
    pub fn update_flag(&self) -> bool {
        unsafe { self.tim.isr().read().uif().get() }
    }

    #[inline]
    pub fn clear_update_flag(&mut self) {
        unsafe { self.tim.icr().write(pac::atim::Icr::new(!1)) }
    }

    pub fn enable_cc_interrupt(&mut self, channel: Channel) {
        unsafe {
            self.tim.ier().modify(|r| match channel {
                Channel::Ch1 => r.cc1ie().set(true),
                Channel::Ch2 => r.cc2ie().set(true),
                Channel::Ch3 => r.cc3ie().set(true),
                Channel::Ch4 => r.cc4ie().set(true),
            });
        }
    }

    pub fn cc_flag(&self, channel: Channel) -> bool {
        let isr = unsafe { self.tim.isr().read() };
        match channel {
            Channel::Ch1 => isr.cc1if().get(),
            Channel::Ch2 => isr.cc2if().get(),
            Channel::Ch3 => isr.cc3if().get(),
            Channel::Ch4 => isr.cc4if().get(),
        }
    }

    pub fn clear_cc_flag(&mut self, channel: Channel) {
        let mask = match channel {
            Channel::Ch1 => !(1 << 1),
            Channel::Ch2 => !(1 << 2),
            Channel::Ch3 => !(1 << 3),
            Channel::Ch4 => !(1 << 4),
        };
        unsafe { self.tim.icr().write(pac::atim::Icr::new(mask)) }
    }
}

const OC_MODE_PWM1: u8 = 6;

/// 把"计数时钟个数"编码成 `BDTR.DTG`（与 STM32/多数 Cortex-M0+ 定时器一致）。
///
/// | DTG[7:5] | 死区 |
/// | --- | --- |
/// | `0xx` | `DTG[7:0] * Tdtg` |
/// | `10x` | `(64 + DTG[5:0]) * 2 * Tdtg` |
/// | `110` | `(32 + DTG[4:0]) * 8 * Tdtg` |
/// | `111` | `(32 + DTG[4:0]) * 16 * Tdtg` |
fn encode_dead_time(ticks: u16) -> u8 {
    let t = ticks.min(1008) as u32;
    if t <= 127 {
        t as u8
    } else if t <= 254 {
        // (64 + x) * 2 = t
        0x80 | ((t / 2 - 64) as u8 & 0x3F)
    } else if t <= 504 {
        // (32 + x) * 8 = t
        0xC0 | ((t / 8 - 32) as u8 & 0x1F)
    } else {
        // (32 + x) * 16 = t
        0xE0 | ((t / 16 - 32) as u8 & 0x1F)
    }
}

fn split_divider(ticks: u32) -> (u16, u16) {
    let ticks = ticks.max(1);
    let psc = ((ticks - 1) / 0x1_0000).min(0xFFFF) as u16;
    let div = psc as u32 + 1;
    let arr = (ticks.div_ceil(div).max(1) - 1).min(0xFFFF) as u16;
    (psc, arr)
}
