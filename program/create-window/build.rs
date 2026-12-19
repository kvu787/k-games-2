//! Embeds `create-window.manifest` in the executable.

fn main() {
    let package_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let manifest_path = format!("{package_dir}/create-window.manifest");

    println!("cargo::rerun-if-changed={manifest_path}");
    println!("cargo::rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo::rustc-link-arg-bins=/MANIFESTINPUT:{manifest_path}");
}
