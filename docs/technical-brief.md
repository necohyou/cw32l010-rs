# CW32L010 Rust HAL 移植技术简报

**资料基准**：C 库 `docs/extracted/CW32L010_StandardPeripheralLib_V1.0.9/Libraries/{inc,src}/`（下称 `xxx.h`/`xxx.c`）；手册 `docs/extracted/usermanual.txt`（Rev1.2，下称 UM）、`datasheet.txt`（Rev1.3，下称 DS）；`docs/register-map.md`（下称 SVD）。**冲突一律以 C 库为准**，见 §0.2。

---

## 0. 全局约定

### 0.1 KEY 与位操作语义

- **所有带 `KEY[31:16]` 域的 SYSCTRL 寄存器，每次写入都必须带 `0x5A5A0000`**：`SYSCTRL_KEY = 0x5A5A0000U`（`sysctrl.h:47`）、`SYSCTRL_KEY_MASK=0xFFFF0000U`（:48）。适用寄存器：`CR0、CR1、CR2、IER、AHBEN、APBEN1、APBEN2`（SVD:240/241/242/243/251/252/253）。手册反复确认（UM:1981/1986/2003/2010/2019/2039/2046）。
- **无 KEY**：`ISR/ICR/HSI/HSE/LSI/LSE/DEBUG/AHBRST/APBRST1/APBRST2/RESETFLAG/MCO`（SVD:244-258）。`ICR` 也是写 0 清标志。
- FLASH 另有一套：`FLASH_KEY=0x5A5A`（`flash.h:46`），写 `FLASH.CR1/CR2/PAGELOCK` 用 `0x5A5A0000 | value`（`flash.c:56`）。
- `REGBITS_MODIFY(Reg,Mask,Value) = Reg = (Reg & ~Mask) | Value`（`base_types.h:114`）——**Value 不做掩码**，这一条直接导致 §0.2 的 UART SYNC bug。
- `bv(n)=1u<<n`（`base_types.h:76`）。

```rust
// 照抄模板：任何 SYSCTRL 带 KEY 寄存器（svd2pac 生成 API）
const SYSCTRL_KEY: u16 = 0x5A5A;
unsafe {
    sysctrl
        .ahben()
        .modify(|r| r.key().set(SYSCTRL_KEY).gpioa().set(true));
}
// 等价 C 库写法： (*AHBEN) |= 0x5A5A0000 | bv4   （REGBITS_SET, sysctrl.h:352）
```

### 0.2 冲突/陷阱清单（以 C 库为准，务必写进 HAL 注释）

| # | 事项 | 手册 | C 库（采纳） | 说明 |
|---|---|---|---|---|
| 1 | `RCC_HSI_*` 宏 | 章节名"复位和时钟（RCC）" | **不存在**。V1.0.9 全部为 `SYSCTRL_HSIOSC_DIV1`~`DIV16`（`sysctrl.h:138-153`），仅残留 `RCC_HSE_FLT_CLOSE/OPEN`（`sysctrl.h:444-445`） | 时钟外设在库中叫 `SYSCTRL`，非 `RCC` |
| 2 | FLASH 等待寄存器 | 切时钟配 `FLASH_CR2.WAIT`（UM:1924/1943），又注 `SYSCTRL_CR2.FLASHWAIT` 与其"功能相同"（UM:2241） | 两者都实现：`FLASH_SetLatency()` 写 `FLASH.CR2`（`flash.c:56`）；`SYSCTRL_FLASHWAIT_24M/48M` 写 `SYSCTRL.CR2`（`sysctrl.h:111-112`）；`SYSCTRL_HSI_Enable(DIV1)` 内部自动 `REGBITS_SET(CR2,0x5A5A0000|bv4)`（`sysctrl.c:288`） | 数值一致 **0=≤24MHz / 1=24~48MHz**；库宏名 `FLASH_Latency_1/_2` 与手册"0/1 个等待周期"口径不同；RCC 示例 `main.c:108` 注释写反（"小于24M需FlashWait=1"却用 `FLASH_Latency_1=0`），**以数值为准** |
| 3 | `UART_Clock_Enable` | SYNC=`CR1[14]`=1 进同步（UM:13908） | `UART_Clock_Enable=0x0040`（`uart.h:172`），而 `UARTx_CR1_SYNC_Pos=14`（`cw32l010.h:4963`，掩码 0x4000）；`UART_ClockInit()`（`uart.c:250`）用 `REGBITS_MODIFY` 不掩码 Value → **SYNC 恒为 0，且误置 CHLEN[6]=1** | **库 bug**。Rust 里直接 `CR1 |= 1<<14` 置 SYNC，禁用该宏 |
| 4 | AFR 数值表 | DS:940-957 复用功能表**压缩跳过未用 AFR 值**（如 PA02 只列 6 项，实际缺 AFR=2） | 以 `gpio.h:326-470` 的 `PAxx_AFx_YYY()` / `PBxx_AFx_YYY()` 宏数值为准 | 见 §2.4 完整表 |
| 5 | SWD 引脚注释 | DS:923-924：PA07=SWDIO、PA08=SWCLK | `gpio.c:222` 函数注释误写"PA13/SWDIO PA14/SWCLK"（STM32 残留），**函数体正确**（操作 `SYSCTRL_CR2.SWDIO`） | 实际为 PA07/PA08 |
| 6 | HSE 频率 | 4~32MHz 外部晶振（`sysctrl.c:386`） | `HSE_VALUE=16000000`（`sysctrl.h:42`）被 `SYSCTRL_GetHClkFreq()` 硬编码返回（`sysctrl.c:222`），**不读 `SYSCTRL_HSE_Enable(FreqIn)` 的实参** | HAL 必须把 HSE 频率做成可配置常量，否则非 16MHz 晶振下所有 pclk 计算错误 |
| 7 | GPIO 下拉 | — | `gpio.h` 只有 `PUR` 宏，无 `PDR`；`gpio.c:120` 的 PDR 清除被注释；SVD 中仅 **GPIOB 有 PDR@0xC**，GPIOA 无 | 库未封装下拉；Rust 可对 GPIOB 直接写 `PDR`，GPIOA 不可用 |

