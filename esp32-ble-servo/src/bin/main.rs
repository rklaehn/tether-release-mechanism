#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use bt_hci::controller::ExternalController;
use embassy_futures::join::join;
use embassy_time::Timer;
use embedded_hal::pwm::SetDutyCycle;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{DriveMode, Level, Output, OutputConfig};
use esp_hal::ledc::channel::{self, ChannelIFace};
use esp_hal::ledc::timer::{self, LSClockSource, TimerIFace};
use esp_hal::ledc::{LSGlobalClkSource, Ledc, LowSpeed};
use esp_hal::timer::timg::TimerGroup;
use esp_hal::time::Rate;
use esp_radio::ble::controller::BleConnector;
use log::info;
use trouble_host::prelude::*;

extern crate alloc;

const CONNECTIONS_MAX: usize = 1;
const L2CAP_CHANNELS_MAX: usize = 2;

esp_bootloader_esp_idf::esp_app_desc!();

// GATT Server
#[gatt_server]
struct Server {
    led_service: LedService,
}

#[gatt_service(uuid = "12345678-1234-1234-1234-123456789abc")]
struct LedService {
    /// Write 1 to turn LED on, 0 to turn off
    #[characteristic(uuid = "12345678-1234-1234-1234-123456789abd", read, write, write_without_response)]
    led_state: u8,
}

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(_spawner: embassy_executor::Spawner) -> ! {
    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 98768);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    // LED on GPIO19
    let mut led = Output::new(peripherals.GPIO19, Level::Low, OutputConfig::default());

    // Servo on GPIO4 via LEDC (50Hz PWM)
    let mut ledc = Ledc::new(peripherals.LEDC);
    ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);

    let mut timer0 = ledc.timer::<LowSpeed>(timer::Number::Timer0);
    timer0
        .configure(timer::config::Config {
            duty: timer::config::Duty::Duty14Bit,
            clock_source: LSClockSource::APBClk,
            frequency: Rate::from_hz(50),
        })
        .unwrap();

    let mut servo = ledc.channel(channel::Number::Channel0, peripherals.GPIO4);
    servo
        .configure(channel::config::Config {
            timer: &timer0,
            duty_pct: 0,
            drive_mode: DriveMode::PushPull,
        })
        .unwrap();

    // Start at center position, LED off
    servo.set_duty_cycle(1229).unwrap();

    info!("BLE + servo + LED initialized!");

    let radio_init = esp_radio::init().expect("Failed to initialize BLE controller");
    let transport = BleConnector::new(&radio_init, peripherals.BT, Default::default()).unwrap();
    let ble_controller = ExternalController::<_, 20>::new(transport);

    let address: Address = Address::random([0xff, 0x8f, 0x1a, 0x05, 0xe4, 0xff]);
    info!("Our address = {:?}", address);

    let mut resources: HostResources<DefaultPacketPool, CONNECTIONS_MAX, L2CAP_CHANNELS_MAX> =
        HostResources::new();
    let stack = trouble_host::new(ble_controller, &mut resources).set_random_address(address);
    let Host {
        mut peripheral,
        runner,
        ..
    } = stack.build();

    let server = Server::new_with_config(GapConfig::Peripheral(PeripheralConfig {
        name: "SERVO",
        appearance: &appearance::power_device::GENERIC_POWER_DEVICE,
    }))
    .unwrap();

    info!("Starting advertising — write 1/0 to control LED");

    join(ble_runner(runner), async {
        loop {
            match advertise(&mut peripheral, &server).await {
                Ok(conn) => {
                    gatt_events(&server, &conn, &mut led, &mut servo).await.ok();
                }
                Err(e) => {
                    info!("[adv] error: {:?}", e);
                    Timer::after_secs(1).await;
                }
            }
        }
    })
    .await;

    loop {
        Timer::after_secs(1).await;
    }
}

async fn ble_runner<C: Controller, P: PacketPool>(mut runner: Runner<'_, C, P>) {
    loop {
        if let Err(e) = runner.run().await {
            info!("[ble] error: {:?}", e);
        }
    }
}

async fn gatt_events<P: PacketPool>(
    server: &Server<'_>,
    conn: &GattConnection<'_, '_, P>,
    led: &mut Output<'_>,
    servo: &mut esp_hal::ledc::channel::Channel<'_, LowSpeed>,
) -> Result<(), Error> {
    const SERVO_MIN: u16 = 410;
    const SERVO_MID: u16 = 1229;
    const SERVO_MAX: u16 = 2048;
    let led_state = server.led_service.led_state;
    loop {
        match conn.next().await {
            GattConnectionEvent::Disconnected { reason } => {
                info!("[gatt] disconnected: {:?}", reason);
                return Ok(());
            }
            GattConnectionEvent::Gatt { event } => {
                match &event {
                    GattEvent::Write(event) => {
                        if event.handle() == led_state.handle {
                            let data = event.data();
                            if !data.is_empty() {
                                let val = data[0];
                                led.set_high();
                                if val > 0 {
                                    info!("[gatt] write 1 -> servo MIN, LED flash");
                                    servo.set_duty_cycle(SERVO_MIN).unwrap();
                                } else {
                                    info!("[gatt] write 0 -> servo MAX, LED flash");
                                    servo.set_duty_cycle(SERVO_MAX).unwrap();
                                }
                            }
                        }
                    }
                    GattEvent::Read(event) => {
                        if event.handle() == led_state.handle {
                            info!("[gatt] read");
                        }
                    }
                    _ => {}
                };
                match event.accept() {
                    Ok(reply) => reply.send().await,
                    Err(e) => info!("[gatt] error sending response: {:?}", e),
                };

                // Reset after 100ms
                Timer::after_millis(100).await;
                led.set_low();
                servo.set_duty_cycle(SERVO_MID).unwrap();
            }
            _ => {}
        }
    }
}

async fn advertise<'v, 's, C: Controller>(
    peripheral: &mut Peripheral<'v, C, DefaultPacketPool>,
    server: &'s Server<'v>,
) -> Result<GattConnection<'v, 's, DefaultPacketPool>, BleHostError<C::Error>> {
    let mut adv_data = [0; 31];
    let len = AdStructure::encode_slice(
        &[
            AdStructure::Flags(LE_GENERAL_DISCOVERABLE | BR_EDR_NOT_SUPPORTED),
            AdStructure::CompleteLocalName(b"SERVO"),
        ],
        &mut adv_data[..],
    )?;
    let advertiser = peripheral
        .advertise(
            &Default::default(),
            Advertisement::ConnectableScannableUndirected {
                adv_data: &adv_data[..len],
                scan_data: &[],
            },
        )
        .await?;
    info!("[adv] advertising as 'SERVO'...");
    let conn = advertiser.accept().await?.with_attribute_server(server)?;
    info!("[adv] connection established");
    Ok(conn)
}
