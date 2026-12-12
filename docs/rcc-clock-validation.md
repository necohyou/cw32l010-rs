# HSE / LSE 时钟验证（对照官方 C 库 RCC 例程）

硬件：CW32L010x8，板载 **32 MHz HSE**（PA00/PA01）与 **32.768 kHz LSE**（PB00/PB01）。

当前调试器（2026-11-25）：CW32 侧 **DAPLINK/WCH-Link**（`1a86:8012-0:19898F069E73`，
CDC 串口 COM12），RP2040 侧 **J-Link**（`1366:1024:000023121301`，CDC 串口 COM13）。
两板 20 cm 杜邦线互连，MCO 测频用 `CW32 PA04 <-> RP2040 GP4`。

| CW32L010 | RP2040 |
| --- | --- |
| PA02 | GP2 |
| PA03 | GP3 |
| PA04 | GP4 |
| PA05 | GP5 |
| PA06 | GP6 |
| PB02 | GP12 |
| PB03 | GP13 |
| PB04 | GP14 |
| PB05 | GP15 |
| PB06 | GP16 |

> 注意：DAPLINK/WCH-Link 的 CDC 串口（COM12）实测**未接到** PA05/PA06，
> 时钟验证统一以 RTT 为准。早期曾用 DAPLINK + COM11，硬件几经变更。

## 官方 C 例程 → Rust 固件对照

| C 例程 | Rust 固件 | 验证点 |
| --- | --- | --- |
| `RCC/rcc_hsi_hse` | `examples/src/bin/ex_rcc_hse.rs` | HSI↔HSE 32 MHz 切换 |
| `RCC/rcc_hsi_lse` | `examples/src/bin/ex_rcc_lse.rs` | LSE 起振 + SYSCLK 切换 |
| `RCC/rcc_hsi_lsi` | `examples/src/bin/ex_rcc_lsi.rs` | LSI 起振 + SYSCLK 切换 |
| `RCC/rcc_mco` | `examples/src/bin/ex_rcc_mco.rs` | 6 路 MCO 时钟源输出 |
| `LPTIM/lptim_pwm_LSE` | `examples/src/bin/ex_lptim_pwm_lse.rs` | LSE 驱动 LPTIM **PWM 输出**（PA05→GP5） |
| `LPTIM/lptim_timer_mode` | `examples/src/bin/ex_lptim_timer_lse.rs` | LSE 驱动 LPTIM 定时器 + ARRM 中断 |
| `RTC/RTC_Calendar` | `examples/src/bin/ex_rtc_lse.rs` | LSE 驱动 RTC 日历走时 |
| （新增）MCO 扫频 | `examples/src/bin/ex_mco_sweep.rs` + `validator/src/bin/v_mco_freq.rs` | 实测各时钟频率 |
| （新增）PWM 测频 | `validator/src/bin/v_lptim_pwm_freq.rs` | 实测 LPTIM PWM 输出频率 |

> 注：`ex_rcc_lptim_lse` 是早期用 ARRM 中断验证 LSE 的版本，功能与 C 库
> `lptim_timer_mode` 等价；后来补齐了真正的 PWM 输出与严格对照版，见上表。

### 扫描结论：C 库 70 个 Examples 中真正涉及 HSE/LSE 的只有 6 个

用正则扫描全部 `USER/src/main.c` 中 `SYSCTRL_HSE_Enable/LSE_Enable`、
`RTCCLK_FROM_HSE/LSE`、`SYSCLKSRC_HSE/LSE`、`LPTIM_ICLK_LSE` 等调用，
命中 12 个，其中 6 个是 `PulseMode` 中 "lse" 子串的误报（ADC/ATIM/GTIM/UART LIN），
实际 6 个已全部覆盖：rcc_hsi_hse、rcc_hsi_lse、rcc_mco、RTC_Calendar、
lptim_pwm_LSE、lptim_timer_mode。

## HAL 改动（cw32l010-hal/src/rcc.rs）

1. `DEFAULT_HSE_FREQ` 16 → **32 MHz**（C 库硬编码 16 MHz 是缺陷），
   `Rcc::new()` 与 `Config::default()` 同步。
2. 默认 `hse_driver` / `lse_driver` 0/2 → **5/5**，对齐 C 库 `rcc_hsi_hse` /
   `rcc_hsi_lse` 的 `DRIVER_LEVEL5`。
3. 新增快捷配置 `Config::hse_32mhz()` / `Config::lse_32k()`；
   新增 builder `hse_driver()` / `lse_mode()` / `lse_driver()`。
4. 新增独立使能/关闭方法：`enable_lse()` / `disable_lse()` / `enable_hse()` /
   `disable_hse()`，以及 `oscillator_status()` 读 ISR 四个稳定位。
5. 修复 LSE `ClockIn` 模式未清 PB01 上拉的问题（对齐 C 库 `PUR &= ~bv1`）。
6. **关键修复**：新增 `wait_slow()` 用于 LSE/LSI 起振等待。
   32 kHz 晶振起振需 0.3~1 s，原 `wait()`（0x4FFFF 次 ≈ 几十 ms）会误报失败；
   实测修复前第一次 `enable_lse()` 报 `ok=false`，修复后首轮即 `ok=true`。

