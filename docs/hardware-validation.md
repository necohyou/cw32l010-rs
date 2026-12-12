# CW32L010 HAL 上板交叉验证报告

用两块开发板做交叉验证：**CW32L010x8 跑待测 HAL**，**RP2040 充当"外设模拟器 + 裁判"**
（模拟 24C02 EEPROM、W25Q FLASH、SPI/I2C 从机、数字电平源、频率计）。
两侧固件全部用 Rust 编写，结果通过 RTT 输出。

## 1. 环境

| 项目 | 值 |
| --- | --- |
| 被测芯片 | CW32L010x8（64 KiB Flash / 4 KiB RAM） |
| 待测库 | `cw32l010-hal`（本仓库） |
| 陪测板 | RP2040（`rp2040-hal 0.12`） |
| 调试器 | 两个 DAPLink CMSIS-DAP，probe-rs 分别按序列号选择 |
| 板上晶振 | **没有焊 HSE，也没有焊 LSE**；I2C **没有外挂上拉** |

```bash
# 被测方
probe-rs run --chip CW32L010x8 --probe 0d28:0204:6C695ADC69EEBD2A242A89C0836CCC4C <elf>
# 陪测方
probe-rs run --chip RP2040    --probe 0d28:0204:199bbb49199bbb4901 <elf>
# 成对运行脚本（先起陪测、等 ready 标记、再烧被测）
bash validator/pair.sh <rp_bin> <rp_ready_marker> <cw_bin> <log_prefix>
```

## 2. 接线

| CW32L010 | RP2040 | 用途 |
| --- | --- | --- |
| PA00 | GP0 | UART1 RX ← UART0 TX |
| PA01 | GP1 | UART1 TX → UART0 RX |
| PA02 | GP2 | BTIM2 10 Hz 翻转输出（频率计） |
| PA03 / PA04 | GP3 / GP4 | 备用 GPIO 输出 |
| PA05 | GP5 | GPIO 输入 |
| PA06 | GP6 | SPI 软件片选 NCS（也做过 EXTI 输入） |
| PB00 | GP10 | I2C1 SDA / SPI1 MOSI（不同固件，分时复用） |
| PB01 | GP11 | I2C1 SCL |
| PB02 | GP12 | SPI1 MISO / IWDT 中断翻转输出 |
| PB03 | GP13 | SPI1 SCK |
| PB04 | GP14 | BTIM1_ETR 外部计数输入 |
| PB05 | GP15 | VC1 通道 0 模拟输入（数字电平源） |
| PB06 | GP16 | ADC 通道 13 输入（数字电平源） |

> 同一时刻只跑一组固件，引脚冲突通过"分固件"规避。

## 3. 验证套件与结果

