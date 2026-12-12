# GPS（NEO-6M）+ 内部 RTC 联合示例

固件：`examples/src/bin/ex_gps_rtc.rs`

同时读取 **GPS 的 UTC 时间 / 经纬度 / 地面速度** 和 **CW32 内部 RTC 的时间**，
每秒从调试串口输出一行 GPS、一行 RTC，便于直接对照两者是否一致。

## 依赖

`examples/Cargo.toml` 增加了两个 crates.io 依赖：

```toml
nmea = { version = "0.8.0", default-features = false, features = ["GGA", "RMC"] }
chrono = { version = "0.4", default-features = false }
```

`nmea` 0.8 原生 `no_std`，`parse_bytes()` 自带 NMEA 异或校验；只启用 `GGA`/`RMC`
两个 feature，其余语句解析代码不参与构建。`chrono` 提供完整的日期（含世纪与星期）。

**校验和、字段切分、`ddmm.mmmm` → 十进制度、`hhmmss` / `ddmmyy` → 日期时间、
速度单位、定位质量枚举全部由库完成**，不再手工解析。

## 接线

| 信号 | CW32 引脚 | 对端 | 说明 |
| --- | --- | --- | --- |
| GPS TX → MCU RX | **PB03** | NEO-6M TX | UART2_RX（AF1） |
| GPS RX ← MCU TX | **PB02** | NEO-6M RX | UART2_TX（AF1），本示例只读，可不接 |
| 调试 TX | **PA06** | J-Link CDC RX | UART1_TX，115200 8N1 |
| 调试 RX | **PA05** | J-Link CDC TX | UART1_RX |

- GPS：NEO-6M，出厂默认 **9600 8N1**，1 Hz 输出 GGA/GLL/GSA/GSV/RMC/VTG。
- 调试口在电脑上枚举为 **COM13**（J-Link 自带 CDC）。

## 时钟配置

| 项 | 值 |
| --- | --- |
| SYSCLK / HCLK / PCLK | **HSE 32 MHz** |
| RTC 时钟源 | **LSE 32.768 kHz** |

启动时先 `rcc.enable_lse()`（内部会等晶振稳定，32 kHz 起振需要几百毫秒），
再 `freeze(Config::hse_32mhz().enable_lse(true))`，保证 `Clocks` 快照里带有 LSE 频率。

RTC 上电先置为 `2000-01-01 00:00:00` 自由走时，等 GPS 校时。

## 输出格式

定位有效（`status=A`）时：

```text
GPS 2026-11-26 08:12:35Z A sats=09 q=1 spd=1.23km/h lat=30.274100N lon=120.155100E alt=12.3m
RTC 2026-11-26 08:12:35Z local=16:12:35 drift=+0s
```

| 字段 | 含义 |
| --- | --- |
| `A` / `V` | RMC 定位状态：A = 有效定位，V = 未定位 |
| `sats` | GGA 参与解算的卫星数 |
| `q` | GGA 定位质量：0 = 无定位，1 = GPS 单点，2 = 差分 |
| `spd` | 地面速度，节 × 1.852 换算成 km/h |
| `lat` / `lon` | 十进制度，6 位小数（≈0.1 m 分辨率）+ 半球字母 |
| `alt` | 海拔（GGA 字段 9，单位 m） |
| `local` | UTC+8（中国标准时间），跨日带 `+1d` |
| `drift` | RTC 与 GPS 的整秒偏差 |

未定位时（室内常见）：

```text
GPS 2026-11-25 16:51:41Z V sats=00 q=0 spd=-- lat=-- lon=-- alt=-- [no fix]
RTC 2000-01-01 00:00:00Z local=08:00:00 UNSYNCED
```

此时 GPS 时间通常仍然有效（由卫星钟给出），坐标为空，RTC 保持 `UNSYNCED`
并从 2000-01-01 自由走时。

## 校时策略

1. 只在 RMC `status = A`（有效定位）时才信任 GPS 时间并写入 RTC；
2. 首次必然校准，打印 `SYNC #n ... (initial lock)`；
3. 之后每次比较整秒偏差，**|drift| ≥ 2 s** 才重新校准，打印 `SYNC #n ... (drift +Ns)`；
   避免每秒重设 RTC 造成秒抖动；
4. 校准时 `stop()` → 写日期时间 → `start()`，写入的是 GPS 的 UTC。

RTC 硬件只有 **两位年份**。写入时直接落 GPS 的 `yy`；显示时与 GPS 用同一套约定：
`80..=99 → 19xx`，其余 `20xx`（所以 1994 能正确显示，而不是 2094）。

## 自检（不依赖卫星）

室内无法定位，固件启动时会先喂一份 u-blox 文档里的标准 NMEA 语句，
把 **解析 → 坐标换算 → 速度换算 → RTC 校准 → drift 计算 → 输出** 全链路跑一遍：

