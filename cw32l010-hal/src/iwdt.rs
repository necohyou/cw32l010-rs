//! IWDT 独立看门狗（时钟源固定为内部 LSI ~32 kHz）。
//!
//! 官方 C 库 `IWDT_Init` / `IWDT_Refresh` 的对应实现：
//!
//! 1. 使能 LSI 与 IWDT APB 时钟；
//! 2. `KR=0xCCCC` 启动，`KR=0x5555` 解锁寄存器；
//! 3. 写 `CR`（分频/动作/中断/休眠暂停）、`ARR`（重载值）、`WINR`（窗口值）；
//! 4. 等待 `SR` 的 CRF/ARRF/WINRF 清零后 `KR=0x6666` 重新上锁，`KR=0xAAAA` 喂狗。
//!
//! 看门狗溢出动作可选复位或中断；溢出周期 = `(ARR+1) * 2^(PRS+2) / 32768` 秒。

use crate::pac;
use crate::pac::common::{Read, RegisterValue, Write};
use crate::rcc::{self, Peripheral};

/// KR 寄存器的命令序列（与 C 库 `IWDT_XXX_KEY` 宏一致）。
pub const KR_RUN: u16 = 0xCCCC;
pub const KR_UNLOCK: u16 = 0x5555;
pub const KR_LOCK: u16 = 0x6666;
pub const KR_REFRESH: u16 = 0xAAAA;
pub const KR_STOP1: u16 = 0x5A5A;
pub const KR_STOP2: u16 = 0xA5A5;

/// LSI 分频。`周期 = (ARR+1) * 2^(PRS+2) / 32768`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Prescaler {
    /// LSI/4
    Div4 = 0,
    /// LSI/8
    Div8 = 1,
    /// LSI/16
    Div16 = 2,
    /// LSI/32
    Div32 = 3,
    /// LSI/64
    Div64 = 4,
    /// LSI/128
    Div128 = 5,
    /// LSI/256
    Div256 = 6,
    /// LSI/512
    Div512 = 7,
}

/// 溢出动作（`CR.ACTION`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// 只产生中断，不复位。
    Interrupt,
    /// 复位芯片（官方 `IWDT_2_SECS` 等示例用的就是这个）。
    Reset,
}

/// IWDT 配置。
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub prescaler: Prescaler,
    pub action: Action,
    /// 重载值 0..=0xFFFF；溢出周期 `(ARR+1) * 2^(PRS+2) / 32768` 秒。
    pub reload: u16,
    /// 窗口值 0..=0xFFFF；`0xFFF` 关闭窗口功能（官方示例如此用）。
    pub window: u16,
    /// 溢出是否同时产生中断（`CR.IE`）。
    pub interrupt: bool,
    /// 休眠模式下是否暂停计数（`CR.PAUSE`）。
    pub pause_in_sleep: bool,
}

impl Config {
    /// 官方 `IWDT_SetPeriod(2s)` 的等价配置：DIV512、ARR=127。
    pub const fn seconds_2() -> Self {
        Self {
            prescaler: Prescaler::Div512,
            action: Action::Reset,
            reload: 127,
            window: 0xFFF,
            interrupt: false,
            pause_in_sleep: true,
        }
    }

    /// 0.25 秒复位（DIV512、ARR=15），用于快速验证看门狗复位。
    pub const fn quarter_second_reset() -> Self {
        Self {
            prescaler: Prescaler::Div512,
            action: Action::Reset,
            reload: 15,
            window: 0xFFF,
            interrupt: false,
            pause_in_sleep: true,
        }
    }
}

/// IWDT 驱动。
pub struct Iwdt {
    iwdt: pac::Iwdt,
}

