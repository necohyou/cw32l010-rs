# cw32l010-rs

武汉芯源 **CW32L010**（Cortex-M0+，64 KiB Flash / 4 KiB SRAM）的 Rust 嵌入式支持。
工作区包含两个可发布 crate：从厂商 SVD 生成的 PAC，以及基于 `embedded-hal` 的 HAL。

## Crates

| crate | 说明 |
| --- | --- |
| [`cw32l010-rs-pac`](cw32l010-pac/) | 外设访问层，由官方 SVD 经 `svd2pac` 生成；每个外设一个 feature，可按需裁剪 |
| [`cw32l010-rs`](cw32l010-hal/) | HAL：RCC、GPIO、UART、SPI、I2C（主/从）、ADC、GTIM、ATIM、LPTIM、RTC、CRC、FLASH、IWDT、VC |

两个 crate 都是 `no_std` / `no-alloc`，适配 `thumbv6m-none-eabi`。

## 特性

- 实现 `embedded-hal` 1.0 的 `digital` / `i2c` / `spi` / `delay` 等 trait，并保留 `embedded-hal-nb`、`embedded-io` 兼容层
- RCC 支持 HSI 48 MHz、HSE 32 MHz、LSE 32.768 kHz、LSI；HSE/LSE/LSI 可单独起振并查询稳定位
- MCO 可输出 HCLK / PCLK / HSI / HSE / LSI / LSE，便于外部测频
- 定时器覆盖 GTIM / ATIM / LPTIM：PWM、输入捕获、正交编码、ETR、TRGO 触发链、LPTIM PWM
- ADC 支持外部触发与模拟看门狗；RTC 支持 LSE 走时与 BCD 日历
- I2C / SPI 均提供主机与从机模式
- 每个外设通过 `Peripherals::xxx()` 一次性取用，配合非 `Copy` 的端口令牌，在编译期避免重复占用

## 快速开始

```toml
# Cargo.toml
[dependencies]
cw32l010-rs = { version = "0.1", features = ["rt"] }
cortex-m-rt = "0.7"
panic-halt = "1"
```

目标与链接器配置（`.cargo/config.toml`）：

```toml
[build]
target = "thumbv6m-none-eabi"

[target.thumbv6m-none-eabi]
rustflags = ["-C", "link-arg=-Tlink.x"]
```

`cw32l010-rs-pac` 在 `rt` feature 下会自动把 `device.x`（中断向量）和 `memory.x`
（FLASH/RAM 布局）交给链接器，无需在应用侧重复提供。

最小 blinky：

```rust,ignore
#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use cw32l010_rs as hal;
use hal::prelude::*;

#[entry]
fn main() -> ! {
    let mut p = hal::Peripherals::take().unwrap();
    let mut rcc = p.sysctrl().constrain();
    let clocks = rcc.freeze(hal::rcc::Config::hsi_48mhz());
    let gpioa = p.gpioa().split(&mut rcc);

    // 注意：CW32 的 DIR 位是 0=输出、1=输入，与 STM32 相反
    let mut led = gpioa.pa1.into_push_pull_output();
    loop {
        led.set_high();
        cortex_m::asm::delay(clocks.sysclk().raw() / 2);
        led.set_low();
        cortex_m::asm::delay(clocks.sysclk().raw() / 2);
    }
}
```

## HAL 用法

### RCC / 时钟树

板上若焊接 32 MHz HSE（PA00/PA01）与 32.768 kHz LSE（PB00/PB01）：

