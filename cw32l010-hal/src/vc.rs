//! VC1/VC2 电压比较器。
//!
//! 官方 C 库 `VC1_ChannelInit` 等函数的对应实现：
//!
//! - `INP` 正端可选 4 个通道之一（VC1_CH0 = PB05，VC2_CH0 = PB06……见数据手册）；
//! - `INN` 负端可选通道 / 内部 1.2V BGR / VCDIV 分压输出；
//! - 输出经数字滤波后锁存在 `SR.FLTV`，可用 `output_level()` 轮询，
//!   也可配置 `CR1` 的 HIGH/RISE/FALL 中断。
//!
//! 典型验证用法：正端接被测引脚（如 PB05），负端用内部 BGR 1.2V，
//! 外部驱动引脚电平即可观察比较器翻转。

use crate::pac;
use crate::pac::common::{Modify, Read, Reg};
use crate::rcc::{self, Peripheral};

/// 正端输入通道（`CR0.INP`）。VC1: CH0=PB05, VC2: CH0=PB06。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum InputP {
    Ch0 = 0,
    Ch1 = 1,
    Ch2 = 2,
    Ch3 = 3,
}

/// 负端输入（`CR0.INN`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum InputN {
    /// 通道 0
    Ch0 = 0,
    /// 通道 1
    Ch1 = 1,
    /// 内部 BGR 1.2V（官方 vc_detect 示例的选择）
    Bgr1P2 = 2,
    /// VCDIV 分压输出
    DivOut = 3,
}

/// 输出极性（`CR0.POL`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polarity {
    /// POL=0：同相（VINP > VINN 时输出 1）。
    High,
    /// POL=1：反相。
    Low,
}

/// 数字滤波时钟（`CR1.FLTCLK`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FilterClock {
    Lsi = 0,
    Pclk = 1,
}

/// 比较器配置（对应 C 库 `VC_InitTypeDef` 的常用字段）。
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub input_p: InputP,
    pub input_n: InputN,
    /// 25 mV 迟滞（`CR0.HYS`）。
    pub hysteresis: bool,
    /// 快速响应（`CR0.RESP`）。
    pub fast_response: bool,
    pub polarity: Polarity,
    /// 窗口模式（`CR0.WINDOW`），一般关闭。
    pub window: bool,
    pub filter_clock: FilterClock,
    /// 滤波时间 0..=15（`CR1.FLTTIME`）。
    pub filter_time: u8,
}

impl Config {
    /// 官方 `vc_detect_high_irq` 示例的配置：正端 CH0、负端 BGR1P2、
    /// 25 mV 迟滞、快速响应、PCLK 滤波 4N6。
    pub const fn detect_high() -> Self {
        Self {
            input_p: InputP::Ch0,
            input_n: InputN::Bgr1P2,
            hysteresis: true,
            fast_response: true,
            polarity: Polarity::High,
            window: false,
            filter_clock: FilterClock::Pclk,
            filter_time: 6,
        }
    }
}

/// 比较器中断事件（`CR1` HIGHIE/RISEIE/FALLIE）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// 输出为高
    High,
    /// 上升沿
    Rise,
    /// 下降沿
    Fall,
}

/// VC 实例标记（地址校验 + 时钟使能）。
pub trait Instance {
    const PERIPH: Peripheral;
    /// 该实例对应的 PAC 句柄，用于校验传入的句柄没有张冠李戴。
    fn regs() -> pac::Vc;
}
impl Instance for Vc1 {
    const PERIPH: Peripheral = Peripheral::Vc;
    fn regs() -> pac::Vc {
        pac::VC1
    }
}
impl Instance for Vc2 {
    const PERIPH: Peripheral = Peripheral::Vc;
    fn regs() -> pac::Vc {
        pac::VC2
    }
}

/// VC1 标记类型。
pub struct Vc1;
/// VC2 标记类型。
pub struct Vc2;

/// 电压比较器驱动，`Vc<Vc1>` / `Vc<Vc2>`。
pub struct Vc<V> {
    vc: pac::Vc,
    _marker: core::marker::PhantomData<V>,
}

impl<V: Instance> Vc<V> {
    /// 初始化比较器通道（内部会做实例地址校验）。
    pub fn new(vc: pac::Vc, cfg: Config) -> Self {
        debug_assert_eq!(
            vc.cr0().ptr() as usize,
            V::regs().cr0().ptr() as usize,
            "Vc instance type does not match the passed VC peripheral"
        );
        rcc::enable(V::PERIPH);
        unsafe {
            vc.cr0().modify(|r| {
                r.inn()
                    .set(cfg.input_n as u8)
                    .inp()
                    .set(cfg.input_p as u8)
                    .window()
                    .set(cfg.window)
                    .pol()
                    .set(matches!(cfg.polarity, Polarity::Low))
                    .hys()
                    .set(cfg.hysteresis)
                    .resp()
                    .set(cfg.fast_response)
                    .en()
                    .set(false)
            });
            vc.cr1().modify(|r| {
                r.fltclk()
                    .set(matches!(cfg.filter_clock, FilterClock::Pclk))
                    .flttime()
                    .set(cfg.filter_time & 0x0F)
            });
            vc.sr().modify(|r| r.intf().set(false));
        }
        Self {
            vc,
            _marker: core::marker::PhantomData,
        }
    }

    /// 使能比较器。
    pub fn enable(&mut self) {
        unsafe { self.vc.cr0().modify(|r| r.en().set(true)) };
    }

    /// 关闭比较器。
    pub fn disable(&mut self) {
        unsafe { self.vc.cr0().modify(|r| r.en().set(false)) };
    }

    /// 使能 / 禁止某个中断事件。
    pub fn listen(&mut self, ev: Event, on: bool) {
        let modify = |r: pac::vc::Cr1| match ev {
            Event::High => r.highie().set(on),
            Event::Rise => r.riseie().set(on),
            Event::Fall => r.fallie().set(on),
        };
        unsafe { self.vc.cr1().modify(modify) };
        if on {
            unsafe { self.vc.cr0().modify(|r| r.ie().set(true)) };
        }
    }

    /// 中断标志是否置位。
    pub fn is_interrupt_pending(&self) -> bool {
        unsafe { self.vc.sr().read().intf().get() }
    }

    /// 清中断标志。
    pub fn clear_interrupt(&mut self) {
        unsafe { self.vc.sr().modify(|r| r.intf().set(false)) };
    }

    /// 滤波后的输出电平：true 表示 VINP > VINN（同相配置下）。
    pub fn output_level(&self) -> bool {
        unsafe { self.vc.sr().read().fltv().get() }
    }

    /// 释放 PAC 句柄。
    pub fn release(self) -> pac::Vc {
        self.vc
    }
}