impl Iwdt {
    /// 初始化并启动看门狗。
    ///
    /// 调用方必须保证 LSI 已经使能（[`crate::rcc::Config::enable_lsi`]）。
    pub fn new(iwdt: pac::Iwdt, cfg: Config) -> Self {
        rcc::enable(Peripheral::Iwdt);
        unsafe {
            let kr = |v: u16| iwdt.kr().write(pac::iwdt::Kr::new(v as u32));
            kr(KR_RUN);
            kr(KR_UNLOCK);
            iwdt.cr().init(|r| {
                // C 库：IWDT_OVERFLOW_ACTION_INT = CR.ACTION_Msk，即 ACTION=1 是中断、
                // ACTION=0 才是复位。（曾经写反，导致“复位”配置实际只置中断标志。）
                r.pause()
                    .set(cfg.pause_in_sleep)
                    .ie()
                    .set(cfg.interrupt)
                    .action()
                    .set(matches!(cfg.action, Action::Interrupt))
                    .prs()
                    .set(cfg.prescaler as u8)
            });
            iwdt.arr().write(pac::iwdt::Arr::new(cfg.reload as u32));
            iwdt.winr().write(pac::iwdt::Winr::new(cfg.window as u32));
            // 官方 C 库等待 CRF/ARRF/WINRF 清零（有界）。
            for _ in 0..0xFFFF {
                let sr = iwdt.sr().read();
                if !(sr.crf().get() || sr.arrf().get() || sr.winrf().get()) {
                    break;
                }
                core::hint::spin_loop();
            }
            kr(KR_LOCK);
            kr(KR_REFRESH);
        }
        Self { iwdt }
    }

    /// 喂狗（`KR=0xAAAA`）。
    pub fn feed(&mut self) {
        unsafe { self.iwdt.kr().write(pac::iwdt::Kr::new(KR_REFRESH as u32)) };
    }

    /// 清除溢出标志（`SR.OV`，写 0 清零）。
    ///
    /// 中断模式下进 ISR 后必须清，否则会反复进中断。
    #[inline]
    pub fn clear_overflow(&mut self) {
        unsafe { self.iwdt.sr().write(pac::iwdt::Sr::new(!(1 << 3))) };
    }

    /// 溢出标志是否置位（`SR.OV`）。
    #[inline]
    pub fn overflowed(&self) -> bool {
        unsafe { self.iwdt.sr().read().ov().get() }
    }

    /// 看门狗是否在运行（`SR.RUN`）。
    #[inline]
    pub fn is_running(&self) -> bool {
        unsafe { self.iwdt.sr().read().run().get() }
    }

    /// 当前计数器值。
    pub fn counter(&self) -> u16 {
        unsafe { self.iwdt.cnt().read().cnt().get() }
    }

    /// 释放 PAC 句柄（看门狗仍在跑）。
    pub fn release(self) -> pac::Iwdt {
        self.iwdt
    }
}

/// 直接喂狗，不需要持有 [`Iwdt`] 句柄。
///
/// 用于"检测到看门狗复位后重新接管"这类场景：此时 IWDT 仍在计数，
/// 而外设句柄可能已经被别处取走。
#[inline]
pub fn feed_raw() {
    unsafe { pac::IWDT.kr().write(pac::iwdt::Kr::new(KR_REFRESH as u32)) };
}

/// 读取 SYSCTRL 的复位来源标志（含 `IWDT` 位）。
///
/// 位定义与 C 库 `SYSCTRL_RESETFLAG_XXX` 一致：
/// bit0 POR / bit3 LVD / bit4 IWDT / bit6 RSTB(PIN) / bit8 LOCKUP / bit9 SYSRESETREQ。
pub fn reset_flags() -> u32 {
    unsafe { pac::SYSCTRL.resetflag().read().get_raw() }
}

/// 清除复位来源标志（写 1 清零对应位）。
pub fn clear_reset_flags(mask: u32) {
    let cur = reset_flags();
    unsafe {
        pac::SYSCTRL
            .resetflag()
            .write(pac::sysctrl::Resetflag::new(cur & !mask));
    }
}

/// IWDT 复位标志位（`RESETFLAG` bit4）。
pub const RESET_FLAG_IWDT: u32 = 1 << 4;
