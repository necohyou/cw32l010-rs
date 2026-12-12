//! 通用定时器 GTIM1。
//!
//! 计数时钟 = PCLK / (PSC+1)，溢出周期 `(PSC+1)*(ARR+1)/PCLK`。
//! 支持：
//! - 基础定时（`start_frequency` / `start_one_shot`）与计数读取；
//! - PWM 输出（CH1..CH4，边沿对齐、向上计数、PWM 模式 1）；
//! - PWM 输入（CH1，同一路 TI1 的上升/下降沿分别捕获到 CCR1/CCR2）。
//!
//! 引脚复用由调用方通过 `into_alternate_push_pull::<AF>()` 完成，例如
//! GTIM1_CH1 = PA06、GTIM1_CH3 = PB04。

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

/// GTIM1 驱动。
pub struct Gtim {
    tim: pac::Gtim,
    pclk: u32,
}

impl Gtim {
    pub fn new(tim: pac::Gtim, clocks: &Clocks) -> Self {
        rcc::enable(Peripheral::Gtim1);
        Self {
            tim,
            pclk: clocks.pclk().raw().max(1),
        }
    }

    /// 释放底层句柄。
    pub fn free(self) -> pac::Gtim {
        self.tim
    }

    // ---- 基础定时 ----

    /// 设置计数方向（只在定时器停止时生效）。
    pub fn set_direction(&mut self, dir: Direction) {
        unsafe {
            self.tim
                .cr1()
                .modify(|r| r.dir().set(matches!(dir, Direction::Down)));
        }
    }

    /// 按频率启动连续计数：`PSC/ARR` 自动计算，溢出频率即为 `freq`。
    pub fn start_frequency(&mut self, freq: Hertz) {
        let ticks = (self.pclk / freq.raw().max(1)).max(1);
        let (psc, arr) = split_divider(ticks);
        self.configure(psc, arr, false);
        unsafe {
            self.tim.cr1().modify(|r| r.cen().set(true));
        }
    }

    /// 单次计数：计满 `cycles` 个 PCLK 后停止（`OPM`）。
    pub fn start_one_shot(&mut self, cycles: u32) {
        let (psc, arr) = split_divider(cycles.max(1));
        self.configure(psc, arr, true);
        unsafe {
            self.tim.cr1().modify(|r| r.cen().set(true));
        }
    }

    fn configure(&mut self, psc: u16, arr: u16, one_pulse: bool) {
        unsafe {
            self.tim.psc().write(pac::gtim::Psc::new(psc as u32));
            self.tim.arr().write(pac::gtim::Arr::new(arr as u32));
            self.tim.cnt().write(pac::gtim::Cnt::new(0));
            self.tim.icr().write(pac::gtim::Icr::new(0));
            // ARR 预装载关闭：改 ARR 立即生效，避免第一次周期不对。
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
            // UG：把 PSC/ARR 立即装进影子寄存器，计数器从 0 开始。
            self.tim.egr().write(pac::gtim::Egr::new(1));
            self.tim.icr().write(pac::gtim::Icr::new(0));
        }
    }

    /// 启动/停止计数（不影响已配置的 PWM/捕获）。
    pub fn start(&mut self) {
        unsafe { self.tim.cr1().modify(|r| r.cen().set(true)) }
    }

    pub fn stop(&mut self) {
        unsafe { self.tim.cr1().modify(|r| r.cen().set(false)) }
    }

    /// 配置主模式 TRGO 输出源（`CR2.MMS`）。
    ///
    /// - `0` = 禁止
    /// - `1` = 使能计数器
    /// - `2` = 更新事件（常用于触发 ADC）
    /// - `3` = CC1 比较匹配
    pub fn set_master_trgo(&mut self, mode: u8) {
        unsafe {
            self.tim.cr2().modify(|r| r.mms().set(mode & 7));
        }
    }

    /// 当前计数值。
    #[inline]
    pub fn counter(&self) -> u16 {
        unsafe { self.tim.cnt().read().cnt().get() }
    }

