//! FLASH 读写驱动（对应官方 C 库 `FLASH_ErasePages` / `FLASH_WriteWords` 等）。
//!
//! - 页大小 512 字节，CW32L010x8 共 128 页（0..=127）。
//! - `PAGELOCK` / `CR1` / `CR2` 的高 16 位是 KEY（0x5A5A），每次写都必须带上。
//! - 页擦模式 `CR1.MODE=10`，页写模式 `CR1.MODE=01`，读完恢复原模式。
//! - 每次擦/写后都要等待 `ISR.BUSY==0`，再检查错误位。
//!
//! # Safety 说明
//!
//! 擦写自身运行的页会导致取指停顿（CPU 会等待 FLASH 操作完成），不会损坏，
//! 但一般只应擦写代码不会覆盖的页（例如最后一页）。

use crate::pac;
use crate::pac::common::{Read, RegisterValue, Write};
use crate::rcc::{self, Peripheral};

/// KEY：所有带保护的 FLASH 寄存器的高 16 位。
pub const KEY: u32 = 0x5A5A;
/// FLASH 页大小（字节）。
pub const PAGE_SIZE: usize = 512;
/// CW32L010x8 的总页数。
pub const TOTAL_PAGES: usize = 128;

/// FLASH 操作错误。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// 页地址越界（CW32L010x8 只有 128 页）。
    Address,
    /// 等待 BUSY 超时。
    Timeout,
    /// 编程错误（写入未擦除的区域等）。
    Program,
    /// 目标页仍处于 PAGELOCK 保护状态。
    PageLocked,
    /// PC（并行/预取冲突）错误。
    Parallelism,
}

pub type Result<T> = core::result::Result<T, Error>;

/// FLASH 驱动。
pub struct Flash {
    flash: pac::Flash,
}

impl Flash {
    /// 取得 FLASH 并打开其 AHB 时钟。
    pub fn new(flash: pac::Flash) -> Self {
        rcc::enable(Peripheral::Flash);
        Self { flash }
    }

    /// 释放 PAC 句柄。
    pub fn release(self) -> pac::Flash {
        self.flash
    }

    #[inline]
    fn busy(&self) -> bool {
        unsafe { self.flash.isr().read().busy().get() }
    }

    /// 有界等待上次操作完成。
    fn wait_ready(&self) -> Result<()> {
        for _ in 0..2_000_000u32 {
            if !self.busy() {
                return Ok(());
            }
            core::hint::spin_loop();
        }
        Err(Error::Timeout)
    }

    /// 清除全部错误标志（本芯片 ICR 写 0 清标志）。
    #[inline]
    fn clear_flags(&mut self) {
        unsafe { self.flash.icr().write(pac::flash::Icr::new(0)) };
    }

    /// 读 `ISR` 并把错误位映射成 `Error`；无错误返回 `Ok(())`。
    fn check_isr(&self) -> Result<()> {
        let isr = unsafe { self.flash.isr().read().get_raw() };
        if isr & (1 << 4) != 0 {
            Err(Error::Program)
        } else if isr & (1 << 1) != 0 {
            Err(Error::PageLocked)
        } else if isr & (1 << 0) != 0 {
            Err(Error::Parallelism)
        } else {
            Ok(())
        }
    }

    /// 解锁一个页所在的区块（每 8 页一个 LOCK 位）。
    ///
    /// 官方 C 库是整块解锁（`UnlockMask |= 1 << (page/8)`），这里保持一致。
    pub fn unlock_page(&mut self, page: usize) -> Result<()> {
        if page >= TOTAL_PAGES {
            return Err(Error::Address);
        }
        let cur = unsafe { self.flash.pagelock().read().get_raw() };
        let mask = KEY << 16 | (cur & 0xFFFF) | (1 << (page / 8));
        unsafe { self.flash.pagelock().write(pac::flash::Pagelock::new(mask)) };
        Ok(())
    }

    /// 解锁全部页（`PAGELOCK = 0x5A5A_FFFF`）。
    pub fn unlock_all_pages(&mut self) {
        unsafe {
            self.flash
                .pagelock()
                .write(pac::flash::Pagelock::new(KEY << 16 | 0xFFFF))
        };
    }

    /// 锁回全部页。
    pub fn lock_all_pages(&mut self) {
        unsafe {
            self.flash
                .pagelock()
                .write(pac::flash::Pagelock::new(KEY << 16))
        };
    }

    /// 擦除一页（512 字节变成 0xFF）。页号 0..=127。
    pub fn erase_page(&mut self, page: usize) -> Result<()> {
        if page >= TOTAL_PAGES {
            return Err(Error::Address);
        }
        self.wait_ready()?;
        self.clear_flags();
        let cr1_bak = unsafe { self.flash.cr1().read().get_raw() };
        // MODE=10b：页擦模式（KEY 高 16 位必须同时写）。
        unsafe {
            self.flash.cr1().write(pac::flash::Cr1::new(
                KEY << 16 | (cr1_bak & 0x0000_FFFF) | 0x02,
            ));
            // 向页首地址写 0 触发擦除。
            core::ptr::write_volatile((page * PAGE_SIZE) as *mut u8, 0u8);
        }
        self.wait_ready()?;
        unsafe {
            self.flash
                .cr1()
                .write(pac::flash::Cr1::new(KEY << 16 | (cr1_bak & 0x0000_FFFF)));
        }
        self.check_isr()
    }

    /// 按字（32 位）写入，地址必须 4 字节对齐。
    ///
    /// 官方 C 库 `FLASH_WriteWords` 每写一个字等待一次 BUSY，这里保持一致。
    pub fn write_words(&mut self, addr: u32, words: &[u32]) -> Result<()> {
        if addr as usize + words.len() * 4 > TOTAL_PAGES * PAGE_SIZE || addr & 3 != 0 {
            return Err(Error::Address);
        }
        self.wait_ready()?;
        self.clear_flags();
        let cr1_bak = unsafe { self.flash.cr1().read().get_raw() };
        // MODE=01b：页写模式。
        unsafe {
            self.flash.cr1().write(pac::flash::Cr1::new(
                KEY << 16 | (cr1_bak & 0x0000_FFFF) | 0x01,
            ));
            for (i, &w) in words.iter().enumerate() {
                core::ptr::write_volatile((addr as usize + i * 4) as *mut u32, w);
                self.wait_ready()?;
            }
            self.flash
                .cr1()
                .write(pac::flash::Cr1::new(KEY << 16 | (cr1_bak & 0x0000_FFFF)));
        }
        self.check_isr()
    }

    /// 读一个字（无需任何模式设置）。
    #[inline]
    pub fn read_word(&self, addr: u32) -> u32 {
        unsafe { core::ptr::read_volatile(addr as *const u32) }
    }

    /// 判断一页是否全 0xFF（擦除态）。
    pub fn page_is_erased(&self, page: usize) -> bool {
        if page >= TOTAL_PAGES {
            return false;
        }
        let base = (page * PAGE_SIZE) as *const u32;
        for i in 0..(PAGE_SIZE / 4) {
            if unsafe { core::ptr::read_volatile(base.add(i)) } != 0xFFFF_FFFF {
                return false;
            }
        }
        true
    }
}
