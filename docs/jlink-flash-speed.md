# 为什么 J-Link-OB 烧录比 DAPLink 慢

结论先说：**主要原因是 probe-rs 对 J-Link 的默认 SWD 时钟只有 400 kHz**，
而 J-Link-OB 本身支持到 4000 kHz。把速度显式设成 4000 后，同一固件的烧录时间
从约 **2.40 s** 降到 **1.50 s**（配合整片擦除可到 **1.13 s**）。

## 实测数据

环境：probe-rs 0.32.0，J-Link-OB `1366:1024:000023121301`，
目标 CW32L010x8，固件 `ex_uart_echo`（ELF 加载段约 7 KB，占 14 个 512 字节扇区）。

| 配置 | 中位耗时 | 相对默认 |
| --- | --- | --- |
| `download`（默认） | **2.398 s** | — |
| `download --speed 4000` | **1.499 s** | **-37%** |
| `download --speed 4000 --chip-erase` | **1.128 s** | **-53%** |
| `download --speed 4000 --chip-erase --verify` | 1.743 s | -27% |
| `download --verify`（默认速度） | 3.524 s | +47% |

SWD 速度扫描（同固件，扇区擦除）：

| SWD 时钟 | 耗时 |
| --- | --- |
| 100 kHz | 5.498 s |
| 200 kHz | 3.481 s |
| 500 kHz | 2.164 s |
| 1000 kHz | 1.743 s |
| 2000 kHz | 1.543 s |
| 4000 kHz | 1.509 s |

**默认值就是 400 kHz**——probe-rs 的日志直接给出：

```
+0.131s Supported speeds: SpeedInfo { base_freq: 96000000, min_div: 24 }
+0.131s Selecting speed: 400 Hz
```

`base_freq / min_div = 96 MHz / 24 = 4000 kHz` 是上限，400 kHz 是保守默认。
用 `--speed 15000` 会直接报错：`The protocol speed could not be set to '15000' kHz`。

## 三层原因

### 1. 默认 SWD 时钟过保守（主因，占差距的绝大部分）

probe-rs 对 J-Link 不主动协商速度，默认取 400 kHz。这比 J-Link-OB 的上限低 10 倍。
慢速时钟影响的不只是数据传输，还包括**擦除期间的状态轮询**：

| | 默认 400 kHz | 4000 kHz |
| --- | --- | --- |
| 芯片报告的擦除总时间 | 1.053 s | 0.726 s |
| 日志总跨度 | 3.437 s | 2.323 s |

同样的 14 个扇区，慢时钟下擦除本身也多了 0.33 s（每次擦除要反复轮询状态寄存器）。

### 2. 逐扇区擦除（14 × 52 ms）

probe-rs 对 CW32L010 的 flash 算法按 **512 字节扇区**擦除，日志显示：

```
Erasing sector at address 0x00000000
Done erasing sector. Result is 0. This took 52.2911ms
Erasing sector at address 0x00000200
...
```

14 个扇区 × 约 52 ms ≈ **0.73 s**，这是芯片 flash 的物理擦除时间，**与调试器无关**。
两条路径可以规避：

- `--chip-erase`：整片擦除一次，替代 14 次扇区擦除（省约 0.37 s）；
- 减小固件体积：擦除时间与占用扇区数成正比，少 4 个扇区就少约 0.2 s。

`runner` 里现有的 `--restore-unwritten` 是「保留未写入扇区」的语义，
它必然走逐扇区擦除，不能与 `--chip-erase` 同时达成。

### 3. J-Link-OB 的 USB 层开销

日志里 J-Link 的设备信息：

```
product_string: Some("J-Link"), speed: Some(Full), interfaces: [
  InterfaceInfo { interface_string: Some("CDC") },          // 串口
  InterfaceInfo { interface_string: Some("BULK interface") } // 调试
]
```

- **USB Full Speed（12 Mbps）**，不是 High Speed；
- 调试走 SEGGER 私有 BULK 协议，每条命令一次 USB 往返，
  日志中 2.2 s 内约 11 300 条 J-Link 传输 → **单次约 200 µs**。

CMSIS-DAP（DAPLink）在 probe-rs 里的默认时钟通常是 1~5 MHz，
且 CMSIS-DAP v2 走 WinUSB 批量传输、单次可传更多字节，
所以「J-Link-OB 比 DAPLink 慢」在原理上是合理的。

**注意**：现在手上只有 J-Link，无法在同固件、同参数下实测 DAPLink 做严格对比。
历史记录里 WCH-Link 的 `Finished in 1.44s` 对应的是更小的固件，
不能直接与本次 2.40 s 相比。

## 已经做的修改

`.cargo/config.toml` 的 runner 加了 `--speed 4000`：

```toml
runner = "probe-rs run --chip CW32L010x8 --speed 4000 --restore-unwritten"
```

这样 `cargo run --release --bin <name>` 直接用 4000 kHz，不必每次手写参数。

## 可选优化

| 场景 | 建议 |
| --- | --- |
| 日常开发（保留未写入数据） | `--speed 4000`，约 1.50 s（已生效） |
| 只关心最快烧录 | 加 `--chip-erase`，约 1.13 s（会擦整片） |
| 需要校验 | 加 `--verify`，+0.56 s |
| 只想烧不运行 | 用 `probe-rs download` 代替 `run`，省掉复位与 RTT 等待 |
| 追求极限 | 换 CMSIS-DAP v2 调试器（DAPLink），USB 高速 + 批量传输 |

## 复现命令

```bash
P=1366:1024:000023121301
ELF=target/thumbv6m-none-eabi/release/ex_uart_echo

# 默认（慢）
probe-rs download --chip CW32L010x8 --probe $P $ELF

# 推荐
probe-rs download --chip CW32L010x8 --probe $P --speed 4000 $ELF

# 最快
probe-rs download --chip CW32L010x8 --probe $P --speed 4000 --chip-erase $ELF

# 看详细时间线
probe-rs download --chip CW32L010x8 --probe $P --speed 4000 \
    --log-file target/jlink_dl.log $ELF
grep -E 'Selecting speed|erasing sector|Finished in' target/jlink_dl.log
```