---

## 1. 时钟（SYSCTRL）

### 1.1 频率常量与 SYSCLK 编码

`sysctrl.h:41-45`：`HSIOSC_VALUE=48000000`、`HSE_VALUE=16000000`、`LSI_VALUE=32800`、`LSE_VALUE=32768`。UM:1641 确认 HSIOSC 固定 48MHz（校准值地址 `0x001007C0`，`system_cw32l010.c:51`）。

`CR0.SYSCLK[2:0]`（`sysctrl.h:77-80`，UM:2109-2112）：

| 值 | 源 | 值 | 源 |
|---|---|---|---|
| `000`=0 | HSI `SYSCTRL_SYSCLKSRC_HSI` | `001`=1 | HSE `..._HSE` |
| `011`=3 | LSI `..._LSI` | `100`=4 | LSE `..._LSE` |

`010/101/110/111` 非法（`IS_SYSCTRL_SYSCLKSRC`）。

`CR0` 复位值 `0x00000000`（UM:2087）→ 默认 SYSCLK=HSI、HCLKPRS=0、PCLKPRS=0。

### 1.2 分频编码

`HCLKPRS[7:5]`（`sysctrl.h:51-58`，UM:2091-2100）：编码 `n` → `÷2^n`，即 `0=÷1,1=÷2,2=÷4,3=÷8,4=÷16,5=÷32,6=÷64,7=÷128`（`SYSCTRL_HCLK_DIV1`~`DIV128`）。

`PCLKPRS[4:3]`（`sysctrl.h:68-71`，UM:2101-2106）：`0=÷1,1=÷2,2=÷4,3=÷8`（`SYSCTRL_PCLK_DIV1`~`DIV8`）。

**HSI DIV**（`SYSCTRL_HSI.DIV[14:11]`，`cw32l010.h:5573`，UM:2275-2292）：宏 `SYSCTRL_HSIOSC_DIVn = n<<11`（n=1..15），`SYSCTRL_HSIOSC_DIV16 = 0`（`sysctrl.h:138-153`）。分频表 `hsiprs_tbl[16]={16,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15}`（`sysctrl.c:38`），即 **字段值 0→÷16，字段值 n→÷n**。**复位默认 `1100b`=12 → HSI = 48/12 = 4MHz**（UM:2289）。注意改 DIV 时必须保持 TRIM[10:0] 不变（UM:1971；`sysctrl.c:292` 用 `HSI = HSIDiv | TRIM` 整体重写）。

HSE 检测计数：`SYSCTRL_HSE.DETCNT[18:8] = 8000000000/FreqIn`（`sysctrl.c:419`），对应 `SYSCTRL_HSE_DETCNT_16M=500<<8`（`sysctrl.h:197`）。

### 1.3 频率计算（`SYSCTRL_GetHClkFreq` / `GetPClkFreq`，`sysctrl.c:206-254`）

```
sysclk_base = match SYSCLK { 0 => 48_000_000 / hsiprs_tbl[DIV],
                             1 => HSE_VALUE(16e6), 3 => 32800, 4 => 32768, _ => 48e6/hsiprs_tbl[DIV] }
hclk = sysclk_base >> HCLKPRS          // ÷ 2^HCLKPRS
pclk = hclk        >> PCLKPRS          // ÷ 2^PCLKPRS
```
`>>` 是整数右移，无四舍五入。默认复位态：`sysclk=hclk=pclk=4_000_000`。

### 1.4 FLASHWAIT 与频率

