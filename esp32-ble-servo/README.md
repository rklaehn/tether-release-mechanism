# esp32-ble-servo

Bare-metal Rust firmware for ESP32 that controls a servo motor over Bluetooth Low Energy.

## Hardware

- **MCU**: ESP32 (Xtensa)
- **Servo**: GPIO4 (50Hz PWM, 14-bit resolution)
- **LED**: GPIO19 (status indicator)

## BLE Interface

- **Device name**: `SERVO`
- **Service UUID**: `12345678-1234-1234-1234-123456789abc`
- **Characteristic UUID**: `12345678-1234-1234-1234-123456789abd` (read/write)

Write `1` to move the servo to the MIN position, or `0` for MAX. The LED flashes as confirmation and the servo returns to center after 100ms.

## Building & Flashing

Requires the [ESP Rust toolchain](https://docs.esp-rs.org/book/).

```sh
cargo run --release
```

This builds the firmware and flashes it via `espflash` with serial monitor.
