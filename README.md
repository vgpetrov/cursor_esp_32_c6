# ESP32-C6 Diode Control (RISC-V)

A simple embedded Rust application for ESP32-C6 running on WOKWI simulator.

## Prerequisites

1. Install Rust toolchain
2. Install `espflash`:
   ```bash
   cargo install espflash
   ```
3. Install `cargo-espflash`:
   ```bash
   cargo install cargo-espflash
   ```
4. Install the RISC-V target:
   ```bash
   rustup target add riscv32imac-unknown-none-elf
   ```

## Building

```bash
cargo build --release
```

## Running in WOKWI

1. Open the project in WOKWI simulator
2. The simulator will automatically build and flash the firmware
3. You should see "Hello from ESP32-C3!" messages in the serial monitor
4. The LED on GPIO8 will blink every second


## Helpful commands

```bash
cargo install espflash
```

```bash
rustup target add riscv32imac-unknown-none-elf
```

```bash
rustup toolchain install nightly
rustup target add riscv32imac-unknown-none-elf --toolchain nightly
```

### Check usb ports
```bash
ls /dev/cu.usb*
```

```bash
cargo build --release
espflash flash --chip esp32c6 --port /dev/cu.usbmodem595B0719231 --no-stub --monitor \
  target/riscv32imac-unknown-none-elf/release/cursor_esp_32_c6
```


```bash
espflash board-info --port /dev/cu.usbmodem595B0719231 --no-stub
```

### Erase flash
```bash
espflash erase-flash \
  --chip esp32c6 \
  --port /dev/cu.usbmodem1101
```

### Build flash
```bash
cargo +nightly build --release

espflash flash \
  --chip esp32c6 \
  --port /dev/cu.usbmodem1101 \
  --monitor \
  target/riscv32imac-unknown-none-elf/release/cursor_esp_32_c6
```


### Run 
```bash 
cargo run --release
```

.cargo/config.toml
```toml
[target.riscv32imac-unknown-none-elf]
runner = "espflash flash --chip esp32c6 --port /dev/cu.usbmodem1101 --monitor"
rustflags = ["-C", "link-arg=-Tlinkall.x"]
```

```bash
cargo +nightly run --release
```

