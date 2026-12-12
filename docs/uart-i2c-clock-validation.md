# UART / I2C 与 HSE、LSE 的关联验证

本文记录「外设时钟源」维度的验证：CW32L010 在 **HSE 32 MHz 系统时钟**下
UART 与 I2C 是否正常，以及 **LSE 32.768 kHz 作为 UART 专用过采样时钟源**是否可用。

硬件（2026-11-25）：

| 用途 | CW32 引脚 | RP2040 引脚 | 说明 |
| --- | --- | --- | --- |
| 调试 / 烧录 | SWD | — | WCH-Link `1a86:8012-0:19898F069E73` |
| UART 验证 | PA03 (UART2_TX) | GP3 | RP 侧接收测位宽 |
| UART 验证 | PA04 (UART2_RX) | GP4 | 本轮未用 |
| I2C 验证 | PB05 (I2C1_SDA, AFR4) | GP15 | 两端内部上拉 |
| I2C 验证 | PB06 (I2C1_SCL, AFR4) | GP16 | 两端内部上拉 |
| 调试串口 | PA05/PA06 | — | 与 WCH-Link CDC 相连（COM12） |

RP2040 侧调试器：J-Link `1366:1024:000023121301`。

## 1. HAL 修复：HSE 的 DIGFLT 位

`freeze()` 构造 `SYSCTRL.HSE` 时原先硬编码 `(1 << 24)`（DIGFLT open），
而 C 库 `SYSCTRL_HSE_Enable()` 的 `Flt` 参数默认是 `SYSCTRL_HSE_FLT_CLOSE`（0），
且注释明确「强干扰环境才打开」。已改为默认关闭，与 C 库及另外一条已验证路径
（`Rcc::enable_hse()`）保持一致。

## 2. UART 在 HSE 32 MHz 下（`ex_uart_hse_pio` + `v_uart_bitbang`）

CW32 先发 8 个 `0x55` 前导（LSB=1，起始位后立即回高，便于对端测位宽），
随后持续发送 xorshift32 字节流，每字节之间留 ~100 µs 空闲。

CW32 侧 RTT：

```
UART-HSE-TX uclk=pclk sys=32000000 pclk=32000000 hse=32000000 lse=0 lsi=0
UART2 CR1=0x00000003 BRRI=208
SYSCTRL CR0=0x00000001 CR1=0x00000193
UART-HSE-TX sent=1024   （之后每秒 1024 字节稳定递增）
```

RP2040 侧：

```
bit width measured = 104 us (baud ≈ 9615)
```

**判定**：

- `CR0.SYSCLK = 1` → SYSCLK 已切到 HSE；`CR1.HSEEN=1`、`HSESTABLE` 有效；
- `BRRI = 208 = 32 MHz / (16 × 9600)`；
- **实测位宽 104 µs → 9615 bps**，与 `32 MHz / 16 / 208` 完全一致；
- 连续发送 8192+ 字节无停顿、无错误中断。

结论：HSE 32 MHz 起振、切换 SYSCLK、UART 波特率三者均正确。

## 3. UART 以 LSE 为 UCLK（专用过采样，`UART_UCLK=lse`）

`Config::hse_32mhz().enable_lse(true)` 后，UART2 配置为
`ClockSource::Lse` + `OverSampling::Special` `@9600`。

```
UART-HSE-TX uclk=lse sys=32000000 pclk=32000000 hse=32000000 lse=32768 lsi=0 (hsi1 hse1 lsi1 lse1)
UART2 CR1=0x00002603 BRRI=874
SYSCTRL CR0=0x00000001 CR1=0x000001D3
UART-HSE-TX sent=7168   （持续发送，无停顿）
```

RP2040 侧同样测得 `bit width = 104 us (baud ≈ 9615)`。

**判定**：

- `CR1 = 0x2603`：`SOURCE[13:12]=2`（LSE）、`OVER[10:9]=3`（专用过采样）、
  `TXEN/RXEN/UARTEN` 均置位；
- `BRRI = 874 = 32768 × 256 / 9600`（专用过采样公式 `UCLK×256/Baud`）；
- LSE 起振稳定（`lse=32768`，`LSESTABLE=1`）；
- 实测位宽 104 µs，与 9600 bps 一致；
- 连续发送 7168+ 字节无停顿。

结论：**LSE 可以作为 UART 的 UCLK 正常工作**。此前一轮「发一字节后卡住」的观察
来自当时固件写法（先发完整包再读回显 + RTT 阻塞），并非硬件或 HAL 限制。

## 4. I2C 在 HSE 32 MHz 下（`ex_i2c_hse` + `v_i2c_slave`）

