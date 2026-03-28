use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter, WriteType};
use btleplug::platform::Manager;
use std::io::{self, BufRead};
use tokio::time::{Duration, timeout};
use uuid::Uuid;

const DEVICE_NAME: &str = "SERVO";
const CHAR_UUID: Uuid = Uuid::from_u128(0x12345678_1234_1234_1234_123456789abd);

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let manager = Manager::new().await?;
    let adapters = manager.adapters().await?;
    let adapter = adapters.into_iter().next().expect("No BLE adapter found");

    println!("Scanning for '{DEVICE_NAME}'...");
    adapter.start_scan(ScanFilter::default()).await?;
    tokio::time::sleep(Duration::from_secs(5)).await;

    let peripherals = adapter.peripherals().await?;
    let device = {
        let mut found = None;
        for p in &peripherals {
            if let Some(props) = p.properties().await? {
                if let Some(name) = &props.local_name {
                    println!("  found: '{name}'");
                }
                if props.local_name.as_deref().is_some_and(|n| n.contains(DEVICE_NAME)) {
                    found = Some(p.clone());
                }
            }
        }
        found.expect("Device not found. Is it running?")
    };

    println!("Found ESP32, connecting...");
    device.connect().await?;
    device.discover_services().await?;

    let chars = device.characteristics();
    let led_char = chars
        .iter()
        .find(|c| c.uuid == CHAR_UUID)
        .expect("LED characteristic not found");

    println!("Connected!");
    println!();
    println!("Controls:");
    println!("  0 - servo MAX + LED on");
    println!("  1 - servo MIN + LED on");
    println!("  q - quit");
    println!();

    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        let line = line.trim();
        match line {
            "q" => {
                println!("Bye!");
                break;
            }
            "0" => {
                device
                    .write(led_char, &[0x00], WriteType::WithoutResponse)
                    .await?;
                println!("-> sent 0x00");
            }
            "1" => {
                device
                    .write(led_char, &[0x01], WriteType::WithoutResponse)
                    .await?;
                println!("-> sent 0x01");
            }
            _ => println!("Unknown: '{line}' (use 0, 1, or q)"),
        }
    }

    if let Err(e) = timeout(Duration::from_secs(2), device.disconnect()).await {
        eprintln!("Disconnect timeout: {e}");
    }
    Ok(())
}