- `SYSCTRL.CR2.FLASHWAIT[6:4]`：`SYSCTRL_FLASHWAIT_24M=0x00`（≤24MHz，1 个 HCLK 周期）、`SYSCTRL_FLASHWAIT_48M=1<<4`（24~48MHz，2 个 HCLK 周期）（`sysctrl.h:111-112`，UM:2237-2240）。
- `FLASH.CR2.WAIT[2:0]`：`FLASH_Latency_1=0`（≤24MHz）、`FLASH_Latency_2=1`（>24MHz）（`flash.h:72-73`），写前须先开 FLASH 配置时钟 `AHBEN.FLASH`(bv1)（`flash.c:55`，UM:3383；RCC 示例 `main.c:83`）。
- 二者功能相同（UM:2241），**建议切频前后都写**；`SYSCTRL_HSI_Enable(DIV1)` 内部已自动写 `CR2 |= bv4`（`sysctrl.c:288`）。VDD<1.8V 时 HCLK 上限 24MHz（DS:1203）。

### 1.5 SystemInit 默认（`system_cw32l010.c`）

`SystemCoreClock=4000000` 硬编码（:28，`SystemCoreClockUpdate` 同样硬编码 :30-33）；`SystemInit` 只做两件事：从 `0x001007C0` 加载 `HSI.TRIM`、从 `0x001007C2` 加载 `LSI.TRIM`（:51-52），**不切时钟、不改 CR0**。即保持复位默认 HSI/12=4MHz、HCLK/PCLK ÷1。

### 1.6 标准切换流程

UM:1933-1944 八步：① HSE/LSE 配引脚（晶体→ANALOG=1；时钟输入→数字输入）② 配振荡参数（DRIVER/WAITCYCLE）③ `CR1.xxxEN=1`（带 KEY）④ **按新旧时钟中较高频率先配 FLASH 等待** ⑤ 等 `xxxSTABLE=1` ⑥ `CR0.SYSCLK=新值`（带 KEY）⑦ 按新频率重配 FLASH 等待 ⑧ 关闭旧时钟。

C 库封装：`SYSCTRL_HSI_Enable/LSI_Enable/HSE_Enable/LSE_Enable`（内含等待稳定与 TRIM 加载）→ `FLASH_SetLatency(...)` → `SYSCTRL_SysClk_Switch(NewClk)`（先查 `ISR.HSIRDY/HSISTABLE/HSESTABLE/...`，再写 CR0，最后 `SYSCTRL_SystemCoreClockUpdate(GetHClkFreq())`，`sysctrl.c:517-555`）→ `SYSCTRL_xxx_Disable()`。RCC 实例见 `Examples/RCC/rcc_hsi_hse/USER/src/main.c:80-135`。HSE/LSE 使能会同时置 `CLKCCS`+`HSECCS/LSECCS`（时钟失效自动切换，`sysctrl.c:425/481`）。HSI 变频不需等稳定（UM:1965-1972）。

---

## 2. GPIO

### 2.1 寄存器语义（`gpio.h` / `gpio.c`，SVD:86-120）

- **`DIR`：0=输出，1=输入**（`PA00_DIR_OUTPUT()=DIR.PIN0=0`、`PA00_DIR_INPUT()=1`，`gpio.h:135-136`）——**与 STM32 相反**。`GPIO_Init` 输入时 `REGBITS_SET(DIR)`、输出时 `REGBITS_CLR(DIR)`（`gpio.c:66/90`）。
- **`ANALOG`：1=模拟，0=数字**（`gpio.h:99-132`）。GPIO 模式 `GPIO_MODE_ANALOG=0x00` 时置位 ANALOG（`gpio.c:56-59`）。
- **`OPENDRAIN`：0=推挽，1=开漏**（`PA00_PUSHPULL_ENABLE()=0`、`PA00_OPENDRAIN_ENABLE()=1`，`gpio.h:172-173`）。
- **`PUR`：1=上拉**（`gpio.h:209-241`）；仅 `GPIO_MODE_INPUT_PULLUP=0x11` 时置位（`gpio.c:70-72`）。下拉见 §0.2#7。
- **模式/中断编码**（`gpio.h:51-60`）：`ANALOG=0x00, INPUT=0x10, INPUT_PULLUP=0x11, OUTPUT_PP=0x20, OUTPUT_OD=0x21`；`IT_NONE=0x80, RISING=0x81, FALLING=0x82`（映射到 `RISEIE/FALLIE`）。
- **时钟使能**：`AHBEN.GPIOA=bv4`、`GPIOB=bv5`（`CRC=bv2, FLASH=bv1`，`sysctrl.h:345-348`）；`__SYSCTRL_GPIOA_CLK_ENABLE()` = `REGBITS_SET(AHBEN, 0x5A5A0000|bv4)`（`sysctrl.h:352`）。`GPIO_Init` 内部已自动开时钟（`gpio.c:43-54`）。

### 2.2 输出/输入数据寄存器