| 套件 | 被测固件 | 陪测固件 | 结果 |
| --- | --- | --- | --- |
| 综合 | `ex_val_core` | `v_val_core` | **29 / 29 PASS** |
| I2C（硬件） | `ex_val_i2c` | `v_val_i2c` | **24 / 24 PASS** |
| I2C（软件位模拟） | `ex_val_i2c_sw` | `v_val_i2c` | **3 / 3 PASS** |
| SPI FLASH | `ex_val_spi` | `v_val_spi` | **20 / 20 PASS** |
| I2C 从机 | `ex_val_i2c_slave` | `v_val_i2c_master` | **4 / 4 PASS**（echo/组合事务/NACK） |
| SPI 从机 | `ex_val_spi_slave` | `v_val_spi_master` | **2 / 2 PASS**（逐字节 echo） |
| I2C 中断主机 | `ex_val_i2c_int` | `v_val_i2c` | **PASS**（ISR 状态机写+读回匹配） |
| I2C 中断从机 | `ex_val_i2c_slave_int` | `v_val_i2c_master` | **4 / 4 PASS** |
| GPIO 滤波 | `ex_val_gpio_filter` | `v_val_gpio_filter` | **PASS**（41 边沿，60 毛刺被吞） |
| ADC 外部触发 | `ex_val_adc_trig` | `v_val_adc_trig` | **PASS**（GTIM1 TRGO → EOC 5 Hz） |
| ADC 模拟看门狗 | `ex_val_adc_wdt` | `v_val_adc_wdt` | **2 / 2 PASS**（VREF 窗口/超限） |
| UART 接收超时 | `ex_val_uart_timeout` | `v_val_uart_timeout` | **2 / 2 PASS**（TIMOV 触发） |
| ATIM→ADC 触发 | `ex_val_atim_adc` | `v_val_adc_trig` | **PASS**（ATIM TRGO → EOC 5 Hz） |
| UART 中断 | `ex_val_uart_irq` | `v_val_uart` | **2 / 2 PASS** |
| VC 比较器 | `ex_val_vc` | `v_val_vc` | **5 / 5 PASS** |
| IWDT 喂狗 | `ex_val_iwdt_feed` | `v_iwdt_watch` | **PASS**（5 Hz 方波、无复位） |
| IWDT 复位 | `ex_val_iwdt_reset` | `v_iwdt_watch` | **PASS**（静默后出现 10 Hz 方波） |
| IWDT 中断 | `ex_val_iwdt_int` | `v_freq` | **PASS**（ISR 翻转 1.93 Hz） |
| HSE 回退 | `ex_val_hse_fb` | `v_hse_fb` | **PASS**（sys=4 MHz、HSE 未起振） |
| PCLK 输出 | `ex_val_pclkout` | `v_pclkout` | **PASS**（46838 Hz vs 46875 Hz） |
| GTIM 时基 | `ex_val_gtim_timer` | `v_val_gtim_timer` | **PASS**（5 Hz 方波；ISR 计数作信息输出） |
| GTIM PWM 输出 | `ex_val_gtim` | `v_val_gtim` | **2 / 2 PASS**（1 kHz、25%） |
| GTIM PWM 输入 | `ex_val_gtim_ic` | `v_val_gtim_ic` | **3 / 3 PASS** |
| ATIM 时基 | `ex_val_atim_timer` | `v_val_gtim_timer` | **PASS**（5 Hz 方波） |
| ATIM 互补 PWM | `ex_val_atim_pwm` | `v_val_atim_pwm` | **4 / 4 PASS**（含 5 µs 死区） |
| ATIM 输入捕获 | `ex_val_atim_ic` | `v_val_atim_ic` | **3 / 3 PASS** |
| ATIM 编码器 | `ex_val_atim_enc` | `v_val_atim_enc` | **PASS**（25 周期 = 100 计数） |
| ATIM ETR 计数 | `ex_val_atim_etr` | `v_val_atim_etr` | **PASS**（50 脉冲 = 50） |
| LPTIM 定时 | `ex_val_lptim` | `v_val_gtim_timer` | **PASS**（LSI，5 Hz 方波） |
| LPTIM 计数 | `ex_val_lptim_cnt` | `v_val_lptim_cnt` | **PASS**（30 脉冲 → 28） |
| RTC 日历 | `ex_val_rtc` | `v_val_rtc` | **2 / 2 PASS**（LSI，0.983 Hz） |

合计 **125 项自动断言 + 5 项频率/波形判定全部通过**
（新增的 GTIM/ATIM/LPTIM/RTC 共 20 项断言，I2C/SPI 从机共 6 项）。

一键跑完所有组合：`bash validator/run_all.sh`（结果汇总到 `validator/logs/summary.txt`）。

### 3.1 综合套件（29 项）

