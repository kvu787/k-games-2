// Compiles the shaders to DXIL with dxc.exe from the newest installed Windows SDK. Each entry point
// becomes a file in OUT_DIR, which src/renderer/pipelines.rs builds into the program.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=shaders");

    let dxc = find_dxc();
    // The material count must be PAINT_MATERIAL_COUNT in src/renderer.rs.
    let paint_defines: &[&str] = &["-D", "SIMPLE_PAINT_MATERIAL_COUNT=6"];
    for (source, defines) in [("Background", &[][..]), ("SimplePaint", paint_defines)] {
        compile(&dxc, source, "VSMain", "vs_6_0", defines, "VS");
        compile(&dxc, source, "PSMain", "ps_6_0", defines, "PS");
    }
}

fn find_dxc() -> PathBuf {
    let sdk_versions = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    std::fs::read_dir(sdk_versions)
        .expect("the Windows SDK was not found")
        .filter_map(|entry| Some(entry.ok()?.path().join(r"x64\dxc.exe")))
        .filter(|path| path.exists())
        .max()
        .expect("dxc.exe was not found in the Windows SDK")
}

fn compile(
    dxc: &Path,
    source: &str,
    entry_point: &str,
    profile: &str,
    defines: &[&str],
    suffix: &str,
) {
    let output =
        Path::new(&std::env::var("OUT_DIR").unwrap()).join(format!("{source}{suffix}.dxil"));
    let result = Command::new(dxc)
        .args(["-E", entry_point, "-T", profile])
        .args([
            "-O3",
            "-Ges",
            "-WX",
            "-all_resources_bound",
            "-Qstrip_debug",
            "-Qstrip_reflect",
        ])
        .args(defines)
        .arg("-Fo")
        .arg(output)
        .arg(format!("shaders/{source}.hlsl"))
        .output()
        .expect("dxc.exe could not be started");
    assert!(
        result.status.success(),
        "dxc.exe failed to compile {entry_point} in {source}.hlsl:\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