| 寄存器 | 用法 | 来源 |
|---|---|---|
| `BSRR` | 低半字 `BSSn`(bit n) 写1置高；高半字 `BRRn`(bit 16+n) 写1置低（SVD:101） | `PA00_SETHIGH()=BSRR=bv0`，`gpio.h:267` |
| `BRR` | 独立寄存器，写 `(1<<n)` 置低 | `PA00_SETLOW()=BRR=bv0`，`gpio.h:268` |
| `TOG` | 写 `(1<<n)` 翻转 | `gpio.h:305` |
| `ODR` | 整端口输出值读写 | `GPIO_Write()`，`gpio.c:184` |
| `IDR` | 输入电平 | `PA00_GETVALUE()=!!(IDR&bv0)`，`gpio.h:245` |

### 2.3 AFR 复用功能编码（`gpio.h:326-470`，每个引脚 3 位、值 0~7）

`AFRL` 中 `AFRn` 位于 bit `4n+2..4n`（SVD:91/109）；PA08 用 `AFRH.AFR8[2:0]`（SVD:90）。**AFR=0 恒为 GPIO**。

**UART1/2（AFR=1 为主）**
- UART1 TX：PA01、PA06、PA08(AFRH)、PB01（均 AFR=1）；UART1 RX：PA00、PA05、PA07、PB00（AFR=1）
- UART2 TX：PA03、PB02、PB04、PB05（AFR=1）；UART2 RX：PA04、PB03、PB06（AFR=1）
- UART1 CTS=PB02(AFR2)、RTS=PB03(AFR2)；UART2 CTS=PB00(AFR2)、RTS=PB01(AFR2)

**SPI1（全部 AFR=3）**
- SCK：PA00、PA05、PB00｜NCS：PA01、PA02、PB01
- MISO：PA03、PA07、PB02、PB05｜MOSI：PA04、PA06、PB03、PB06

**I2C1（注意两种编码）**
- SDA：PA00/PA07 = **AFR2**，PA05/PB00/PB05 = **AFR4**
- SCL：PA01/PA08 = **AFR2**，PA06/PB01/PB06 = **AFR4**

其余常用：`PCLKOUT`=PA02 AFR1；`MCOOUT`=PA04/PB03 AFR4、PA08 AFR3；`HEXEN`=PA05 AFR5；`ADCSAM`=PB01 AFR5、PB04 AFR3；`NRST` 见 §8。

### 2.4 复位默认状态

上电后 **PA07(SWDIO)/PA08(SWCLK) 为 SWD 功能且内部上拉接通**；**其他端口为模拟高阻输入**（ANALOG=1、DIR=1、PUR=0）（DS:937 注1、UM:4051；与 `GPIO_DeInit` `gpio.c:117-123` 一致）。`SYSCTRL_CR2.SWDIO[1]`：`SYSCTRL_SWDIOEN=0`→SWD 使能，`SYSCTRL_SWDIODIS=bv1`→PA07/08 转 GPIO（`sysctrl.h:126-127`，`gpio.c:211-225`）；`RSTIO[0]`：`SYSCTRL_RSTIOEN=0`→PB07=NRST，`SYSCTRL_RSTIODIS=bv0`→PB07 作 GPIO（**仅输入**，`gpio.c:231-243`，UM:2262-2266）。

---

## 3. UART（UART1@0x40000C00 / UART2@0x40001000）

### 3.1 波特率（`uart.h:38-43`、`uart.c:188-215`、UM:13985-14009）

`UCLK` 由 `CR1.SOURCE` 选：PCLK / LSE / LSI；`UART_UclkFreq` 由调用者填对应频率。

| OVER | 宏值(bits10:9) | 公式 | BRRI/BRRF 算法（`uart.c`） |
|---|---|---|---|
| 16× | `UART_Over_16=0x0000` | `Baud=UCLK/(16*BRRI+BRRF)` | `t=UCLK/(16*Baud); BRRI=(u16)t; BRRF=(u16)((t-BRRI)*16+0.5)` |
| 8× | `UART_Over_8=0x0200` | `Baud=UCLK/(8*BRRI)` | `BRRI=round(UCLK/(8*Baud))`，BRRF 不用 |
| 4× | `UART_Over_4=0x0400` | `Baud=UCLK/(4*BRRI)` | `BRRI=round(UCLK/(4*Baud))` |
| 专用 | `UART_Over_sp=0x0600` | `Baud=(256*UCLK)/BRRI` | `BRRI=round(UCLK*256/Baud)`，仅 LSE/LSI @2400/4800/9600 |

`BRRI[15:0]`（1~65535）、`BRRF[3:0]`（0~15）。校验示例：UCLK=24MHz/9600 → `BRRI=156, BRRF=4`（UM:13991-13993）。

### 3.2 CR1 字段（SVD:186；位位置 `cw32l010.h:4963-4975`）