    /// 把计数器清零。
    pub fn reset_counter(&mut self) {
        unsafe { self.tim.cnt().write(pac::gtim::Cnt::new(0)) }
    }

    pub fn set_reload(&mut self, arr: u16) {
        unsafe { self.tim.arr().write(pac::gtim::Arr::new(arr as u32)) }
    }

    // ---- PWM 输出 ----

    /// 在指定通道输出 PWM（模式 1：CNT < CCR 时输出有效电平），占空比 `permille/1000`。
    ///
    /// 频率过低/过高时 `PSC/ARR` 会自动裁到 16 位范围内，实际频率可用
    /// [`Self::pwm_frequency`] 反算。
    pub fn start_pwm(&mut self, channel: Channel, freq: Hertz, permille: u16) {
        let ticks = (self.pclk / freq.raw().max(1)).max(2);
        let (psc, arr) = split_divider(ticks);
        let period = arr as u32 + 1;
        let compare = (period * permille.min(1000) as u32 / 1000).min(period) as u16;

        unsafe {
            self.tim.psc().write(pac::gtim::Psc::new(psc as u32));
            self.tim.arr().write(pac::gtim::Arr::new(arr as u32));
            self.tim.cnt().write(pac::gtim::Cnt::new(0));
        }
        self.set_compare(channel, compare);
        self.config_output(channel);
        unsafe {
            self.tim.egr().write(pac::gtim::Egr::new(1));
            self.tim.cr1().modify(|r| {
                r.arpe()
                    .set(true)
                    .opm()
                    .set(false)
                    .dir()
                    .set(false)
                    .cen()
                    .set(true)
            });
        }
    }

    /// 运行中修改占空比（`permille/1000`）。
    pub fn set_duty(&mut self, channel: Channel, permille: u16) {
        let arr = unsafe { self.tim.arr().read().arr().get() } as u32;
        let period = arr + 1;
        let compare = (period * permille.min(1000) as u32 / 1000).min(period) as u16;
        self.set_compare(channel, compare);
    }

    /// 写比较值（原始计数值）。
    pub fn set_compare(&mut self, channel: Channel, value: u16) {
        unsafe {
            match channel {
                Channel::Ch1 => self.tim.ccr1().write(pac::gtim::Ccr1::new(value as u32)),
                Channel::Ch2 => self.tim.ccr2().write(pac::gtim::Ccr2::new(value as u32)),
                Channel::Ch3 => self.tim.ccr3().write(pac::gtim::Ccr3::new(value as u32)),
                Channel::Ch4 => self.tim.ccr4().write(pac::gtim::Ccr4::new(value as u32)),
            }
        }
    }

    /// 实际 PWM 频率（按当前 PSC/ARR 反算）。
    pub fn pwm_frequency(&self) -> u32 {
        let psc = unsafe { self.tim.psc().read().psc().get() } as u32 + 1;
        let arr = unsafe { self.tim.arr().read().arr().get() } as u32 + 1;
        self.pclk / (psc * arr)
    }

