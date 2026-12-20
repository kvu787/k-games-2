//! Links `GameInput.lib`, which defines `GameInputInitialize`.

fn main() {
    let package_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let library_dir = format!("{package_dir}/microsoft.gameinput.4.1.327");

    println!("cargo::rerun-if-changed={library_dir}/GameInput.lib");
    println!("cargo::rustc-link-search=native={library_dir}");
    println!("cargo::rustc-link-lib=static=GameInput");
}
