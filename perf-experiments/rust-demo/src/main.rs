#![windows_subsystem = "windows"]

use std::process::ExitCode;

use rust_demo::options;
use rust_demo::spinning_car::SpinningCar;

fn main() -> ExitCode {
    gui_2::run(options(), |startup| Ok(SpinningCar::start(startup)))
}