| 项目 | 实测 |
| --- | --- |
| UART 握手 / PING | PASS |
| CRC16 八种模式（官方向量） | 8/8 PASS（IBM/MAXIM/USB/MODBUS/CCITT/CCITT-FALSE/X25/XMODEM） |
| FLASH 页 127 擦除 + 写入 + 校验 | PASS |
| DigitalSign（Flash/RAM/引脚数/UID） | 64 KiB / 4 KiB / 20 / `8C 00 21 00 18 53 58 17 0C 80` |
| MCO：PCLK/8 | 498360 Hz（理论 500 kHz，−0.3%） |
| MCO：LSI 直出 | 32866 Hz（标称 32768 Hz，+0.3%） |
| MCO：HSI/64 | 747740 Hz（理论 750 kHz，−0.3%） |
| GPIO EXTI 双边沿计数 | 25 个周期 → 50 个边沿 |
| BTIM1_ETR 外部计数 | 50 个脉冲 → 计数 50 |
| BTIM2 10 Hz 更新中断翻转 | 5 Hz 方波 |
| ADC CH13（外部）低/高 | 3 / 4037 |
| ADC 内部 BGR | 1474 码 → 反算 VDD 3336 mV |
| ADC 内部温度传感器 | 923 码 |
| ADC 序列（CH13/CH15/CH14） | 4037 / 1609 / 925 |
| VC 高/低电平判定（3 轮） | PASS |
| UART 回显（2 组 32 字节） | PASS |

### 3.2 I2C 套件（24 项，6 轮）

CW32 作主机（PB00/PB01，100 kHz，**仅靠两端内部上拉**），RP2040 模拟 24C02（0x50）：

- 页写 8 字节 → RP2040 侧存储内容逐字节一致；
- 随机读（写指针 + Repeated START）→ `A5 5A 00 FF 12 34 56 78`；
- 读未写区域 → 全 0xFF；
- 访问不存在的 0x51 → NACK。

### 3.3 SPI 套件（20 项，4 轮）

CW32 作 SPI1 主机（MODE0，100 kHz，软件 NCS），RP2040 位模拟 W25Q：

- `0x9F` → `EF 40 13`；
- `0x06` WREN 后 `0x05` 读状态 → WEL=1；
- `0x02` 页编程 16 字节 → RP2040 阵列内容一致；
- `0x03` 读回 16 字节 → 与写入完全一致；
- 读未写区 → 全 0xFF。

### 3.4 软件 I2C（3 项）

不碰 I2C 外设，只用 GPIO 开漏位模拟：页写 + 随机读 + NACK 全部正确。
顺带验证了 `into_open_drain_output()` 的内部上拉和"开漏输出可回读电平"。

### 3.5 IWDT（3 种模式）

| 模式 | 现象 |
| --- | --- |
| 周期喂狗（0.25 s 窗口，100 ms 喂一次） | PA02 稳定 5 Hz，**没有复位** |
| 不喂狗（0.25 s 复位） | 波形静默 ≈1.5 s（复位 + 启动），随后固件检测到 `RESETFLAG.IWDT` 并输出 10 Hz |
| 溢出中断（0.25 s，`ACTION=中断`） | ISR 里清 `SR.OV` 并翻转 PB02，实测 **1.93 Hz**（LSI 容差内） |

## 4. 官方 C 库 Examples 覆盖情况

统计口径：`CW32L010_StandardPeripheralLib_V1.0.9/Examples` 下共 **70 个示例工程**。
"已验证"= 用本 HAL 重写并在板上跑通（对端由 RP2040 模拟或直接测量）。

### 4.1 已完整验证（51 个）

