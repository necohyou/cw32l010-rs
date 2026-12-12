//! ADC：12 位 SAR，单次转换一个通道。
//!
//! - 参考电压就是 VDD（0..VDD）。
//! - `SQRCFR` 每 4 位填一个通道：0..13 = ADC_IN0..13，14 = 内部温度传感器，15 = 1.2V BGR。
//! - `ADCCLK = PCLK / 2^CLK`；转换时间 = 采样周期 + 15 个 ADCCLK。
//! - `RESULT0..7` 低 12 位有效。
//! - 通道 14/15 需要额外打开 TSEN/BGREN 并等待约 30 µs 稳定。

use crate::gpio::{Analog, Pin, PA, PB};
use crate::pac::{self, common::RegisterValue};
use crate::rcc::{self, Clocks, Peripheral};

pub use crate::pac::common::{Modify, Read, Write};

/// ADC 时钟分频。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ClockDivider {
    Div1 = 0,
    Div2 = 1,
    Div4 = 2,
    Div8 = 3,
}

/// 采样时间编码（单位 ADCCLK）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SampleTime {
    Cycles6 = 0,
    Cycles8 = 1,
    Cycles10 = 2,
    Cycles12 = 3,
    Cycles16 = 4,
    Cycles20 = 5,
    Cycles24 = 6,
    Cycles28 = 7,
    Cycles34 = 8,
    Cycles40 = 9,
    Cycles48 = 10,
    Cycles58 = 11,
    Cycles74 = 12,
    Cycles96 = 13,
    Cycles160 = 14,
    Cycles390 = 15,
}

/// ADC 配置。
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub clock_divider: ClockDivider,
    pub sample_time: SampleTime,
    /// 等待转换完成的循环上限。
    pub timeout: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            clock_divider: ClockDivider::Div8,
            sample_time: SampleTime::Cycles390,
            timeout: 100_000,
        }
    }
}

/// ADC 驱动。
pub struct Adc {
    adc: pac::Adc,
    config: Config,
    hclk: u32,
}

impl Adc {
    pub fn new(adc: pac::Adc, config: Config, clocks: &Clocks) -> Self {
        rcc::enable(Peripheral::Adc);
        // ADCCLK 上限 24 MHz（手册 1M SPS @ 24MHz）。
        debug_assert!(
            (clocks.pclk().raw() >> (config.clock_divider as u32)) <= 24_000_000,
            "ADC clock exceeds 24 MHz, increase ClockDivider"
        );
        unsafe {
            adc.cr().init(|r| {
                r.clk()
                    .set(config.clock_divider as u8)
                    .cont()
                    .set(false)
                    .ens()
                    .set(0) // 每次转换序列只做 SQRCH0 一个通道
                    .bgren()
                    .set(true)
                    .en()
                    .set(true)
            });
        }
        // BGR 稳定时间约 30 µs。
        let this = Self {
            adc,
            config,
            hclk: clocks.hclk().raw().max(1),
        };
        this.busy_wait_us(40);
        this
    }

    /// 使能外部触发源（`TRIGGER` 寄存器对应位）。
    ///
    /// 可用源见 `TriggerSource`；转换由对应外设事件（如 GTIM1 TRGO）启动，
    /// 软件不需要再写 `SOC`。
    pub fn enable_trigger(&mut self, src: TriggerSource) {
        unsafe {
            let cur = self.adc.trigger().read().get_raw();
            self.adc
                .trigger()
                .write(pac::adc::Trigger::new(cur | src.bit()));
        }
    }

    /// 禁止外部触发源。
    pub fn disable_trigger(&mut self, src: TriggerSource) {
        unsafe {
            let cur = self.adc.trigger().read().get_raw();
            self.adc
                .trigger()
                .write(pac::adc::Trigger::new(cur & !src.bit()));
        }
    }

    /// 配置模拟看门狗（`AWDTR`/`AWDCR`）。
    ///
    /// `vth`/`vtl` 是 12 位阈值；`channel` 是被监控的输入通道号（0..=15）。
    /// `AWDCR` 是**位掩码**（bit N = 监控通道 N），与 C 库 `ADC_WATCHDOG_INx` 一致。
    /// 超上限/低于下限分别置 `AWDH`/`AWDL` 标志。
    pub fn configure_watchdog(&mut self, channel: u8, vth: u16, vtl: u16) {
        unsafe {
            self.adc
                .awdtr()
                .write(pac::adc::Awdtr::new(((vth as u32) << 16) | vtl as u32));
            self.adc
                .awdcr()
                .write(pac::adc::Awdcr::new(1 << (channel & 0x1F)));
        }
    }

