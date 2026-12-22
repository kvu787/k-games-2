#![windows_subsystem = "windows"]

use std::process::ExitCode;

use rust_spinning_car_test::options;
use rust_spinning_car_test::spinning_car::SpinningCar;

fn main() -> ExitCode {
    gui_2::run(options(), |startup| Ok(SpinningCar::start(startup)))
}