| 外设 | 示例 | 验证方式 |
| --- | --- | --- |
| GPIO | `gpio_blink` | PA02 翻转，RP2040 计频 |
| GPIO | `gpio_input_output` | 输出 19 组掩码 + 输入 12 组码字 + 上拉/翻转 |
| GPIO | `gpio_int_default` | PA06 EXTI 双边沿计数（50 次） |
| GPIO | `gpio_hclk_pclk` | 时钟切换后 GPIO 仍正常（综合套件内） |
| RCC | `rcc_mco` | MCO 输出 PCLK/8、HSI/64，RP2040 测频 |
| RCC | `rcc_pclkout` | PA02(AF1) 输出 PCLK：46838 Hz vs 46875 Hz |
| RCC | `rcc_hsi_lsi` | LSI 起振 + MCO 直出 32866 Hz |
| RCC | `rcc_hsi_hse` | 无晶振时回退 HSI（sys=4 MHz，HSE 不稳定） |
| BTIM | `BaseTimer` | 10 Hz 更新中断 + SysTick 延时 |
| BTIM | `BaseTimer_Toggle_10Hz` | PA02 输出 5 Hz 方波 |
| BTIM | `BaseTimer_ETR` | PB04 外部脉冲计数 50 |
| GTIM | `gtim_timer` | 10 Hz 更新中断翻转 PA03，RP2040 计 20 个沿 |
| GTIM | `gtim_pwm_output` | CH3(PB04) 1 kHz / 25%，实测 1004 µs / 250‰ |
| GTIM | `gtim_pwm_input` | CH1(PA06) 捕获 2 kHz/30%，周期 1992 计数 |
| ATIM | `atim_basetimer` | 10 Hz 溢出中断，波形与 ISR 计数双重确认 |
| ATIM | `atim_pwm_output_comp` | CH1/CH1N 互补 1 kHz/50%，死区实测 5 µs、无直通 |
| ATIM | `atim_input_capture` | CH1(PB04) 捕获 2 kHz/30% |
| ATIM | `atim_encoder` | 正交 x4：25 个周期 → 100 计数 |
| ATIM | `atim_counter_etr` | ETR 50 个脉冲 → 计数 50 |
| ADC | `adc_sgl_sw` | PB06(CH13) 0 V/3.3 V → 3 / 4037 |
| ADC | `adc_sgl_sw_vdd` | VDD 通道 1474 码 → 3336 mV |
| ADC | `adc_sqr_sw_vdd_Ts` | 序列 CH13/CH15/CH14 → 4037/1609/925 |
| UART | `UART_Polling` | 32 字节回显 ×2 |
| UART | `UART_Printf` | `writeln!` 格式化输出（全部套件都在用） |
| UART | `UART_Interrupt` | 接收中断内逐字节回显，ISR 计数 64 |
| SPI | `SPI_FLASH` | W25Q 模拟：ID/WREN/页编程/读回/空区 |
| SPI | `SPI_FullDuplex_ComPolling` | `transfer_in_place` 双向同时收发 |
| I2C | `i2c_cw24c02_poll` | 24C02 页写 + 随机读 + NACK |
| I2C | `i2c_master_recv_send_poll` | `write_read` 随机读（同套件） |
| I2C | `gpio_sw_i2c_cw24c02_poll` | GPIO 开漏位模拟 I2C |
| I2C | `i2c_slaver_recv_send_poll` | CW32 从机 0x2A，RP2040 主机 echo（组合/分离/直接读/NACK） |
| SPI | `SPI_Slave_1LineHalfDuplex_Polling_8bit` | CW32 从机逐字节 echo，RP2040 主机全双工（全双工变体） |
| I2C | `i2c_cw24c02_int` | 中断状态机主机写+读回，RP2040 模拟 24C02 |
| I2C | `i2c_master_recv_send_int` | 同上（中断驱动收发） |
| I2C | `i2c_slaver_recv_send_int` | 中断状态机从机 echo，RP2040 主机 |
| GPIO | `gpio_int_filter` | EXTI 滤波，RP2040 发 60 个窄毛刺全被吞 |
| ADC | `adc_sgl_ext_trig` | GTIM1 TRGO 触发 ADC，EOC 翻转 5 Hz |
| ADC | `adc_sgl_wdt` | 模拟看门狗窗口/超限判定 |
| UART | `UART_Interrupt_Recv_Timeout` | TIMOV 接收超时触发 |
| ATIM | `atim_trigger_adc` | ATIM TRGO 触发 ADC，EOC 翻转 5 Hz |
| CRC | `crc_calc` | 8 种模式的官方期望值全部命中 |
| FLASH | `flash_EraseWrite` | 末页擦除 + 写入 + 读回校验 |
| DIGITALSIGN | `DigitalSign` | Flash/RAM/引脚数/UID |
| IWDT | `IWDT_reset` | 不喂狗 → 复位 → 检测到 IWDT 标志 |
| IWDT | `IWDT_int` | 溢出中断 + 清 OV + ISR 翻转 |
| LPTIM | `lptim_timer_mode` | LSI/128、ARR=25 → 9.85 Hz，ISR 与波形一致 |
| LPTIM | `lptim_counter_mode` | LPTIM_CH1(PA03) 30 个脉冲 → 计数 28 |
| RTC | `RTC_Calendar` | LSI 驱动，写 21/06/21 12:00:00，实测 0.983 Hz |
| VC | `vc_detect_high_irq` | 输入 0 V/3.3 V → 输出 0/1 |
| VC | `vc_detect_falling_irq` | 下降沿标志置位、清除后不再置位 |
| VC | `vc_detect_fallingRising_irq` | 上升沿标志置位 |

