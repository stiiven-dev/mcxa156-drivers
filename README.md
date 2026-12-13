# mcxa156-drivers

Bare-metal Rust peripheral drivers for the NXP FRDM-MCXA156, written from scratch on top of a PAC. No HAL and no SDK: every clock gate, pin mux and register write is done and explained in the code. The aim is to grow into a small learning HAL: GPIO first, then SysTick and I2C.

> Status: work in progress. Blinking the green RGB LED works; the driver API is being built out.

## Why this exists

The FRDM-MCXA156 is my first development board of my own, and this is the first driver I've written. I'm an embedded electronics student, and I chose to start from the registers instead of using a ready-made HAL so I understand what each line does. This repo is my learning log, and I hope it helps anyone working through the same board on Linux.

## Hardware

| | |
| --- | --- |
| Board | NXP FRDM-MCXA156 |
| MCU | MCXA156, Arm Cortex-M33 (ARMv8-M Mainline, FPU), 96 MHz, 1 MB flash, 128 KB RAM |
| Debugger | On-board MCU-Link (CMSIS-DAP), USB port **J21** |
| LED used | Green on **P3_13** (active low) |

## What it does so far

- Enables the **PORT3** and **GPIO3** clocks and releases their resets through **MRCC**
- Selects the GPIO function for P3_13 (`ALT0`) in `PORT3->PCR13`
- Sets the pin as an output in `GPIO3->PDDR`
- Toggles it with the single-write `PTOR` register

### STM32 comparison

| STM32 | MCXA156 |
| --- | --- |
| `RCC` enables clocks | `MRCC` enables the clock **and** releases a separate reset bit |
| `GPIO->MODER` / `AFR` | Pin function in `PORT->PCR[n].MUX`; direction and data in `GPIO` |
| `ODR` read-modify-write | `PSOR` / `PCOR` / `PTOR` act only on the bits written as 1 |

## Requirements

- Rust (stable) with the `thumbv8m.main-none-eabihf` target
- [NXP LinkServer](https://www.nxp.com/design/design-center/software/development-software/mcuxpresso-software-and-tools-/linkserver-for-microcontrollers:LINKERSERVER) for flashing and debugging
- Arm GNU Toolchain (for `arm-none-eabi-gdb`) if you want to debug

```bash
rustup target add thumbv8m.main-none-eabihf
```

## Build and flash

```bash
cargo build
cargo run
```

Press the board's reset button after flashing if the program doesn't start by itself.

## Debugging in VS Code

Uses the **Cortex-Debug** extension attached to LinkServer's GDB server.

Just press **F5** (see `.vscode/launch.json`).

## Project layout

```text
.
├── .cargo/config.toml   # target, linker script, flash runner
├── .vscode
│    ├──gdbserver.sh # starts gdbserver
│    ├──tasks.json   # automate debugging tasks
│    └──launch.json  # Cortex-Debug attach configuration
│
├── memory.x             # FLASH 1 MB @ 0x0000_0000, RAM 128 KB @ 0x2000_0000
└── src/main.rs
```

## Notes for Linux (Fedora) users

- NXP's installer scripts target Ubuntu. On Fedora, install LinkServer by extracting its `.deb` and copying the files into `/usr/local`, then install its udev rules.
- Adding yourself to the `dialout` group gives access to the serial port.
- The debug probe drivers for J-Link and PEmicro are not needed for the on-board MCU-Link.

## Roadmap

- [ ] `Output` pin type with ownership (each pin can only be created once)
- [ ] Red and green LEDs together, with `embedded-hal` `OutputPin`
- [ ] `Input` pin and button interrupt
- [ ] SysTick delay (`embedded_hal::delay::DelayNs`)
- [ ] LPUART over the debugger's serial port
- [ ] Proper clock configuration (leave the slow reset clock)
- [ ] I2C driver for the on-board temperature sensor

## Resources

- MCX A156 Reference Manual (MRCC, PORT and GPIO chapters)
- FRDM-MCXA156 Board User Manual (UM12121)
- [`nxp-pac`](https://github.com/embassy-rs/nxp-pac): register definitions used here

## License

MIT OR Apache-2.0