    fn config_output(&mut self, channel: Channel) {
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
                Channel::Ch1 => r.cc1e().set(true).cc1p().set(false),
                Channel::Ch2 => r.cc2e().set(true).cc2p().set(false),
                Channel::Ch3 => r.cc3e().set(true).cc3p().set(false),
                Channel::Ch4 => r.cc4e().set(true).cc4p().set(false),
            });
        }
    }

    /// 关闭某通道输出。
    pub fn disable_output(&mut self, channel: Channel) {
        unsafe {
            self.tim.ccer().modify(|r| match channel {
                Channel::Ch1 => r.cc1e().set(false),
                Channel::Ch2 => r.cc2e().set(false),
                Channel::Ch3 => r.cc3e().set(false),
                Channel::Ch4 => r.cc4e().set(false),
            });
        }
    }

    // ---- PWM 输入（只有 CH1/CH2 能共用 TI1）----

    /// 把 CH1 配成 PWM 输入：TI1 的上升沿捕获到 CCR1（周期），
    /// 下降沿捕获到 CCR2（高电平宽度）。从机模式为复位模式。
    ///
    /// 定时器时钟保持 PCLK（PSC=0、ARR=0xFFFF），所以
    /// `period_us = CCR1 / PCLK * 1e6`。
    pub fn pwm_input(&mut self) {
        unsafe {
            self.tim.psc().write(pac::gtim::Psc::new(0));
            self.tim.arr().write(pac::gtim::Arr::new(0xFFFF));
            self.tim.cnt().write(pac::gtim::Cnt::new(0));
            self.tim.icr().write(pac::gtim::Icr::new(0));

            // IC1 映射 TI1、上升沿；IC2 映射 TI1、下降沿；无滤波、不分频。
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
            // TS=TI1FP1，SMS=复位模式。
            self.tim.smcr().modify(|r| r.ts().set(5).sms().set(4));
            self.tim.cr1().modify(|r| r.cen().set(true));
        }
    }

    /// PWM 输入的周期计数值（CCR1）。
    #[inline]
    pub fn captured_period(&self) -> u16 {
        unsafe { self.tim.ccr1().read().ccr1().get() }
    }

    /// PWM 输入的高电平计数值（CCR2）。
    #[inline]
    pub fn captured_width(&self) -> u16 {
        unsafe { self.tim.ccr2().read().ccr2().get() }
    }

    /// 定时器时钟频率（PSC 之后的计数频率）。
    #[inline]
    pub fn tick_hz(&self) -> u32 {
        let psc = unsafe { self.tim.psc().read().psc().get() } as u32 + 1;
        self.pclk / psc
    }

    // ---- 中断 ----

    /// 使能更新（溢出）中断。
    pub fn enable_update_interrupt(&mut self) {
        unsafe { self.tim.ier().modify(|r| r.uie().set(true)) }
    }

    pub fn disable_update_interrupt(&mut self) {
        unsafe { self.tim.ier().modify(|r| r.uie().set(false)) }
    }

    /// 更新标志是否置位。
    #[inline]
    pub fn update_flag(&self) -> bool {
        unsafe { self.tim.isr().read().uif().get() }
    }

    /// 清除更新标志（本芯片 ICR 写 0 清除）。
    #[inline]
    pub fn clear_update_flag(&mut self) {
        unsafe { self.tim.icr().write(pac::gtim::Icr::new(!1)) }
    }

    /// 使能某通道的捕获/比较中断。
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

    /// 某通道的捕获/比较标志。
    pub fn cc_flag(&self, channel: Channel) -> bool {
        let isr = unsafe { self.tim.isr().read() };
        match channel {
            Channel::Ch1 => isr.cc1if().get(),
            Channel::Ch2 => isr.cc2if().get(),
            Channel::Ch3 => isr.cc3if().get(),
            Channel::Ch4 => isr.cc4if().get(),
        }
    }

    /// 清除某通道的捕获/比较标志。
    pub fn clear_cc_flag(&mut self, channel: Channel) {
        let mask = match channel {
            Channel::Ch1 => !(1 << 1),
            Channel::Ch2 => !(1 << 2),
            Channel::Ch3 => !(1 << 3),
            Channel::Ch4 => !(1 << 4),
        };
        unsafe { self.tim.icr().write(pac::gtim::Icr::new(mask)) }
    }
}

/// PWM 模式 1：向上计数时 `CNT < CCR` 输出有效电平。
const OC_MODE_PWM1: u8 = 6;

/// 把总计数拆成 16 位 `PSC/ARR`。
fn split_divider(ticks: u32) -> (u16, u16) {
    let ticks = ticks.max(1);
    let psc = ((ticks - 1) / 0x1_0000).min(0xFFFF) as u16;
    let div = psc as u32 + 1;
    let arr = (ticks.div_ceil(div).max(1) - 1).min(0xFFFF) as u16;
    (psc, arr)
}
