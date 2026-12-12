//! 低功耗定时器 LPTIM。
//!
//! - **定时模式**：内部时钟（PCLK / LSE / LSI）经 `PRS` 分频后计数，到 `ARR` 溢出；
//! - **计数模式**：外部 `LPTIM_CH1` 引脚上的脉冲计数（`CKSEL=1`）；
//! - **PWM 输出**：`start_pwm()` 置 CMP/WAVPOL 并从 LPTIMOUT（PA05 AFR2 / PA07 AFR4）输出；
//! - 支持 `ARR` 匹配中断与单次/连续运行。
//!
//! 板上已焊接 32.768 kHz LSE，可作为 LPTIM 时钟源（`ClockSource::Lse`），
//! 对应官方 C 库 `lptim_timer_mode` / `lptim_pwm_LSE`。

use crate::pac::{self, common::RegisterValue};
use crate::rcc::{self, Peripheral};

pub use crate::pac::common::{Modify, Read, Reg, Write};

/// 内部时钟源（`CFGR.ICLKSRC`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockSource {
    Pclk,
    Lse,
    Lsi,
}

/// 计数模式（`CFGR.COUNTMD`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// 定时模式：内部时钟驱动。
    Timer,
    /// 计数模式：CH1 外部脉冲驱动。
    Counter,
}

/// 预分频（`CFGR.PRS`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Prescaler {
    Div1 = 0,
    Div2 = 1,
    Div4 = 2,
    Div8 = 3,
    Div16 = 4,
    Div32 = 5,
    Div64 = 6,
    Div128 = 7,
}

impl Prescaler {
    pub fn divisor(self) -> u32 {
        1 << (self as u32)
    }
}

/// LPTIM 驱动。
pub struct Lptim {
    lptim: pac::Lptim,
}

impl Lptim {
    pub fn new(lptim: pac::Lptim) -> Self {
        rcc::enable(Peripheral::Lptim);
        Self { lptim }
    }

    /// 配置定时模式：`f_out = f_src / (PRS * (ARR+1))`。
    pub fn configure_timer(&mut self, source: ClockSource, prescaler: Prescaler, period: u16) {
        let iclk = match source {
            ClockSource::Pclk => 0u8,
            ClockSource::Lse => 2,
            ClockSource::Lsi => 3,
        };
        unsafe {
            self.lptim.arr().write(pac::lptim::Arr::new(period as u32));
            self.lptim.cfgr().modify(|r| {
                r.prs()
                    .set(prescaler as u8)
                    .iclksrc()
                    .set(iclk)
                    .countmd()
                    .set(false)
                    .cksel()
                    .set(false)
                    .preload()
                    .set(false)
                    .wave()
                    .set(false)
                    .wavpol()
                    .set(false)
            });
            // 清计数器，避免配置前残留值。
            self.lptim.cr().modify(|r| r.srst().set(true));
            self.lptim.cr().modify(|r| r.srst().set(false));
            // ICR 是写 0 清零：写全 0 才清掉所有标志。
            self.lptim.icr().write(pac::lptim::Icr::new(0));
        }
    }

    /// 配置计数模式：`LPTIM_CH1` 的每个有效边沿让 `CNT` 加一。
    pub fn configure_counter(&mut self, period: u16) {
        unsafe {
            self.lptim.arr().write(pac::lptim::Arr::new(period as u32));
            self.lptim.cfgr().modify(|r| {
                r.prs()
                    .set(0)
                    .countmd()
                    .set(true)
                    .cksel()
                    .set(true)
                    .preload()
                    .set(false)
            });
            self.lptim.cr().modify(|r| r.srst().set(true));
            self.lptim.cr().modify(|r| r.srst().set(false));
            // ICR 是写 0 清零：写全 0 才清掉所有标志。
            self.lptim.icr().write(pac::lptim::Icr::new(0));
        }
    }

    /// 启动 LPTIM：`EN=1` 且 `CNTSTART=1`。
    ///
    /// 只置 `EN` 计数器不会走——官方 `LPTIM_OPERATION_REPETITIVE` 就是
    /// `CNTSTART`（bit2）这一位。
    pub fn start(&mut self) {
        unsafe {
            self.lptim
                .cr()
                .modify(|r| r.en().set(true).cntstart().set(true).sngstart().set(false))
        }
    }

    /// 停止 LPTIM。
    pub fn stop(&mut self) {
        unsafe { self.lptim.cr().modify(|r| r.en().set(false)) }
    }

    /// 单次模式（`CR.SNGSTART`）：计数到 ARR 后自动停止。
    pub fn set_one_shot(&mut self, one_shot: bool) {
        unsafe {
            self.lptim
                .cr()
                .modify(|r| r.sngstart().set(one_shot).cntstart().set(!one_shot))
        }
    }

    /// 启动 PWM 输出（对应 C 库 `LPTIM_PWMStart(Period, Pulse, Polarity)`）。
    ///
    /// - `arr`：周期值（写入 ARR）；`cmp`：比较值（写入 CMP）。
    /// - `positive`：true=正极性（`WAVPOL=0`），false=反极性（`WAVPOL=1`）。
    /// - 输出引脚由 GPIO 复用决定：PA05(AFR2) 或 PA07(AFR4) 为 LPTIMOUT。
    /// - C 库的 `LPTIM_PWMStart` 保持 `WAVE=0`、`EN=1`、`CNTSTART=1`（连续模式），
    ///   本方法一致；调用前需先用 `configure_timer()` 选好时钟源/分频。
    pub fn start_pwm(&mut self, arr: u16, cmp: u16, positive: bool) {
        unsafe {
            self.lptim.arr().write(pac::lptim::Arr::new(arr as u32));
            self.lptim.cmp().write(pac::lptim::Cmp::new(cmp as u32));
            self.lptim
                .cfgr()
                .modify(|r| r.wave().set(false).wavpol().set(!positive));
            self.lptim
                .cr()
                .modify(|r| r.en().set(true).cntstart().set(true).sngstart().set(false));
        }
    }

    #[inline]
    pub fn counter(&self) -> u16 {
        unsafe { self.lptim.cnt().read().cnt().get() }
    }

    pub fn set_period(&mut self, period: u16) {
        unsafe { self.lptim.arr().write(pac::lptim::Arr::new(period as u32)) }
    }

    /// 实际溢出频率（定时模式）。
    pub fn output_hz(&self, source_hz: u32, prescaler: Prescaler) -> u32 {
        let period = unsafe { self.lptim.arr().read().arr().get() } as u32 + 1;
        source_hz / (prescaler.divisor() * period)
    }

    // ---- 中断 ----

    pub fn enable_arr_interrupt(&mut self) {
        unsafe { self.lptim.ier().modify(|r| r.arrm().set(true)) }
    }

    #[inline]
    pub fn arr_flag(&self) -> bool {
        unsafe { self.lptim.isr().read().arrm().get() }
    }

    /// 清除所有中断标志（ICR 写 0 清零）。
    pub fn clear_flags(&mut self) {
        unsafe { self.lptim.icr().write(pac::lptim::Icr::new(0)) }
    }

    /// 清除 ARR 匹配标志（只清 bit1）。
    #[inline]
    pub fn clear_arr_flag(&mut self) {
        unsafe { self.lptim.icr().write(pac::lptim::Icr::new(!(1 << 1))) }
    }
}
