# esp32-ble-controller

Cross-platform desktop application that connects to an ESP32 running the servo or solenoid firmware and sends activation commands over Bluetooth Low Energy.

## Supported Platforms

- macOS (Core Bluetooth)
- Linux (BlueZ)
- Windows
- Android

## Usage

```sh
cargo run
```

The controller will:

1. Scan for BLE devices for 5 seconds
2. Connect to the device named `SERVO`
3. Enter an interactive prompt where you can send commands:
   - `0` - send servo to MAX position
   - `1` - send servo to MIN position
   - `q` - disconnect and quit
