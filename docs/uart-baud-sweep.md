# UART 全波特率验证（HSE 32 MHz + LSE 32.768 kHz）

硬件：CW32L010x8，**J-Link**（SWD 含硬件 RST）+ **J-Link CDC 串口**（COM13）接 PA05/PA06。
`SYSCLK = HSE 32 MHz`，`LSE = 32.768 kHz` 常振。

## 结论

| 分组 | 通过 | 未通过 | 原因 |
| --- | --- | --- | --- |
| PCLK 作 UCLK（16 倍过采样） | **17/20** | 1200 / 2400 / 4800 | J-Link CDC 不支持 < 9600 |
| LSE 作 UCLK（专用过采样） | **1/3** | 2400 / 4800 | 同上（专用模式只支持 2400/4800/9600） |

**通过档位全部零错误**（每档 2 轮 × 128 字节，逐字节比对）：9600 / 14400 / 19200 / 28800 /
38400 / 57600 / 76800 / 115200 / 128000 / 230400 / 256000 / 460800 / 500000 / 921600 /
1000000 / 1500000 / 2000000，以及 LSE 的 9600。

**所有档位的 BRRI 都与理论值一致**（含未通过档），说明 CW32 的波特率发生器计算正确，
失败纯粹是 J-Link CDC 桥接的速率范围限制。

## 逐档结果

| 波特率 | UCLK | BRRI 实测 | 理论值 | 结果 |
| --- | --- | --- | --- | --- |
| 1200 | PCLK | 1666 | 1667 | 桥接不支持 |
| 2400 | PCLK | 833 | 833 | 桥接不支持 |
| 4800 | PCLK | 416 | 417 | 桥接不支持 |
| 9600 | PCLK | 208 | 208 | **PASS** |
| 14400 | PCLK | 138 | 139 | **PASS** |
| 19200 | PCLK | 104 | 104 | **PASS** |
| 28800 | PCLK | 69 | 69 | **PASS** |
| 38400 | PCLK | 52 | 52 | **PASS** |
| 57600 | PCLK | 34 | 35 | **PASS** |
| 76800 | PCLK | 26 | 26 | **PASS** |
| 115200 | PCLK | 17 | 17 | **PASS** |
| 128000 | PCLK | 15 | 16 | **PASS** |
| 230400 | PCLK | 8 | 9 | **PASS** |
| 256000 | PCLK | 7 | 8 | **PASS** |
| 460800 | PCLK | 4 | 4 | **PASS** |
| 500000 | PCLK | 4 | 4 | **PASS** |
| 921600 | PCLK | 2 | 2 | **PASS** |
| 1000000 | PCLK | 2 | 2 | **PASS** |
| 1500000 | PCLK | 1 | 1 | **PASS** |
| 2000000 | PCLK | 1 | 1 | **PASS** |
| 2400 | LSE | 3495 | 3495 | 桥接不支持 |
| 4800 | LSE | 1748 | 1748 | 桥接不支持 |
| 9600 | LSE | 874 | 874 | **PASS** |

理论值公式：

- PCLK 16 倍过采样：`BRRI = 32_000_000 / (16 × baud)`
- LSE 专用过采样：`BRRI = 32_768 × 256 / baud`

表中个别档位的 ±1 差异来自整数除法截断（例如 1200 档 `32e6/19200 = 1666.67 → 1666`，
实际波特率 1200.5 bps，误差 +0.04%），属于正常量化，不影响通信。

## 寄存器核对

```
# PCLK 模式
ECHO baud=115200 uclk=pclk sys=32000000 pclk=32000000 hse=32000000 lse=0 lsi=0
UART1 CR1=0x00000003 BRRI=17 CR0=0x00000001

# LSE 专用过采样模式
ECHO baud=9600 uclk=lse sys=32000000 pclk=32000000 hse=32000000 lse=32768
UART1 CR1=0x00002603 BRRI=874 CR0=0x00000001
```

- `CR0 = 0x1`：`SYSCLK[2:0] = 1` → 系统时钟就是 HSE 32 MHz；
- PCLK 模式 `CR1 = 0x0003`：`SOURCE[13:12]=0`（PCLK）、`OVER[10:9]=0`（16 倍）；
- LSE 模式 `CR1 = 0x2603`：`SOURCE[13:12]=2`（LSE）、`OVER[10:9]=3`（专用过采样）；
- `lse=32768` 且 `LSESTABLE=1`，证明 LSE 真实起振并作为 UCLK 生效。

## 测试方法（`validator/uart_baud_sweep.py`）

每个档位：

1. `probe-rs run --chip CW32L010x8 --probe 1366:1024:000023121301` 烧录 `target/echo_bins/echo_<baud>`；
2. 打开 `COM13` 并以同波特率打开；
3. **warmup**：反复发 `0x55 0x55 0x55 0x55` 直到收到正确回显（最多 4 秒）；
4. 两轮 128 字节块，逐字节比对回显；
5. 从 RTT 抓 `BRRI` 与 `sys` 做核对。

### 两个必须处理的桥接特性

1. **首字节丢失**：J-Link CDC 刚打开或刚切换波特率时，第一个字节会被吞掉。
   早期版本只把「发 8 字节空数据」当 warmup、不校验内容，导致整块数据错位、
   所有档位误判为 FAIL。改成「发 0x55 并校验回显，失败重试」后全部转为 PASS。

2. **LSE 起振需要时间**：`freeze()` 里 `wait_slow` 最多等约 1.5 秒，
   冷启动偶发不足，表现为 `lse_ok=false`、UART 的 UCLK=0、通信全错。
   测试脚本对 LSE 档等待 5 秒后再 warmup，连续三次复测均通过。

## 编译与复现

```bash
# 批量生成各档二进制（必须 touch 源文件，option_env! 不参与 cargo 指纹）
$env:CARGO_NET_OFFLINE='true'
foreach ($b in 1200,2400,4800,9600,14400,19200,28800,38400,57600,76800,
               115200,128000,230400,256000,460800,500000,921600,
               1000000,1500000,2000000) {
  $env:ECHO_BAUD = "$b"
  (Get-Item examples\src\bin\ex_uart_echo.rs).LastWriteTime = Get-Date
  cargo build -p cw32l010-examples --bin ex_uart_echo --release
  Copy-Item target\thumbv6m-none-eabi\release\ex_uart_echo "target\echo_bins\echo_$b" -Force
}
# LSE 专用过采样三档
$env:ECHO_UCLK='lse'
foreach ($b in 2400,4800,9600) { ... 同上，输出到 echo_lse_<baud> }

# 跑全量
python3 validator/uart_baud_sweep.py
```

结果日志：`validator/logs/uart_baud_sweep.txt`。

## 备注

- `option_env!` 的取值不参与 cargo 的增量指纹，**必须 touch 源文件**才会重新编译，
  否则二进制里仍是上一档的波特率。
- Git Bash 后台调用 `cargo build` 在本机会卡住（疑似 MSYS 进程/锁问题），
  改用 PowerShell 直调即可，单档增量编译约 1.5 秒。
- J-Link CDC 不支持 < 9600 的波特率，因此 1200/2400/4800 与 LSE 的 2400/4800
  无法用这套桥接验证。若要覆盖这些档位，需要换用支持低速的 USB-TTL
  （如 CP2102/CH340）或直接用示波器/逻辑分析仪测位宽。
