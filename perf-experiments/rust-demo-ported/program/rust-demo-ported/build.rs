// Compiles the parts of the program that aren't Rust: the shaders with the Windows SDK's dxc.exe, and
// the C++ code with LLVM's clang-cl.exe.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=shaders");
    println!("cargo::rerun-if-changed=src/matrix.cpp");

    compile_shaders();
    compile_matrix_math();
}

// Compiles the shaders to DXIL. Each entry point becomes a file in OUT_DIR, which
// src/renderer/pipelines.rs builds into the program.
fn compile_shaders() {
    let dxc = find_dxc();
    // The material count must be PAINT_MATERIAL_COUNT in src/renderer.rs.
    let paint_defines: &[&str] = &["-D", "SIMPLE_PAINT_MATERIAL_COUNT=6"];
    for (source, defines) in [("Background", &[][..]), ("SimplePaint", paint_defines)] {
        compile_shader(&dxc, source, "VSMain", "vs_6_0", defines, "VS");
        compile_shader(&dxc, source, "PSMain", "ps_6_0", defines, "PS");
    }
}

fn compile_shader(
    dxc: &Path,
    source: &str,
    entry_point: &str,
    profile: &str,
    defines: &[&str],
    suffix: &str,
) {
    run(Command::new(dxc)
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
        .arg(out_path(&format!("{source}{suffix}.dxil")))
        .arg(format!("shaders/{source}.hlsl")));
}

// Compiles src/matrix.cpp, and has it linked into the program.
fn compile_matrix_math() {
    let object = out_path("matrix.obj");

    // This finds the headers of Visual Studio and the Windows SDK by itself.
    let mut command = Command::new("clang-cl");
    // Always optimized, and with the release C runtime, which is what Rust uses in debug builds too.
    command.args(["/nologo", "/c", "/O2", "/MD", "/DNDEBUG", "/W4", "/WX"]);
    command.arg(format!("/Fo{}", object.display()));
    command.arg("src/matrix.cpp");
    run(&mut command);

    println!("cargo::rustc-link-arg-bins={}", object.display());
}

// The newest installed version of the Windows SDK's shader compiler.
fn find_dxc() -> PathBuf {
    std::fs::read_dir(r"C:\Program Files (x86)\Windows Kits\10\bin")
        .expect("the Windows SDK was not found")
        .filter_map(|entry| Some(entry.ok()?.path().join(r"x64\dxc.exe")))
        .filter(|path| path.exists())
        .max()
        .expect("dxc.exe was not found in the Windows SDK")
}

fn out_path(name: &str) -> PathBuf {
    Path::new(&std::env::var("OUT_DIR").unwrap()).join(name)
}

fn run(command: &mut Command) {
    let result = command
        .output()
        .unwrap_or_else(|error| panic!("could not start {command:?}: {error}"));
    assert!(
        result.status.success(),
        "{command:?} failed:\n{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