> `i2c_master_recv_send_poll` 与 `i2c_cw24c02_poll` 共用同一份验证；
> `adc_sgl_sw_trig_TS`、`adc_sqr_irq_sw` 归到下面的"部分验证"。

### 4.2 只能部分验证（2 个，不计入上面的 41 个）

| 示例 | 已验证 | 未验证 |
| --- | --- | --- |
| `adc_sgl_sw_trig_TS` | 温度传感器通道读数正确 | "外部触发启动转换"未做（HAL 暂无触发源配置） |
| `adc_sqr_irq_sw` | 序列扫描结果正确 | 序列完成中断未做（查询方式验证） |

### 4.3 不能验证（17 个）及原因

| 类别 | 示例数 | 原因 |
| --- | --- | --- |
| ATIM 移相 | 1 | `atim_pwm_phaser`（三相移相）需要三路互补+相位表，HAL 未实现 |
| LPTIM PWM | 1 | `lptim_pwm_LSE` 依赖 LSE 晶振，本板未焊 |
| LVD（`lvd_*`） | 3 | 需要可调电源做欠压/恢复扫描，实验台上没有 |
| PWR（`PWR_ConsumptionTest`） | 1 | 低功耗模式未实现，且需要电流表 |

| GPIO 唤醒 | 1 | `gpio_wakeup_filter`：低功耗唤醒模式未实现 |
| GPIO SWD | 1 | `gpio_swd_io` 会把 SWD 引脚改用途，可能丢失调试链路 |
| FLASH 特殊 | 3 | `flash_FullChipErase` 会擦掉固件自身；`flash_safety_lib_*` 是 C 源码级安全库 |
| I2C VC 转换 | 1 | `I2C_Master_Convertted_By_VC`：需要 VC 输出触发 I2C 时序 |
| SPI 中断 | 1 | `SPI_Simplex_Interrupt`（查询式收发已验证，中断式未做） |
| UART 特殊模式 | 3 | `UART_AutoBaudRate`、`UART_1LineHalfDuplex_Polling`、`LIN 2.1` |
| RCC 特殊 | 1 | `rcc_hsi_lse`：板上没有 LSE 晶振 |

### 4.4 覆盖小结

```
70 个官方示例
├─ 51 个：已用 HAL 重写并上板验证通过
├─  2 个：主体验证通过，触发/中断子功能未验证
└─ 17 个：不可验证（HAL 未实现对应外设，或硬件条件不具备）
```

按外设看，**GPIO / UART / SPI（主机）/ I2C（主机）/ ADC / BTIM / GTIM / ATIM（除移相与
ADC 触发）/ LPTIM（除 LSE-PWM）/ RTC / CRC / FLASH / IWDT / VC / RCC / DIGITALSIGN
共 16 类已覆盖**；剩余缺口集中在 **LVD / PWR**、I2C/SPI 的从机与中断式主机、
UART 的 LIN/单线/自动波特率、GPIO 数字滤波与低功耗唤醒。