```text
SELF TEST: known-good NMEA (expect 1994-03-23 12:35:19Z, 48.117300N 11.516666E, 41.48km/h)
SYNC #1 RTC <- GPS 1994-03-23 12:35:19Z (initial lock)
GPS 1994-03-23 12:35:19Z A sats=08 q=1 spd=41.48km/h lat=48.117300N lon=11.516666E alt=545.4m
RTC 1994-03-23 12:35:19Z local=20:35:19 drift=+0s
SELF TEST: same fix +5s -> expect 'SYNC #2 ... (drift +5s)'
SYNC #2 RTC <- GPS 1994-03-23 12:35:24Z (drift +5s)
GPS 1994-03-23 12:35:24Z A sats=08 q=1 spd=41.48km/h lat=48.117300N lon=11.516666E alt=545.4m
RTC 1994-03-23 12:35:24Z local=20:35:24 drift=+0s
SELF TEST done, waiting for live GPS
```

对照原文校验：

- `4807.038,N` → **48.117300N**（`48 + 7.038/60 = 48.1173`）✓
- `01131.000,E` → **11.516666E**（`11 + 31/60 = 11.51667`）✓
- `022.4` 节 → **41.48 km/h**（`22.4 × 1.852`）✓
- `230394` → **1994-03-23**（两位年份世纪判断）✓
- `545.4,M` → **545.4m** ✓

自检结束会把 RTC 复位回 `2000-01-01 00:00:00`、清掉 `synced` 标记，
避免样例时间污染后续实时显示。真实定位到来后会重新 `SYNC`。

## 实测记录

上板（J-Link SWD + COM13，HSE 32 MHz + LSE 32.768 kHz）实际输出：

```text
GPS+RTC start: sys=32000000 pclk=32000000 lse_ok=true rtc_running=true
GPS 9600 on PB02/PB03, log 115200 on PA05/PA06
...（自检 8 行，见上）...
SELF TEST done, waiting for live GPS
GPS 2026-11-25 16:51:41Z V sats=00 q=0 spd=-- lat=-- lon=-- alt=-- [no fix]
RTC 2000-01-01 00:00:00Z local=08:00:00 UNSYNCED
GPS 2026-11-25 16:51:42Z V sats=00 q=0 spd=-- lat=-- lon=-- alt=-- [no fix]
RTC 2000-01-01 00:00:01Z local=08:00:01 UNSYNCED
...
```

观察点：

- `lse_ok=true`、`rtc_running=true`，RTC 秒值逐秒递增不跳秒，说明 LSE 走时正常；
- GPS 时间（UTC）逐秒递增，与 RTC 秒同步推进，说明两条时间链路都在跑；
- 室内 `sats=00`、`q=0`、`status=V` 属正常，需要把天线放到窗外/室外。

## 实现要点

1. **库负责**：`nmea::parse_bytes()` 验校验和并解析；`GgaData` / `RmcData` 直接给出
   `Option<f64>` 的十进制度、`chrono::NaiveTime` / `NaiveDate`、`Option<f32>` 的速度与海拔。
2. **本地只剩**：UART2 按 `\n` 切行、RTC 寄存器 BCD 读写、输出字符串格式化。
3. **定点输出**：`core::fmt` 的浮点 `Display` 在 Cortex-M0+ 上很占 Flash，
   速度先乘 185.2 转整数（km/h × 100）、海拔乘 10 转整数后再格式化；
   坐标拿到度数后拆成 `deg` 和 `frac` 两个整数输出。
4. **BCD 转换**：RTC 的 `Time` / `Date` 字段是 BCD（`dec2bcd` / `bcd2dec`）。
5. **星期**：`NaiveDate::weekday()` 直接给出星期，映射到 RTC 的 `week`（0 = 周日）。
6. **跨日 drift**：两个当日秒数相减后归一到 ±12 小时，避免 23:59→00:00 时算出 ±86400。
7. **`local` 时间**：UTC 小时 +8 后对 24 取模，跨日打 `+1d` 标记（只提示不累加日期）。

## 体积

`release` 构建实测：`text 54324 B`、`bss 1092 B`，约 **53 KiB Flash**，
在 64 KiB 的 CW32L010 上还剩约 9 KiB。相比手搓解析版体积增加，换来的是
校验和、坐标、日期、星期都由成熟库处理。若需要进一步压缩，可换用更轻量的
`rustedbytes-nmea`，但那需要自行做坐标与日期换算。

## 限制与注意事项

- **RTC 年份是两位**：硬件寄存器只有 `year[7:0]` 的 BCD，满 100 年回绕，属于芯片限制。
- **LSE 起振时间**：32.768 kHz 晶振冷启动需要几百毫秒，`enable_lse()` 内部用长等待
  （`wait_slow`）。若换成 `wait()` 的短循环会误报失败，导致 RTC 时钟源无效。
- **GPS 未定位时不要校时**：`status=V` 时 GPS 时间虽然通常正确，但固件保守地不采用，
  避免把错误时间写进 RTC。
- **串口输出会短暂阻塞**：每行 100 字节左右，115200 下约 9 ms，期间 UART2 的 FIFO
  可能丢几个字节，最多影响那一秒的一条语句（校验失败即丢弃），不影响 1 Hz 汇总。
- 需要 GPS 双向通信（改波特率、提高更新率、读 UBX 原始观测量）时，要把 **PB02**
  接到 GPS 的 RX，用 `Serial<Uart2>::write_byte()` 发 UBX 帧（`0xB5 0x62` 开头）。