    /// 禁止模拟看门狗。
    pub fn disable_watchdog(&mut self) {
        unsafe { self.adc.awdcr().write(pac::adc::Awdcr::new(0)) };
    }

    /// 清除 ADC 全部中断标志（ICR 写 0 清除）。
    pub fn clear_flags(&mut self) {
        unsafe { self.adc.icr().write(pac::adc::Icr::new(0)) };
    }

    /// 读取并清除看门狗超上限标志（`ISR.AWDH`）。
    pub fn take_awdh(&mut self) -> bool {
        unsafe {
            let f = self.adc.isr().read().awdh().get();
            if f {
                self.adc.icr().write(pac::adc::Icr::new(!(1 << 3)));
            }
            f
        }
    }

    /// 读取并清除看门狗超下限标志（`ISR.AWDL`）。
    pub fn take_awdl(&mut self) -> bool {
        unsafe {
            let f = self.adc.isr().read().awdl().get();
            if f {
                self.adc.icr().write(pac::adc::Icr::new(!(1 << 2)));
            }
            f
        }
    }

    /// 等待 EOC 并读取序列结果 0（外部触发模式用）。
    pub fn read_triggered(&mut self, timeout_us: u32) -> Result<u16, Error> {
        let cycles = (self.hclk as u64 * timeout_us as u64 / 1_000_000).max(1);
        for _ in 0..cycles {
            if unsafe { self.adc.isr().read().eoc().get() } {
                let v = unsafe { self.adc.result0().read().result().get() };
                self.clear_flags();
                return Ok(v);
            }
            core::hint::spin_loop();
        }
        Err(Error::Timeout)
    }

    pub fn release(self) -> pac::Adc {
        self.adc
    }

    #[inline]
    fn busy_wait_us(&self, us: u32) {
        let cycles = (self.hclk as u64 * us as u64 / 1_000_000).min(u32::MAX as u64) as u32;
        cortex_m::asm::delay(cycles.max(1));
    }

    /// 读取一个通道（0..=15），返回 12 位右对齐结果。
    pub fn read_channel(&mut self, channel: u8) -> Result<u16, Error> {
        debug_assert!(channel <= 15, "ADC channel must be 0..=15");
        if channel == 14 {
            // 内部温度传感器需要打开 TSEN 并等待约 30 µs 稳定。
            unsafe { self.adc.cr().modify(|r| r.tsen().set(true)) };
            self.busy_wait_us(40);
        }
        let ch = (channel & 0x0F) as u32;
        let sample = self.config.sample_time as u32;
        unsafe {
            self.adc.sqrcfr().write(pac::adc::Sqrcfr::new(ch));
            self.adc.sample().write(pac::adc::Sample::new(sample));
            self.adc.icr().write(pac::adc::Icr::new(0));
            self.adc.start().write(pac::adc::Start::new(1));
        }
        for _ in 0..self.config.timeout {
            if unsafe { self.adc.isr().read().eoc().get() } {
                let value = unsafe { self.adc.result0().read().result().get() };
                unsafe {
                    // ICR 写 0 清除；只清 EOC|EOS，保留 AWD 标志。
                    self.adc.icr().write(pac::adc::Icr::new(!0b11));
                    self.adc.start().write(pac::adc::Start::new(0));
                }
                return Ok(value & 0x0FFF);
            }
            core::hint::spin_loop();
        }
        unsafe { self.adc.start().write(pac::adc::Start::new(0)) };
        Err(Error::Timeout)
    }

