#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{delay::Delay, gpio};
use esp_println::println;

use embedded_hal::delay::DelayNs;
use esp_hal::interrupt::disable;
use esp_hal::riscv::asm::delay;

esp_bootloader_esp_idf::esp_app_desc!();

struct Diode<'a> {
    enabled: bool,
    resistor: u32,
    element: &'a mut gpio::Output<'a>
}

impl<'a> Diode<'a> {
    fn new(is_enabled: bool, resist: u32, el: &'a mut gpio::Output<'a>) -> Self {
        Diode {
            enabled: is_enabled,
            resistor: resist,
            element: el
        }
    }

    fn change_resist(&mut self, new_resist: u32) {
        self.resistor = new_resist;
    }

    fn set_high(&mut self) {
        self.element.set_high()
    }

    fn set_low(&mut self) {
        self.element.set_low()
    }

    fn get_status(&self) -> bool {
        self.element.is_set_low()
    }
}

#[esp_hal::main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let mut led = gpio::Output::new(
        peripherals.GPIO2,
        gpio::Level::Low,
        gpio::OutputConfig::default(),
    );
    let button = gpio::Input::new(
        peripherals.GPIO18,
        gpio::InputConfig::default().with_pull(gpio::Pull::Up),
    );
    let mut delay = Delay::new();

    let mut led_on = false;
    let mut last_pressed = false;

    let mut diode = Diode::new(false, 120, &mut led);

    println!("Hello from ESP32-C6!");
    println!("Starting blink loop...");

    loop {
        // pressed is LOW because button goes to GND
        let pressed = button.is_low();

        // detect new press (transition not-pressed -> pressed)
        if pressed && !last_pressed {
            led_on = !led_on;

            if led_on {
                diode.set_high();
                // led.set_high();
            } else {
                diode.set_low();
                // led.set_low();
            }
            println!("{}", diode.get_status());

            // debounce: ignore bounce right after press
            delay.delay_ms(50);
        }

        last_pressed = pressed;
        delay.delay_ms(5);
    }
}