- CW32：I2C1 主机，`PB05/PB06`（AFR4，开漏 + 内部上拉），100 kHz，目标地址 0x50；
- RP2040：GP15/GP16 位模拟从机（EEPROM 语义，256 字节内存），`into_pull_up_input()` 开内部上拉；
- **无外部上拉电阻**，完全依赖两端内部上拉。

CW32 侧：

```
I2C HSE test: sys=32000000 pclk=32000000 SDA=PB05 SCL=PB06 -> 0x50
```

RP2040 从机侧：

```
I2C slave start=1016 addr_ok=1015 addr_bad=1 txns=1015 wr=1015 rd=0
last=[[50, A5, 5A, 00, FF, 12, 34, 56]]
```

**判定**：

- 1015 次写事务地址全部匹配 0x50（唯一一次 `addr_bad` 是上电第一次半帧）；
- 收到的 8 字节数据 `[50, A5, 5A, 00, FF, 12, 34, 56]` 与 CW32 发送内容**逐字节一致**
  （首字节是 CW32 的轮次计数，在滚动）；
- 总线探针：CW32 启动前 SDA/SCL 均 100% 高（内部上拉有效），
  运行中 SDA 41%、SCL 65% 且每秒数万次跳变（波形正常）。

结论：**无外部上拉时，CW32 与 RP2040 两端内部上拉并联足以支撑 100 kHz I2C**；
CW32 的 I2C 主机在 HSE 32 MHz 下写事务完全正确。

**未完成部分**：CW32 `write_read()` 的读阶段（重复 START + 从机发送）尚未跑通——
位模拟从机在写事务结束后需要更快地识别重复 START，当前轮询实现会错过那几微秒的窗口。
这属于 RP2040 侧测试工具的限制，不影响对 CW32 I2C 主机的判定（写方向已逐字节验证）。

## 5. SPI：本轮接线不可行

CW32 SPI1 的 SCK 只能选 **PA05 / PB00 / PA00**：

- PA05 已被调试串口（WCH-Link CDC，PA05/PA06）占用；
- PB00、PA00 未接入与 RP2040 的排线。

因此本次接线下无法让 CW32 输出 SPI 时钟。若要验证 SPI 与 HSE 的关联，
需要把 SCK 换到未占用的引脚（例如把调试串口挪到 PA00/PA01，腾出 PA05 作 SCK），
或增加 PB00 的连线。

## 6. RP2040 侧工具的两个已知问题（非 CW32 问题）

1. **PIO 的引脚输入通道读不到 GP3**
   - 现象：`mov isr, pins` 快照中 bit3 恒为 0；同一引脚用 SIO 读为 47% 高电平。
   - 已确认：`GPIO3_CTRL.FUNCSEL=6`（PIO0）、`PADS_BANK0.IE=1`、
     `SM0_PINCTRL.IN_BASE=3`、`SHIFTCTRL` 均正确。
   - 结论：当前 rp2040-hal 0.12 / pio 0.3 组合下 PIO 输入未取到该引脚，
     已改用 GPIO 位模拟（`v_uart_bitbang.rs`）完成 UART 验证。
   - PIO 实现（`v_uart_pio.rs`）保留在工程中作为后续排查的起点。

2. **UART 全双工 echo 必须逐字节流水线**
   - CW32 的 UART RX 只有单字节缓冲，发完整包再读会造成溢出丢数据。
   - 正确做法：发字节 i+1 的同时读字节 i 的回显（`ex_stress_uart` 亦采用此模式）。

## 7. 复现命令

```bash
# UART + HSE（PCLK 作 UCLK）
cargo build -p cw32l010-examples --bin ex_uart_hse_pio --release
cargo build -p cw32l010-hw-validator-rp2040 --bin v_uart_bitbang --release

# UART + LSE 作 UCLK（专用过采样）
UART_UCLK=lse cargo build -p cw32l010-examples --bin ex_uart_hse_pio --release

# I2C + HSE
cargo build -p cw32l010-examples --bin ex_i2c_hse --release
cargo build -p cw32l010-hw-validator-rp2040 --bin v_i2c_slave --release

# 总线探针（诊断用）
cargo build -p cw32l010-hw-validator-rp2040 --bin v_i2c_probe --release
cargo build -p cw32l010-hw-validator-rp2040 --bin v_gp3_probe --release
```

两侧固件需同时运行（两个独立 probe）：

```bash
CW="1a86:8012-0:19898F069E73"; RP="1366:1024:000023121301"
probe-rs run --chip RP2040 --probe "$RP" target/thumbv6m-none-eabi/release/v_i2c_slave &
probe-rs run --chip CW32L010x8 --probe "$CW" --verify \
    target/thumbv6m-none-eabi/release/ex_i2c_hse
```
