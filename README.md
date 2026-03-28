# Tether Release Mechanism

BLE-controlled tether release mechanism using ESP32 microcontrollers and Rust.

The system consists of two ESP32 firmware variants that actuate a release mechanism (via servo or solenoid), and a cross-platform desktop controller that sends commands over Bluetooth Low Energy.

## Components

- [esp32-ble-servo](esp32-ble-servo/) - ESP32 firmware that controls a servo motor via BLE
- [esp32-ble-solenoid](esp32-ble-solenoid/) - ESP32 firmware that controls a solenoid via BLE
- [esp32-ble-controller](esp32-ble-controller/) - Desktop BLE client that sends commands to the ESP32 devices

## How It Works

1. Flash one of the firmware variants onto an ESP32
2. The ESP32 advertises as a BLE peripheral named "SERVO"
3. Run the controller on a desktop/laptop to connect and send activation commands
4. The ESP32 actuates the release mechanism (servo pulse or solenoid pulse) and returns to idle
