pub mod controls;
pub mod scene;
pub mod settings;
pub mod spinning_car;

use gui_2::Options;

pub fn options() -> Options {
    Options::new("rust-spinning-car-test", env!("CARGO_MANIFEST_DIR"))
}