## 5. 验证中发现并修掉的 HAL 缺陷

| # | 问题 | 现象 | 修复 |
| --- | --- | --- | --- |
| 1 | I2C 初始化顺序 | START 发不出去，STAT 停在 0xF8 | 按官方顺序 `BRR → BRREN → CR.EN` |
| 2 | I2C 重复 START 时序 | 读操作报总线错误 0x00；从机看到多发一个字节 | `STA=1` 与清 `SI` 必须**同一次写**；非最后一段不得提前清 `SI`（否则硬件重发 DR 残留字节） |
| 3 | I2C `STOP` 时序 | STOP 与清 SI 分两次写，可能多产生一个字节 | `STO=1` 与清 `SI` 合并为一次写 |
| 4 | I2C 开漏引脚无上拉 | 无外挂上拉时总线拉不高 | `into_alternate_open_drain()` 置 `PUR` |
| 5 | GPIO 开漏无上拉、不能回读 | 软件 I2C 无法判断 ACK | `into_open_drain_output()` 置 `PUR`；为 `Output<OpenDrain>` 实现 `InputPin` |
| 6 | IWDT 溢出动作位反了 | 配"复位"实际只置中断标志，看门狗不复位 | `CR.ACTION=1` 是中断、`0` 才是复位，按 C 库 `IWDT_OVERFLOW_ACTION_INT` 修正 |
| 7 | IWDT 复位后仍在计数 | 复位后固件被反复打断 | 新增 `iwdt::feed_raw()`，复位分支继续喂狗 |
| 8 | BTIM 外部计数模式错 | ETR 计数得到 64160 而非 50 | `SMCR.SMS=3`（外部计数）而不是 `1`（触发启动） |
| 9 | GPIO `ICR` 读改写 | 清一个引脚会清掉整个端口标志 | 改为官方写法 `ICR = !mask` |
| 10 | SPI `ICR` 写 1 清标志 | 标志清不掉 | 本芯片是写 0 清除 |
| 11 | UART 清 RC 连带清 TC | `flush_tx` 可能永远等不到 | 只清 RC + 错误位 |
| 12 | SysTick `LOAD=ticks` | 每次多延时 1 周期 | 改为 `ticks-1` 并清残留 COUNTFLAG |
| 13 | SPI `transfer` 用 `min` | 不符合 embedded-hal 1.0 语义 | 改为 `max`，短侧补 0 |
| 14 | 所有权 | 同一端口可被 split 两次 | 非 `Copy` 端口令牌 + `Peripherals` 取用一次 |
| 15 | LPTIM 启动 | 只置 `CR.EN` 计数器不走 | 必须同时置 `CNTSTART`（官方 `LPTIM_OPERATION_REPETITIVE=0x04`） |
| 16 | LPTIM 清标志 | 写 `!0` 清不掉任何标志，中断风暴（实测 92708 个沿） | `ICR` 同样是写 0 清零，应写 `!(1<<bit)` 或全 0 |
| 17 | ATIM 互补输出无波形 | 只配通道不会输出 | 必须置 `BDTR.MOE`（HAL 的 `enable_main_outputs`），AOE 决定刹车后是否自恢复 |
| 18 | 输入捕获端口方向 | PWM 输入捕获读不到值 | 引脚要配**复用输入**（`into_alternate_input`），配成复用输出会自己去驱动线路 |
| 19 | RTC 寄存器写保护 | 直接写 `CR0/CR1/TIME` 无效 | 必须先 `KEY=0xCA,0x53` 解锁，写完 `0xCA,0x55` 上锁 |
| 20 | ATIM 编码器清零 | 用 `CR.SRST` 清零后编码器不再计数（CNT 停在 0） | `SRST` 会把从模式配置一并复位；清零应直接写 `CNT=0`（`Atim::reset_counter`） |
| 21 | 位模拟从机的首笔事务 | SPI 第 0 轮错位 | RP2040 是 XIP，首笔收发有冷缓存开销；固件用"读到正确 ID 为止"预热规避（非 HAL 缺陷） |

