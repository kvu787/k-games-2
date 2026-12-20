//! Bindings for GameInput, Microsoft's API for keyboards, mice, gamepads and other game
//! controllers. They cover API version 4, as the Microsoft.GameInput 4.1.327 NuGet package
//! declares it in `GameInput.h` and `GameInputAutomation.h`.
//!
//! `bindings.rs` is generated, so don't edit it by hand. To change what it contains, edit the
//! `.rdl` files next to `Cargo.toml`, then run:
//!
//! ```powershell
//! cargo run -p gameinput-bindings-generator
//! ```
//!
//! `build.rs` restores the NuGet package with `dotnet`, as `NuGetPackages.csproj` declares it and
//! `packages.lock.json` pins it, into NuGet's global packages folder. By default, that puts it in
//! `%UserProfile%\.nuget\packages\microsoft.gameinput\4.1.327`.
//!
//! The `.rdl` files were transcribed from `native/include/v4/GameInput.h` and
//! `native/include/v4/GameInputAutomation.h` in that package. The headers are only for reference,
//! to compare the `.rdl` files with. Neither the build nor the generator reads them.
//!
//! `build.rs` links `native/lib/x64/GameInput.lib` from that package, whose source code is
//! `native/src/GameInput.cpp`. That library defines `GameInputInitialize`, which loads the
//! GameInput runtime, `GameInputRedist.dll`. It looks for that DLL next to the executable, and
//! where `redist/GameInputRedist.msi` of the NuGet package installs it. Without the DLL, the
//! function fails with `ERROR_FILE_NOT_FOUND`, or with `E_NOINTERFACE` if Windows has its own,
//! older GameInput.

// The generated code keeps the names that the GameInput headers use.
#[allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    clippy::all
)]
mod bindings;

pub use bindings::*;

/// Creates the object that the rest of the GameInput API hangs off.
///
/// This is the counterpart of the inline `GameInputCreate` function in `GameInput.h`.
#[allow(non_snake_case)]
pub fn GameInputCreate() -> windows_core::Result<IGameInput> {
    use windows_core::Interface;

    let mut game_input = std::ptr::null_mut();
    unsafe {
        GameInputInitialize(&IGameInput::IID, &mut game_input).ok()?;
        Ok(IGameInput::from_raw(game_input))
    }
}