| 位 | 字段 | 编码（`uart.h`） |
|---|---|---|
| 14 | `SYNC` | 0=异步全双工，1=同步半双工主机（UM:13908）。**值 `1<<14=0x4000`；库的 `UART_Clock_Enable=0x0040` 是错的**（§0.2#3） |
| 13:12 | `SOURCE` | `UART_Source_PCLK=0x0000`、`_LSE=0x2000`、`_LSI=0x3000` |
| 11 | `SIGNAL` | 1=单线半双工（`UART_HalfDuplexCmd`，`uart.c:513`） |
| 10:9 | `OVER` | 见上表 |
| 8 | `START` | `UART_StartBit_FE=0`（RXD 下降沿）、`_LL=0x0100`（低电平） |
| 7 | `MSBF` | `1<<7=0x0080` = MSB 在前；库无宏，复位 0=LSB 在前（UM:13962） |
| 6 | `CHLEN` | 0=8 位，1=9 位；**`UART_Init` 自动：有校验→1，无校验→0**（`uart.c:178-185`，UM:13970-13973） |
| 5:4 | `STOP` | `StopBits_1=0x0000`、`_1_5=0x0010`、`_2=0x0020` |
| 3 / 2 | `PARITYEN`/`PARITY` | `Parity_No=0`、`_User=0x0004`、`_Even=0x0008`、`_Odd=0x000C`（UM:13964） |
| 1 / 0 | `RXEN`/`TXEN` | `UART_Mode_Rx=0x0002`、`_Tx=0x0001` |

流控在 **CR2**（不是 CR1）：`UART_HardwareFlowControl_None=0, _CTS=0x0004, _RTS=0x0008, _RTS_CTS=0x000C`，`UART_Init` 用 `REGBITS_MODIFY(CR2, RTSEN|CTSEN, ...)`（`uart.c:173-176`）。

### 3.3 初始化流程与状态位

`UART_Init`（`uart.c:131-216`）：① 开 `APBEN1.UART1=bv3`/`UART2=bv4`（带 KEY，`uart.c:151/154`）→ ② 组装 `CR1`（SOURCE/OVER/START/STOP/PARITY/MODE，**掩码不含 SYNC/MSBF/CHLEN**，这些保持复位值）→ ③ `CR2` 流控 → ④ `CHLEN` → ⑤ BRRI/BRRF。GPIO 需另配 AFR（§2.3）。手册查询式流程 UM:14575-14592（发送）/14600-14615（接收）。

`ISR`（SVD:198，`uart.h:242-257`）：`TXE[0]=0x0001`（发送缓冲空）、`TC[1]=0x0002`（发送完成）、`RC[2]=0x0004`（接收完成）、`TXBUSY[14]=0x4000`，另有 FE/PE/NE/ORE 等。`ICR` 写 0 清 RC/TC 等（**不含 TXE**）。数据：`TDR[8:0]` 写（`UART_SendData_8bit`）、`RDR[8:0]` 读（`UART_ReceiveData_8bit`）；TDR 另含 `IDLE[9]/BREAK[10]`。

---

## 4. SPI（SPI@0x40000800）

`CR1`（SVD:230）字段与 `spi.h` 宏（`SPI_Init` 一次 `REGBITS_MODIFY` 组装，`spi.c:94-104`）：

| 字段 | 位 | 编码 |
|---|---|---|
| `MODE` | 17:16 | `SPI_Direction_2Lines_FullDuplex=0`, `1Line_TxOnly=0x00010000`, `1Line_RxOnly=0x00020000`, `1Lines_HalfDuplex=0x00030000` |
| `WIDTH` | 11:8 | `SPI_DataSize_4b=0x0300` … `_16b=0x0F00`：**字段值 3~15，位宽 = WIDTH+1**（UM:15379） |
| `LSBF` | 7 | `SPI_FirstBit_MSB=0`, `_LSB=0x0080` |
| `BR` | 6:4 | `Prescaler_2=0x0000,_4=0x0010,_8=0x0020,_16=0x0030,_32=0x0040,_64=0x0050,_128=0x0060,_256=0x0070` → **`fSCK = PCLK / 2^(BR+1)`**，BR 值 0~7（UM:15389-15390） |
| `CPOL` | 3 | `_Low=0`, `_High=0x0008` |
| `CPHA` | 2 | `_1Edge=0`, `_2Edge=0x0004`（UM:15401-15406 四种模式） |
| `SSM` | 1 | `SPI_NSS_Hard=0`, `_Soft=0x0002` |
| `MSTR` | 0 | `SPI_Mode_Slave=0`, `_Master=0x0001` |
| `SMP` | 20 | `SPI_Speed_Low=0`, `_High=0x00100000` |

`CR2.EN[0]` 由 `SPI_Cmd()` 置位（`spi.c:149`）——**`SPI_Init` 不使能 SPI、也不开 APBEN1.SPI 时钟**，需调用者先 `__SYSCTRL_SPI_CLK_ENABLE()`（`sysctrl.h:375`，APBEN1.SPI=bv2）。`ISR`（SVD:235）：`TXE[0]=0x0001`、`RXNE[1]=0x0002`、`BUSY[8]=0x0100`（`spi.h:240-249`）。`DR[15:0]`（SVD:237），实际有效位宽由 WIDTH 决定，`SPI_SendData/ReceiveData` 直接读写 DR（`spi.c:51-71`）。初始化顺序模板见 UM:15829-15832。