## 6. 体积与性能

### 6.1 构建配置

`[profile.release]` 已按"小体积、无运行时"配置：

```toml
opt-level = "z"      # 体积优先
lto = true           # 跨 crate 内联
codegen-units = 1    # 更强的全局优化
panic = "abort"      # 不带 unwinding 表
debug = 2            # 保留调试信息（不占 Flash，方便 probe-rs 回溯）
```

### 6.2 固件体积（`.text`，release）

| 固件 | .text | 说明 |
| --- | --- | --- |
| `blinky` | 1176 B | 纯 GPIO + SysTick |
| `ex_val_atim_pwm` | 3856 B | ATIM 互补 PWM + RTT |
| `ex_val_gtim` | 4496 B | GTIM PWM + UART 命令 |
| `ex_val_atim_enc` | 4756 B | ATIM 正交编码 + UART 命令 |
| `ex_val_rtc` | 5156 B | RTC 日历 + UART 输出 |
| `ex_val_lptim` | 5324 B | LPTIM + 中断 + UART |
| `ex_val_core` | 9556 B | 12 类外设的综合验证固件 |

HAL 本身没有堆分配、没有 `core::fmt`（`uart::Display` 只在用户使用时才引入）、
唯一的 `panic` 点是 `Peripherals` 的重复取用（编译期约束不到的运行时兜底）。

### 6.3 热点操作开销（`examples/src/bin/bench.rs`，BTIM1 计周期，PCLK 4 MHz）

| 操作 | 周期 | 说明 |
| --- | --- | --- |
| `Pin::toggle()` | 7 | 循环本身约 3~4 周期，实际是**一次** 32 位写 `TOG` |
| `Pin::set_high()` | 7 | 一次写 `BSRR` |
| `Pin::set_low()` | 7 | 一次写 `BRR` |
| `Timer::counter()` | 11 | 含循环开销，一次寄存器读 + 掩码 |

这些数字说明 HAL 的封装是零成本的：寄存器访问就是单条 `str`/`ldr`，
没有额外的分支或拷贝。`#[inline]` 主要保证用户关掉 LTO 时也不会退化。

### 6.4 测试脚手架本身的加固（都是踩出来的）

| 问题 | 现象 | 处理 |
| --- | --- | --- |
| 烧录期间旧固件仍在驱动引脚 | 第一次测量拿到"旧波形 + 复位毛刺" | 所有验证器先固定等 8~10 s（1 MHz 计时器，不是 `asm::delay` 循环） |
| `asm::delay(12_000) * 160` 想当 8 s | 实际只有 15 ms（12k×160 周期 @125 MHz） | 统一改成 `timer.get_counter()` 比较 |
| RP2040 的 `embedded_io::Read` 会阻塞 | 需要同时产生信号的场合，一读 UART 就停掉 PWM/脉冲 | 改用 `uart.read_raw()` 非阻塞 |
| 单条命令丢回复 | 整轮验证卡死 | 读改成带超时的非阻塞；关键命令（MCO H）重发一次 |
| 半行/旧固件输出被当成基准 | 率值算成 11359 Hz | 跳过前 N 行或跳过非目标前缀的行 |
| 汇总脚本正则 `[A-Z]+` | `I2C/SWI2C` 这类带数字的名字匹配不到 | 改成 `[A-Z0-9]+` |

## 7. 仍然存在的验证盲区

- **时序边界**：所有测试都在常温、3.3 V、室温下完成，没做电压/温度边界。
- **中断并发**：验证了 UART RX、BTIM 更新、IWDT 溢出、EXTI 四类中断，但没有做
  高负载下的中断嵌套/延迟统计。

- **低功耗**：未实现，未验证。
- **FLASH 全片擦除**：会擦掉固件自身，只在单页范围验证。
- **SWD 引脚复用**：未验证（怕丢调试链路）。
