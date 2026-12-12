/* CW32L010x8 — 64 KiB Flash, 4 KiB SRAM.
 * 依据官方 DFP / probe-rs chip info:
 *   NVM: 0x00000000..0x00010000 (64 KiB)
 *   RAM: 0x20000000..0x20001000 (4 KiB)
 * 注意：同系列的 CW32L012x8 有 8 KiB SRAM，本芯片只有 4 KiB。
 */
MEMORY
{
  FLASH : ORIGIN = 0x00000000, LENGTH = 64K
  RAM   : ORIGIN = 0x20000000, LENGTH = 4K
}