---

## 5. I2C（I2C1@0x40005800）

### 5.1 波特率（`i2c.c:52-57/281-317`，UM:17377）

```
fSCL = PCLK / 8 / (BRR + 1)
BRR  = (PCLK >> 3) / fSCL − 1        // BRR>0，上限 0xFF
```
`BRREN.EN[0]=1` 使能波特率计数器（`i2c.c:311`）；`BRR[7:0]`。`I2C_Master_Init` 自动算 BRR：`BRR≤9 → CR.FLT=1`（简单滤波），`>9 → FLT=0`（`i2c.c:302-309`）。

### 5.2 CR（SVD:150，`cw32l010.h:4748-4750`）

`EN[6]`（模块使能，`I2C_Cmd`）、`STA[5]`（**置 START 需先写 0 再写 1**，`i2c.c:72-73`）、`STO[4]`（`I2C_GenerateSTOP`：`STA=0; STO=1`，`i2c.c:94-95`）、`SI[3]`（中断标志，硬件置 1，**软件写 0 清**，`I2C_ClearIrq`/`I2C_GetIrq` 用 `CR & bv3`，`i2c.c:246/258`）、`AA[2]`（应答）、`FLT[0]`、`SDAINSRC[13:11]`/`SCLINSRC[10:8]`（`I2C_SDA_SRC_GPIO=0`、`_VC1_OUT=1<<Pos`、`_VC2_OUT=2<<Pos`，`i2c.h:97-103`）。从机地址 `ADDR0/1/2[7:1]` 存 **7 位地址右移 1 位**（`i2c.c:160`），`ADDR0.GC[0]` 广播响应。

### 5.3 STAT 状态码与主机流程（`i2c.c:441-578`，26 种状态）

| 码 | 主机发送 | 码 | 主机接收 |
|---|---|---|---|
| `0x08` | START 已发送 → 发 SLA+W | `0x08/0x10` | START/重复START → 发 SLA+R |
| `0x10` | 重复 START 已发送 → 发 SLA+W | `0x40` | SLA+R 已 ACK → 置 AA（末字节前 AA=0） |
| `0x18` | SLA+W 已 ACK → 发数据 | `0x50` | 收到 1 字节、已 ACK → 读 DR |
| `0x28` | 数据已 ACK → 发下一字节/STOP | `0x58` | 收到字节、已 NACK → 读 DR + STOP |
| `0x20` | SLA+W NACK → STOP+错误 | `0x48` | SLA+R NACK → STOP+错误 |
| `0x30` | 数据 NACK | `0x38` | 仲裁丢失 |
| `0x38` | 仲裁丢失 | | |

从机常用：`0x60/0x68/0x70/0x78`(SLA+W 寻址)、`0x80/0x90`(收数据 ACK)、`0x88/0x98`(NACK)、`0xA0`(STOP/重复START)、`0xA8/0xB0/0xB8`(SLA+R 发数据)、`0xC0/0xC8`。

标准流程：开 `APBEN2.I2C=bv6`（`__SYSCTRL_I2C_CLK_ENABLE()`，`sysctrl.h:397`；**`I2C_Master_Init` 不代开时钟**）→ `I2C_Master_Init` → `I2C_Cmd(ENABLE)` → `I2C_ClearIrq` → `I2C_GenerateSTART(ENABLE)` → 循环等 `SI` → `I2C_GetState()` 分支处理 → 每步后 `I2C_ClearIrq`（`i2c.c:505/574`）。`I2C_Send7bitAddress` 按 8 位地址+方向位拼装（`i2c.c:390-408`）。

---

## 6. ADC（@0x40000000）

### 6.1 CR（SVD:4、UM:18100-18132、宏 `adc.h`）

| 字段 | 位 | 编码 |
|---|---|---|
| `ENS` | 8:6 | `ADC_SqrEns0to0=0` … `0to7=7<<6`：**值 m → 转换 SQRCH0~SQRCHm（m+1 个通道）** |
| `CLK` | 5:4 | `ADC_Clk_Div1=0, _Div2=1<<4, _Div4=2<<4, _Div8=3<<4` → `ADCCLK=PCLK/2^CLK` |
| `CONT` | 3 | `ADC_ConvertMode_Once=0`（单次）、`_Continuous=bv3` |
| `TSEN` | 2 | `ADC_TsEnable=bv2`（使能后约 30μs 可转换） |
| `BGREN` | 1 | 使能内置 BGR（约 30μs 稳定） |
| `EN` | 0 | `ADC_Enable()` 置 `ADC_CR_EN_Msk`（约 1μs 后可转换，`adc.c:127-132`） |

### 6.2 序列/启动/结果

