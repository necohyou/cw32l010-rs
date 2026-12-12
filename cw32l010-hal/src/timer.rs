//! 基础定时器 BTIM1 / BTIM2 / BTIM3。
//!
//! 计数时钟为 PCLK，实际分频 = `PSC + 1`，溢出周期 `(PSC+1)*(ARR+1)/PCLK`。
//! 三个定时器共用 `APBEN2.BTIM123` 一个时钟使能位。

use core::marker::PhantomData;

use crate::pac::{self, common::RegisterValue};
use crate::rcc::{self, Clocks, Peripheral};
use crate::time::Hertz;

pub use crate::pac::common::{Modify, Read, Reg, Write};

pub struct Btim1;
pub struct Btim2;
pub struct Btim3;

pub trait Instance {
    const PERIPH: Peripheral;
    /// 该实例对应的 PAC 句柄，用于校验传入的句柄没有张冠李戴。
    fn regs() -> pac::Btim;
}
impl Instance for Btim1 {
    const PERIPH: Peripheral = Peripheral::Btim123;
    fn regs() -> pac::Btim {
        pac::BTIM1
    }
}
impl Instance for Btim2 {
    const PERIPH: Peripheral = Peripheral::Btim123;
    fn regs() -> pac::Btim {
        pac::BTIM2
    }
}
impl Instance for Btim3 {
    const PERIPH: Peripheral = Peripheral::Btim123;
    fn regs() -> pac::Btim {
        pac::BTIM3
    }
}

/// 定时器驱动，也可作为不占用 SysTick 的阻塞延时源。
pub struct Timer<T> {
    tim: pac::Btim,
    pclk: u32,
    _tim: PhantomData<T>,
}

impl<T: Instance> Timer<T> {
    pub fn new(tim: pac::Btim, clocks: &Clocks) -> Self {
        debug_assert_eq!(
            tim.cr1().ptr() as usize,
            T::regs().cr1().ptr() as usize,
            "Timer instance type does not match the passed BTIM peripheral"
        );
        rcc::enable(T::PERIPH);
        let mut this = Self {
            tim,
            pclk: clocks.pclk().raw().max(1),
            _tim: PhantomData,
        };
        this.stop();
        this
    }

    /// 设置溢出频率。
    ///
    /// 总分频 = `(PSC+1)*(ARR+1)`，所以低频也能用（自动选 PSC），
    /// 不会像只写 ARR 那样在低于 PCLK/65536 时被截断。
    pub fn start(&mut self, freq: Hertz) {
        let ticks = (self.pclk / freq.raw().max(1)).max(1);
        let (psc, arr) = split_divider(ticks);
        // 重新配置前先停表，避免 PSC/ARR 在计数中途被改写。
        self.stop();
        unsafe {
            self.tim.psc().write(pac::btim::Psc::new(psc as u32));
            self.tim.arr().write(pac::btim::Arr::new(arr as u32));
            // 计数器必须从 0 开始；否则重复启动时 CNT 的残留值会让第一个周期变短。
            self.tim.cnt().write(pac::btim::Cnt::new(0));
            self.tim.icr().write(pac::btim::Icr::new(0));
            self.tim
                .cr1()
                .modify(|r| r.oneshot().set(false).en().set(true));
        }
    }

    /// 单次定时（单位 PCLK 周期），完成后自动停止。
    pub fn start_one_shot(&mut self, cycles: u32) {
        let (psc, arr) = split_divider(cycles.max(1));
        self.stop();
        unsafe {
            self.tim.psc().write(pac::btim::Psc::new(psc as u32));
            self.tim.arr().write(pac::btim::Arr::new(arr as u32));
            self.tim.cnt().write(pac::btim::Cnt::new(0));
            self.tim.icr().write(pac::btim::Icr::new(0));
            self.tim
                .cr1()
                .modify(|r| r.oneshot().set(true).en().set(true));
        }
    }

    pub fn stop(&mut self) {
        unsafe {
            self.tim.cr1().modify(|r| r.en().set(false));
        }
    }

