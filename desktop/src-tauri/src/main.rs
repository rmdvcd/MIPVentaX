//! Punto de entrada binario de `MIPVentaX` Desktop (`Tauri 2`, `FFI-08`).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]

fn main() -> std::process::ExitCode {
    match mipventax_desktop_lib::ejecutar() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(_) => std::process::ExitCode::FAILURE,
    }
}