- `SQRCFR`：`SQRCH0[3:0]`…`SQRCH7[31:28]`，每 4 位填通道号（SVD:6，UM:18178-18197）：**0~13=ADC_IN0~13，14=内置温度传感器，15=1.2V BGR**。`ADC_Init` 用 `ADC_IN0..IN7` 依次写 8 个字段（`adc.c:104-111`）。
- `SAMPLE`：同样 8 个 4 位字段填采样时间（`ADC_SampTime6Clk=0` … `390Clk=0x0F`，`adc.h:225-240`；UM:18160-18167）。转换时间 = 采样周期 + 15 ADCCLK；TS/BGR 通道采样≥40μs。
- `START.START[0]` 写 1 启动（`ADC_SoftwareStartConvCmd`，`adc.c:263-275`），写 0 停止并复位序列（UM:18147）。
- `ISR.EOC[0]=0x0001`（单次完成）、`EOS[1]=0x0002`（序列完成）、`AWDH[3]/AWDL[2]`（`adc.h:295-298`）；`ICR` 写 0 清。
- `RESULT0~7 @0x40~0x5C`，`RESULT[15:0]`（12 位有效）（SVD:14-21）；`ADC_GetConversionValue(SqrCHx)` 读取（`adc.c:403`）。

### 6.3 参考电压与通道映射

**Vref = VDD 电源电压，采样范围 0~Vref**（UM:17688-17689）；内置 BGR 标称 1.2V 可作测量通道（15），校准值 `*((uint16_t*)0x001007D2)`，`VDD = VBGR × 4095/RESULT`（UM:17983-17988）；温度 `T = T0×0.5 + 0.095765×(Vref×AdcValue − 4.095×Trim)`（UM:18018，`COEFF_TS=0.095765f`，`adc.h:135`）。12 位 SAR，1M SPS@ADCCLK24M / 2M SPS@48M（UM:17804）。

ADC 输入 GPIO（`adc.h:169-182` 与 DS:887-935 完全一致）：

| 通道 | 引脚 | 通道 | 引脚 | 通道 | 引脚 |
|---|---|---|---|---|---|
| IN0 | PA00 | IN1 | PA01 | IN2 | PA02 |
| IN3 | PA03 | IN4 | PA04 | IN5 | PA05 |
| IN6 | PA06 | IN7 | PB00 | IN8 | PB01 |
| IN9 | PB02 | IN10 | PB03 | IN11 | PB04 |
| IN12 | PB05 | IN13 | PB06 | IN14 | TS(内部) |
| IN15 | Vref1P2/BGR(内部) | | | | |

PA07/PA08（SWD）、PB07（NRST）**无 ADC**。使用前须 `ANALOG=1`（`PAxx_ANALOG_ENABLE()`）+ `__SYSCTRL_ADC_CLK_ENABLE()`（APBEN1.ADC=bv0，`adc.c:95` 已含）。

---

## 7. 定时器与 SysTick

### 7.1 BTIM1/2/3（@0x40004800/0x40/0x80）

- 共用时钟使能 `APBEN2.BTIM123=bv2`（`sysctrl.h:392`），`BTIM_TimeBaseInit` 内部已开（`btim.c:80`）。**计数时钟源 = PCLK**（UM:5476）。
- `ARR[15:0]`、`PSC[15:0]`，`CR1.EN[0]`（`BTIM_Cmd`，`btim.c:101`）。**实际分频 = PSC+1**（`btim.h:357` 注释），故：
  ```
  f_cnt  = PCLK / (PSC + 1)
  T_ovf  = (PSC + 1) × (ARR + 1) / PCLK     // UM:5478 示例 PSC=255,PCLK=24MHz,T=100ms
  ```
- `BTIM_Prescaler` 取值范围 1~65535（`IS_BTIM_PRS_DIV`）；模式 `BTIM_MODE_TIMER=0/COUNTER=3/TRIGGER=1/GATE=2`（写 `SMCR.SMS`）；单次 `BTIM_COUNT_MODE_SINGLE=0x0008`（`CR1.ONESHOT[3]`）。
- 中断：`ISR.UIF[0]`（`BTIM_IT_UPDATE=0x0001`）、`ISR.TIF[6]`（`BTIM_IT_TI=0x0040`）；`IER` 同编码；`ICR` **写 0 清**（`REGBITS_CLR`，`btim.c:149`）；`EGR.UG[0]/TG[6]` 软件产生事件。
- `CR1` 其余：`TOGEN[15]=0x8000`、`UIFREMAP[11]=0x0800`、`URS[2]=0x0004`、`UDIS[1]=0x0002`（`btim.h:84-125`）。

### 7.2 SysTick

`InitTick(HclkFreq)` → `SysTick_Config(HclkFreq / (1000/uwTickFreq))`（`systick.c:63-70`）。`uwTickFreq` 默认 `TICK_FREQ_1KHZ=1`，即 **1ms tick，重载值 = HCLK/1000**。**SysTick 时钟源 = HCLK（处理器时钟，CMSIS 默认 CLKSOURCE=1），不是 HCLK/8**。`uwTick += uwTickFreq`（`SysTick_Handler`，:160-165）。枚举 `TICK_FREQ_10HZ=100 / 100HZ=10 / 1KHZ=1`（`systick.h:45-48`，单位 ms/tick）。