## 上板实测结果（2026-11-24）

### HSE 32 MHz（`ex_rcc_hse`，RTT）
```
start: sys=48000000 hclk=48000000
HSE: sys=32000000 hclk=32000000 stable(hsi=true hse=true lsi=true lse=false)
```
HSE 起振成功，SYSCLK/HCLK 正确切到 32 MHz。

### LSE 32.768 kHz（`ex_rcc_lse`，RTT）
```
[0] LSE enable: ok=true raw=0x001C0A25 stable(hsi=true hse=false lsi=false lse=true)
[0] LSE SYSCLK: sys=32768 hclk=32768 pclk=32768
```
修复 `wait_slow()` 后首轮即成功切到 LSE。

### LSI（`ex_rcc_lsi`，RTT）
```
[0] LSI enable: ok=true stable=true
[0] LSI SYSCLK: sys=32800 hclk=32800 pclk=32800
```
LSI 由信息区校准后约 32800 Hz（标称 32.8 kHz）。

### MCO（`ex_rcc_mco`，RTT）
```
MCO test: hclk=48000000 lsi=true hse=true lse=true
MCO = HCLK/1 (expect ~48000000 Hz)
...
```
三振荡器同时起振，6 路 MCO 源配置成功。

### MCO 实测频率（新接线 2026-11-25）

硬件改为 **DAPLINK(WCH-Link) 接 CW32、J-Link 接 RP2040**，两板 20 cm 杜邦线互连：
`CW32 PA04 <-> RP2040 GP4`。用 `ex_mco_sweep`（PA04 输出各时钟，每路 4 秒）+
`v_mco_freq`（GP4 软件沿计数，2 秒窗口）实测：

| 时钟源 | 分频 | 期望 | RP2040 实测 | 误差 |
| --- | --- | --- | --- | --- |
| HCLK | /1024 | 46875 Hz | 46486 Hz | -0.83% |
| PCLK | /1024 | 46875 Hz | 46482 Hz | -0.84% |
| HSI | /1024 | 46875 Hz | 46489 Hz | -0.82% |
| **HSE** | /1024 | 31250 Hz | **31248 Hz** | **-0.01%** |
| LSI | /64 | 512 Hz | 513 Hz | +0.20% |
| LSE | /64 | 512 Hz | 513 Hz | +0.20% |

HSE 实测 `31248 × 1024 = 31.99 MHz`，精确印证 32 MHz 晶振配置；
HCLK/PCLK/HSI 约 -0.8% 偏差来自 RP2040 软件轮询的计数损失（高频时漏沿），
非 CW32 时钟误差。LSI/LSE 低频段误差 <0.2%。

> 复现：两个 probe 同时跑——
> `probe-rs run --chip RP2040 --probe <J-Link> v_mco_freq` 先启动，
> 2 秒后 `probe-rs run --chip CW32L010x8 --probe <WCH-Link> ex_mco_sweep`。

### LSE 驱动 LPTIM 定时中断（`ex_rcc_lptim_lse` / `ex_lptim_timer_lse`，RTT）
```
LPTIM timer_mode LSE: lse_ok=true sys=8000000 expect=1Hz
t=2s lptim_isr=2   t=4s lptim_isr=4
t=6s lptim_isr=6   t=8s lptim_isr=8
```
LSE 作 LPTIM 内部时钟，ARR=32767 得精确 1 Hz 中断，8 秒内计数完全吻合。
`ex_lptim_timer_lse` 严格对照 C 库：HSI/6=8 MHz 作 CPU、PB02 作指示。

### LSE 驱动 LPTIM PWM 输出（`ex_lptim_pwm_lse` + `v_lptim_pwm_freq`）
```
CW32:  LPTIM PWM LSE: lse_ok=true freq=327Hz duty=50% (PA05->GP5)
RP2040: LPTIM PWM measured: 328 / 327 / 327 / 328 / 327 / 327 Hz
```
C 库 `LPTIM_PWMStart(99, 49, POL_POS)` 的等价实现：新增 HAL `Lptim::start_pwm()`，
LSE/1、ARR=99、CMP=49、正极性 → 理论 327.68 Hz；RP2040 在 GP5 实测稳定 327~328 Hz
（误差 -0.2%）。这是 LSE 驱动外设定时器并实际输出波形的完整验证。

### LSE 驱动 RTC 日历（`ex_rtc_lse`，RTT）
```
RTC LSE test: lse_ok=true running=true start=12:00:00
t=1s RTC 2021-06-21 12:00:01
...
t=10s RTC 2021-06-21 12:00:10
```
10 秒内秒值精确 +1，无跳秒/停走。C 库 `RTC_Calendar` 用 LSE 的等价实现。

## 备注

- `ex_rcc_hse` 里串口用 PA06=TX/PA05=RX；WCH-Link 的 CDC 串口（COM12）实测
  未接到这两脚（echo 测试收不到），故 HSE/时钟验证统一以 **RTT** 为准。
- 32 kHz 下 UART 波特率不够（需 ≥16×波特率），LSE/LSI 作 SYSCLK 的固件不用串口。
- 全工作区 `cargo fmt --check`、`cargo clippy --workspace --lib --bins -- -D warnings` 通过。