    /// 外部计数模式（官方 `BaseTimer_ETR` 示例的对应实现）。
    ///
    /// 手册 11.3.2.2：`SMCR.SMS=3` 时由所选触发信号 TRGI 的有效边沿提供
    /// 计数时钟——即 ETR 引脚每来一个有效边沿，CNT +1。
    /// 触发源固定为 `BTIMx_ETR` 引脚（`TRGISRC=15`），调用前需要把对应引脚
    /// 切成 `into_alternate::<4>()`（BTIM1_ETR = PA03 或 PB04）。
    ///
    /// `negative=true` 表示下降沿有效（`TRGIPOL=1`）。
    pub fn start_etr_count(&mut self, negative: bool) {
        self.stop();
        unsafe {
            self.tim.psc().write(pac::btim::Psc::new(0));
            self.tim.arr().write(pac::btim::Arr::new(0xFFFF));
            self.tim.cnt().write(pac::btim::Cnt::new(0));
            self.tim.egr().write(pac::btim::Egr::new(1)); // UG：强制装载 PSC/ARR
            self.tim.icr().write(pac::btim::Icr::new(0));
            // SMS=3 外部计数模式；TRGISRC=15（BTIMx_ETR）；TRGIPOL=负极性。
            self.tim
                .smcr()
                .modify(|r| r.sms().set(3).trgisrc().set(15).trgipol().set(negative));
            self.tim.cr1().modify(|r| r.en().set(true));
        }
    }

    /// 退出外部触发计数模式（清 SMCR）。
    pub fn stop_trigger(&mut self) {
        self.stop();
        unsafe {
            self.tim.smcr().write(pac::btim::Smcr::new(0));
        }
    }

    #[inline]
    pub fn update_flag(&self) -> bool {
        unsafe { self.tim.isr().read().uif().get() }
    }

    /// 清除更新标志。ICR 写 0 清除，写 1 保持；只清 UIF，不影响 TIF。
    #[inline]
    pub fn clear_update_flag(&mut self) {
        unsafe { self.tim.icr().write(pac::btim::Icr::new(!1)) };
    }

    /// 阻塞等待一次溢出。
    pub fn wait(&mut self) {
        while !self.update_flag() {}
        self.clear_update_flag();
    }

    /// 设置重载值（`ARR`）。
    #[inline]
    pub fn set_reload(&mut self, arr: u16) {
        unsafe { self.tim.arr().write(pac::btim::Arr::new(arr as u32)) }
    }

    /// 设置预分频（计数时钟 = PCLK/(psc+1)）。
    #[inline]
    pub fn set_prescaler(&mut self, psc: u16) {
        unsafe { self.tim.psc().write(pac::btim::Psc::new(psc as u32)) }
    }

    /// 计数器清零。
    #[inline]
    pub fn reset_counter(&mut self) {
        unsafe { self.tim.cnt().write(pac::btim::Cnt::new(0)) }
    }

    /// 当前计数值。
    #[inline]
    pub fn counter(&self) -> u16 {
        unsafe { self.tim.cnt().read().cnt().get() }
    }

    pub fn release(self) -> pac::Btim {
        self.tim
    }

    /// 使能更新中断（需要 PAC 的 `rt` 特性、实现 `BTIM1/2/3` 中断处理函数，
    /// 并在 NVIC 里 `unmask` 对应中断）。
    pub fn enable_update_interrupt(&mut self) {
        unsafe {
            self.tim.ier().modify(|r| r.uie().set(true));
        }
    }

    pub fn disable_update_interrupt(&mut self) {
        unsafe {
            self.tim.ier().modify(|r| r.uie().set(false));
        }
    }
}

impl<T: Instance> embedded_hal::delay::DelayNs for Timer<T> {
    fn delay_ns(&mut self, ns: u32) {
        let cycles = ((self.pclk as u64 * ns as u64 + 500_000_000) / 1_000_000_000)
            .min(u32::MAX as u64) as u32;
        self.delay_cycles(cycles.max(1));
    }

    fn delay_us(&mut self, us: u32) {
        let cycles =
            ((self.pclk as u64 * us as u64 + 500_000) / 1_000_000).min(u32::MAX as u64) as u32;
        self.delay_cycles(cycles.max(1));
    }

    fn delay_ms(&mut self, ms: u32) {
        for _ in 0..ms {
            self.delay_cycles((self.pclk / 1_000).max(1));
        }
    }
}

impl<T: Instance> Timer<T> {
    fn delay_cycles(&mut self, cycles: u32) {
        // (PSC+1)*(ARR+1) 最大 2^32，正好覆盖 u32 的全部范围，不需要再分段。
        self.start_one_shot(cycles.max(1));
        self.wait();
        self.stop();
    }
}

/// 把总周期数拆成 16 位的 PSC/ARR：`(PSC+1)*(ARR+1) >= ticks`。
fn split_divider(ticks: u32) -> (u16, u16) {
    let ticks = ticks.max(1);
    let psc = ((ticks - 1) / 0x1_0000).min(0xFFFF) as u16;
    let div = psc as u32 + 1;
    let arr = (ticks.div_ceil(div).max(1) - 1).min(0xFFFF) as u16;
    (psc, arr)
}
