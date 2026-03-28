# esp32-ble-solenoid

Bare-metal Rust firmware for ESP32 that controls a solenoid over Bluetooth Low Energy.

## Hardware

- **MCU**: ESP32 (Xtensa, 80MHz)
- **Solenoid**: GPIO19 (digital output)

## BLE Interface

- **Device name**: `SERVO`
- **Service UUID**: `12345678-1234-1234-1234-123456789abc`
- **Characteristic UUID**: `12345678-1234-1234-1234-123456789abd` (read/write)

Any write to the characteristic triggers a 100ms pulse on GPIO19 to activate the solenoid, then returns low.

## Building & Flashing

Requires the [ESP Rust toolchain](https://docs.esp-rs.org/book/).

```sh
cargo run --release
```

This builds the firmware and flashes it via `espflash` with serial monitor.