    /// 序列转换模式（官方 `adc_sqr` 示例的对应实现）：
    /// 一次启动按顺序转换 1..=8 个通道，结果依次放在 `RESULT0..n-1`。
    ///
    /// `channels` 里 0..=13 是外部引脚，14 = 温度传感器（自动开 TSEN），
    /// 15 = 内部 BGR。返回有效转换个数个结果。
    pub fn read_sequence(&mut self, channels: &[u8], out: &mut [u16]) -> Result<(), Error> {
        let n = core::cmp::min(channels.len(), out.len()).min(8);
        if n == 0 {
            return Ok(());
        }
        let mut sq = 0u32;
        for (i, &ch) in channels.iter().take(n).enumerate() {
            debug_assert!(ch <= 15, "ADC channel must be 0..=15");
            if ch == 14 {
                unsafe { self.adc.cr().modify(|r| r.tsen().set(true)) };
                self.busy_wait_us(40);
            }
            sq |= ((ch & 0x0F) as u32) << (i * 4);
        }
        let sample = self.config.sample_time as u32;
        unsafe {
            // ENS = n-1：序列做 n 个转换。
            self.adc.cr().modify(|r| r.ens().set((n - 1) as u8));
            self.adc.sqrcfr().write(pac::adc::Sqrcfr::new(sq));
            self.adc.sample().write(pac::adc::Sample::new(sample));
            self.adc.icr().write(pac::adc::Icr::new(0));
            self.adc.start().write(pac::adc::Start::new(1));
        }
        let mut ok = false;
        for _ in 0..self.config.timeout * n as u32 {
            if unsafe { self.adc.isr().read().eos().get() } {
                ok = true;
                break;
            }
            core::hint::spin_loop();
        }
        let results = [
            unsafe { self.adc.result0().read().result().get() },
            unsafe { self.adc.result1().read().result().get() },
            unsafe { self.adc.result2().read().result().get() },
            unsafe { self.adc.result3().read().result().get() },
            unsafe { self.adc.result4().read().result().get() },
            unsafe { self.adc.result5().read().result().get() },
            unsafe { self.adc.result6().read().result().get() },
            unsafe { self.adc.result7().read().result().get() },
        ];
        unsafe {
            self.adc.icr().write(pac::adc::Icr::new(!0b11));
            self.adc.start().write(pac::adc::Start::new(0));
            // 恢复单通道模式。
            self.adc.cr().modify(|r| r.ens().set(0));
        }
        if !ok {
            return Err(Error::Timeout);
        }
        for i in 0..n {
            out[i] = results[i] & 0x0FFF;
        }
        Ok(())
    }

    /// 读取某个已切成模拟模式的 GPIO 引脚。
    pub fn read<PIN: AdcPin>(&mut self, _pin: &PIN) -> Result<u16, Error> {
        self.read_channel(PIN::CHANNEL)
    }

    /// 读取内部温度传感器（通道 14，内部会自动打开 TSEN）。
    pub fn read_temperature_sensor(&mut self) -> Result<u16, Error> {
        self.read_channel(14)
    }

    /// 读取内部 1.2V BGR（通道 15），可用于反推 VDD：`VDD = 1.2 * 4095 / result`。
    pub fn read_vref(&mut self) -> Result<u16, Error> {
        self.read_channel(15)
    }

    /// 用 BGR 标称值反推 VDD（单位 mV）。
    pub fn vdd_mv(&mut self) -> Result<u32, Error> {
        let code = self.read_vref()? as u32;
        if code == 0 {
            return Err(Error::Timeout);
        }
        Ok(1200 * 4095 / code)
    }
}

/// ADC 错误。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Timeout,
}

/// ADC 外部触发源（`TRIGGER` 寄存器位）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerSource {
    AtimTrgo,
    AtimTrgo2,
    AtimCc1,
    Gtim1Trgo,
    Gtim1Cc1,
    Btim1Trgo,
    Spi1,
    Uart1,
}

impl TriggerSource {
    #[inline]
    fn bit(self) -> u32 {
        match self {
            TriggerSource::AtimTrgo => 1 << 0,
            TriggerSource::AtimTrgo2 => 1 << 1,
            TriggerSource::AtimCc1 => 1 << 2,
            TriggerSource::Gtim1Trgo => 1 << 8,
            TriggerSource::Gtim1Cc1 => 1 << 9,
            TriggerSource::Btim1Trgo => 1 << 13,
            TriggerSource::Spi1 => 1 << 16,
            TriggerSource::Uart1 => 1 << 17,
        }
    }
}

/// ADC 输入引脚 → 通道号。
pub trait AdcPin {
    const CHANNEL: u8;
}

macro_rules! adc_pins {
    ($(($port:ident, $n:literal, $ch:literal)),* $(,)?) => {
        $(
            impl AdcPin for Pin<$port, $n, Analog> {
                const CHANNEL: u8 = $ch;
            }
        )*
    };
}

adc_pins!(
    (PA, 0, 0),
    (PA, 1, 1),
    (PA, 2, 2),
    (PA, 3, 3),
    (PA, 4, 4),
    (PA, 5, 5),
    (PA, 6, 6),
    (PB, 0, 7),
    (PB, 1, 8),
    (PB, 2, 9),
    (PB, 3, 10),
    (PB, 4, 11),
    (PB, 5, 12),
    (PB, 6, 13)
);