---

## 8. 封装、引脚与复位（DS:168-173、874-957）

- **3 种封装**：QFN20、TSSOP20（均 20 脚）、SOP16（16 脚）。DS:874-931 引脚表列序为 `TSSOP20 / QFN20 / SOP16`；**SOP16 未引出 PA02、PB02、PB03、PB04**（表中为 `-`）。
- **GPIOA = PA00~PA08（9 个）**，SVD 中 `GPIOA.DIR` 有 PIN0~PIN8（SVD:87），PA08 的 AFR 在 `AFRH.AFR8[2:0]`（SVD:90）。**GPIOB = PB00~PB07（8 个）**，PB07 默认 NRST、作 GPIO 时仅输入（DS:882、UM:2266），全在 AFRL（无 AFRH）。
- 电源脚：VDD、VSS、Vcore（稳压器输出，必须接 1μF 到地，DS:892）。VDD 工作范围 1.62~5.5V（DS:1205）。
- **SWD：PA07=SWDIO、PA08=SWCLK**（DS:923-924），复位后默认 SWD 功能 + 内部上拉（DS:937、UM:4051）；ISP Bootloader 也用 UART1 的 PA07/PA08（DS:376）。切换由 `SYSCTRL_CR2.SWDIO` / `RSTIO` 控制（§2.4）。
- 复位后：`SYSCTRL_CR0=0x00000000`、`SYSCTRL_CR2=0x00000C00`（UM:2087/2203）、`SYSCTRL_HSI.DIV=1100`(÷12) → **4MHz**；除 SYSTICK/SRAM 外所有外设时钟关闭，用前必须置 `AHBEN/APBEN1/APBEN2`（UM:1140）。
- 各模块 Init 是否自带开时钟：**UART/ADC/BTIM/GPIO 自带**（`uart.c:151`、`adc.c:95`、`btim.c:80`、`gpio.c:46`）；**SPI/I2C 不自带**，需 `__SYSCTRL_SPI_CLK_ENABLE()` / `__SYSCTRL_I2C_CLK_ENABLE()`。

---

## 9. 抄写用最小常量集（Rust）

```rust
// SYSCTRL
pub const SYSCTRL_KEY: u32 = 0x5A5A_0000;
pub const HSIOSC: u32 = 48_000_000; pub const HSE: u32 = 16_000_000;
pub const LSI: u32 = 32_800;         pub const LSE: u32 = 32_768;
pub const HSIPRS: [u32;16] = [16,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15];
// CR0: SYSCLK 0/1/3/4 ; HCLKPRS/PCLKPRS 值 n => ÷2^n
// CR2.FLASHWAIT: 0 (<=24MHz) / 1<<4 (>24MHz) ; FLASH.CR2.WAIT: 0 / 1
// AHBEN: GPIOA=1<<4 GPIOB=1<<5 CRC=1<<2 FLASH=1<<1
// APBEN1: ADC=1<<0 VC=1<<1 SPI=1<<2 UART1=1<<3 UART2=1<<4 ATIM=1<<5 GTIM1=1<<6
// APBEN2: RTC=1<<1 BTIM123=1<<2 IWDT=1<<4 I2C=1<<6 LPTIM=1<<7
// 时钟公式
fn clocks(cr0: u32, hsi_div: u32) -> (u32,u32,u32) {
    let base = match cr0 & 7 { 0 => HSIOSC/HSIPRS[hsi_div as usize], 1 => HSE,
                               3 => LSI, 4 => LSE, _ => HSIOSC/HSIPRS[hsi_div as usize] };
    let hclk = base >> ((cr0 >> 5) & 7);
    let pclk = hclk >> ((cr0 >> 3) & 3);
    (base, hclk, pclk)
}
// UART (OVER=16)
fn uart_brr(uclk: u32, baud: u32) -> (u16,u8) {
    let t = uclk as f32 / (16.0 * baud as f32);
    let i = t as u16; let f = ((t - i as f32)*16.0 + 0.5) as u8; (i, f)
}
// SPI: fSCK = pclk >> (BR+1) ; 位宽 = WIDTH字段值 + 1 (3..=15)
// I2C: BRR = (pclk>>3)/fSCL - 1 ; fSCL = pclk/8/(BRR+1)
// BTIM: f_cnt = pclk/(PSC+1) ; T = (PSC+1)*(ARR+1)/pclk
```

**一句话优先级**：一切位值/编码以 `Libraries/inc/cw32l010_*.h` 的宏为准，`*.c` 的实现顺序为准，手册仅用于语义与状态机；§0.2 的 7 条冲突在 HAL 中必须显式规避（尤其 `UART_Clock_Enable` 缺陷、FLASH 等待双寄存器、HSE 频率硬编码、AFR 数值表）。
