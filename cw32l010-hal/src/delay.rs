//! 基于 Cortex-M SysTick 的阻塞延时（实现 `embedded-hal::delay::DelayNs`）。
//!
//! SysTick 时钟源为 HCLK（不是 HCLK/8），计数宽度为 24 位，
//! 因此长延时会自动拆成多段，每段最多 `0xFF_FFFF` 个时钟周期。

use crate::rcc::Clocks;
use cortex_m::peripheral::{syst::SystClkSource, SYST};

pub struct Delay {
    syst: SYST,
    hclk: u32,
}

impl Delay {
    /// 接管 SysTick；会开启计数器并一直运行。
    pub fn new(mut syst: SYST, clocks: &Clocks) -> Self {
        let hclk = clocks.hclk().raw().max(1);
        syst.set_clock_source(SystClkSource::Core);
        syst.set_reload(0x00FF_FFFF);
        syst.clear_current();
        syst.enable_counter();
        Self { syst, hclk }
    }

    /// 释放 SysTick 句柄。
    pub fn free(self) -> SYST {
        self.syst
    }

    fn delay_ticks(&mut self, mut ticks: u32) {
        // SysTick 的周期是 LOAD+1：LOAD=N 时计数 N..0 共 N+1 个时钟。
        // 所以延时 N 个周期要写 LOAD=N-1，否则每次都多延 1 个周期。
        const MAX: u32 = 0x00FF_FFFF;
        while ticks > 0 {
            let chunk = core::cmp::min(ticks, MAX);
            self.syst.set_reload(chunk - 1);
            self.syst.clear_current();
            // 先读一次 CSR 清掉可能残留的 COUNTFLAG，否则第一次循环会立刻返回。
            let _ = self.syst.has_wrapped();
            while !self.syst.has_wrapped() {
                core::hint::spin_loop();
            }
            ticks -= chunk;
        }
    }

    /// 按 HCLK 周期数延时（最长约 `u32::MAX` 个周期）。
    pub fn delay_cycles(&mut self, cycles: u32) {
        self.delay_ticks(cycles);
    }

    #[inline]
    fn ticks_from_us(&self, us: u32) -> u32 {
        ((self.hclk as u64 * us as u64 + 500_000) / 1_000_000).min(u32::MAX as u64) as u32
    }

    #[inline]
    fn ticks_from_ns(&self, ns: u32) -> u32 {
        ((self.hclk as u64 * ns as u64 + 500_000_000) / 1_000_000_000).min(u32::MAX as u64) as u32
    }
}

impl embedded_hal::delay::DelayNs for Delay {
    fn delay_ns(&mut self, ns: u32) {
        self.delay_ticks(self.ticks_from_ns(ns).max(1));
    }

    fn delay_us(&mut self, us: u32) {
        self.delay_ticks(self.ticks_from_us(us));
    }

    fn delay_ms(&mut self, ms: u32) {
        // 避免 u32 溢出：按毫秒逐段延时。
        for _ in 0..ms {
            self.delay_ticks(self.hclk / 1_000);
        }
    }
}
