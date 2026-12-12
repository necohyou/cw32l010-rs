//! CRC16 硬件计算单元。
//!
//! 官方 C 库 `CRC16_Calc_8bit()` 的对应实现：选好模式后逐字节写入 `DR`，
//! 最后读 `RESULT`。模式编码与 C 库 `CRC16_XXX` 宏一致（0..=7）。
//!
//! 已知校验向量（来自官方 `crc_calc` 示例）：对 `00 11 22 33 44 55 66 77`
//! 计算，各模式期望值见 `examples/src/bin/ex_crc.rs`。

use crate::pac;
use crate::pac::common::{Read, RegisterValue, Write};
use crate::rcc::{self, Peripheral};

/// CRC16 模式，数值与 C 库 `CRC16_XXX` 宏一一对应。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Crc16 {
    /// CRC16_IBM
    Ibm = 0,
    /// CRC16_MAXIM
    Maxim = 1,
    /// CRC16_USB
    Usb = 2,
    /// CRC16_MODBUS
    Modbus = 3,
    /// CRC16_CCITT
    Ccitt = 4,
    /// CRC16_CCITTFALSE
    CcittFalse = 5,
    /// CRC16_X25
    X25 = 6,
    /// CRC16_XMODEM
    Xmode = 7,
}

/// CRC 计算单元驱动。
pub struct Crc {
    crc: pac::Crc,
}

impl Crc {
    /// 取得 CRC 单并使能其 AHB 时钟。
    pub fn new(crc: pac::Crc) -> Self {
        rcc::enable(Peripheral::Crc);
        Self { crc }
    }

    /// 按字节流计算 CRC16，返回 16 位结果。
    ///
    /// 每次调用都会重新写模式寄存器，结果寄存器内部自动清零起始值。
    pub fn crc16(&mut self, mode: Crc16, data: &[u8]) -> u16 {
        unsafe { self.crc.cr().write(pac::crc::Cr::new(mode as u32)) };
        for &b in data {
            unsafe { self.crc.dr().write(pac::crc::Dr::new(b as u32)) };
        }
        unsafe { self.crc.result().read().result().get() }
    }

    /// 释放 PAC 句柄。
    pub fn release(self) -> pac::Crc {
        self.crc
    }
}