```rust,ignore
let mut rcc = p.sysctrl().constrain();

let clocks = rcc.freeze(hal::rcc::Config::hsi_48mhz()); // 默认 48 MHz HSI
let clocks = rcc.freeze(hal::rcc::Config::hse_32mhz()); // SYSCLK/HCLK/PCLK = 32 MHz
let clocks = rcc.freeze(hal::rcc::Config::lse_32k());   // SYSCLK = 32768 Hz

// 只起振、不切 SYSCLK：给 RTC / LPTIM / UART 当时钟源
let lse_ok = rcc.enable_lse();
let hse_ok = rcc.enable_hse();
let lsi_ok = rcc.enable_lsi();
let (hsi, hse, lsi, lse) = rcc.oscillator_status();

// MCO：PA04(AFR4) 或 PB03(AFR4) 输出
let _mco = gpioa.pa4.into_alternate_push_pull::<4>();
rcc.enable_mco(hal::rcc::McoSource::Hse, hal::rcc::McoDiv::_128);
```

32 kHz 晶振起振需 0.3~1 s，HAL 内部用 `wait_slow()` 等待，不会误报失败。
HSE 默认频率是 32 MHz（可通过 `Config::hse_freq()` 覆盖）；官方 C 库把 16 MHz
硬编码进 `GetHClkFreq()`，非 16 MHz 晶振会算错所有波特率。

LPTIM PWM（LSE 驱动，PA05 AFR2 输出）：

```rust,ignore
let _pwm = gpioa.pa5.into_alternate_push_pull::<2>(); // LPTIMOUT
let mut lptim = hal::lptim::Lptim::new(p.lptim());
lptim.configure_timer(hal::lptim::ClockSource::Lse, hal::lptim::Prescaler::Div1, 99);
lptim.start_pwm(99, 49, true); // 327.68 Hz, 50% 占空比
```

### 所有权模型

`Peripherals` 的字段是私有的，每个外设通过 `p.gpioa()` / `p.uart1()` 这样的方法**取走一次**，
第二次调用会 panic。GPIOA/GPIOB 还额外包了一层非 `Copy` 的令牌：`split()` 会消费令牌，
编译期就不可能把同一个端口 split 两次、得到两个控制同一引脚的 `Pin`。

`Serial::split()` 得到的 `Tx` / `Rx` 共享同一个 UART：它们各自只操作数据寄存器，
ICR 的清零已改成“只清目标位”，避免 Rx 清掉 Tx 正在等待的 TC。但仍不建议在中断和
主循环里同时使用同一组 `Tx` / `Rx`（没有内部锁）。

> 直接使用 `hal::pac::UART1` / `pac::GPIOA` 等常量会绕过所有权检查；PAC 是底层逃生舱，
> 正常业务代码请走 `Peripherals` + HAL 驱动。

### GPIO

```rust,ignore
let gpioa = p.gpioa().split(&mut rcc);
let gpiob = p.gpiob().split(&mut rcc);

let mut led = gpioa.pa1.into_push_pull_output();   // DIR=0 是输出
let key    = gpiob.pb0.into_pull_up_input();       // DIR=1 是输入
let sda    = gpiob.pb0.into_pull_down_input();     // 仅 GPIOB 支持下拉
let ain    = gpioa.pa0.into_analog();              // ADC / 晶振脚
let af     = gpioa.pa1.into_alternate_push_pull::<1>();
```

`Pin<P, N, MODE>` 实现 `embedded_hal::digital::{InputPin, OutputPin, StatefulOutputPin}`。
同一个端口的多个引脚可以同时使用：`Parts` 支持按字段部分 move。但不要提前整体丢弃
`Parts`，否则未取用的引脚就再也拿不到了（端口令牌已被 `split()` 消费）。

PA07/PA08 复位后是 SWD（带内部上拉），`gpio::disable_swd()` 可释放为 GPIO，但会断开调试器。

### UART

```rust,ignore
use hal::uart::{Serial, Config as UartConfig, Uart1};

let pins = (gpioa.pa1, gpioa.pa0); // UART1_TX / UART1_RX，自动配 AFR=1
let mut serial = Serial::<Uart1>::new(
    p.uart1(), pins, UartConfig::default().baudrate(115_200.bps()), &clocks);
writeln!(serial, "hello CW32L010\r").unwrap(); // core::fmt::Write
let b = serial.read_byte().unwrap();           // 阻塞读
```

实现了 `embedded-io` 的阻塞 `Read/Write`、`embedded-hal-nb` 的 `serial::Read/Write`
以及 `core::fmt::Write`；`serial.split()` 可拆成 `Tx` / `Rx`。

用 LSE/LSI 做 UART 时钟源时，要在 `rcc::Config` 里 `enable_lse(true)` / `enable_lsi(true)`
先打开振荡器，否则 `Clocks.lse()` / `lsi()` 为 0（debug 构建会触发断言）。

### SPI / I2C / ADC

```rust,ignore
use hal::spi::{Spi, MODE_0};

let spi = Spi::new_default(p.spi(), (gpioa.pa0, gpioa.pa3, gpioa.pa4), MODE_0, 1.MHz(), &clocks);
let mut i2c = hal::i2c::I2c::new(
    p.i2c1(), (gpiob.pb5, gpiob.pb6), Default::default(), &clocks);
let mut adc = hal::adc::Adc::new(p.adc(), Default::default(), &clocks);
let code = adc.read(&mut ain).unwrap();
```

I2C 开漏输出已默认开启内部上拉；无外部上拉时，对端也要开内部上拉。

## 芯片要点（写驱动时务必注意）

1. **所有带 KEY 的 SYSCTRL 寄存器，每次写都要带 `0x5A5A << 16`**（CR0/CR1/CR2/AHBEN/APBEN1/APBEN2）。HAL 已封装在 `rcc::enable/disable/modify` 里。
2. **`GPIO.DIR`：0=输出，1=输入**，与 STM32 相反。`ANALOG`：1=模拟。
3. GPIOA 有 PA00..PA08（PA08 的 AFR 在 `AFRH`），GPIOB 有 PB00..PB07，且**只有 GPIOB 有下拉 PDR**。
4. HSIOSC = 48 MHz；`HSI.DIV` 字段 0=÷16、n=÷n，复位为 12 → 默认 4 MHz。`CR0.HCLKPRS/PCLKPRS` 值 n → ÷2^n。
5. HCLK > 24 MHz 必须加 1 个 FLASH 等待周期，手册里 `FLASH.CR2.WAIT` 与 `SYSCTRL.CR2.FLASHWAIT` 功能相同，`rcc::freeze()` 两者都写。
6. HSE 频率必须由 `Config::hse_freq()` 指定，默认是 32 MHz。
7. 字节顺序、波特率、SPI/I2C 分频公式与状态码详见仓库内的 `docs/technical-brief.md`。

## 文档

仓库内 `docs/` 提供寄存器与 API 速查，以及开发阶段的硬件验证记录：

| 文件 | 内容 |
| --- | --- |
| `docs/technical-brief.md` | 官方库/手册的寄存器语义调研与踩坑清单 |
| `docs/register-map.md` | SVD 寄存器/位域速查表 |
| `docs/pac-api.md` | 生成 PAC 的 Rust API 速查表 |
| `docs/hardware-validation.md` | 官方 C 例程逐项验证清单 |
| `docs/rcc-clock-validation.md` | HSE/LSE/MCO/RTC/LPTIM 对照 C 库的验证 |
| `docs/uart-i2c-clock-validation.md` | UART/I2C 与时钟源的关联验证 |
| `docs/uart-baud-sweep.md` | UART 全波特率回环结果 |
| `docs/jlink-flash-speed.md` | J-Link-OB 烧录速度分析 |
| `docs/neo6m-gps.md`、`docs/gps-rtc.md` | NEO-6M GPS 与 RTC 示例 |
| `docs/tvoc301.md` | TVOC-301 传感器协议 |

PAC 由 `svd/CW32L010.svd` 生成，重新生成方法：

```sh
python tools/gen_pac.py
```

## 许可证

MIT。详见 [LICENSE-MIT](LICENSE-MIT)。
