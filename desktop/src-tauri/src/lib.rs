//! Biblioteca de arranque de la aplicación desktop Tauri 2 (`FAS-07`, `FFI-08`, `SEC-05`).
//!
//! Enlaza directamente `mipventax-tauri` y `mipventax-ffi` dentro del mismo binario (sin *sidecar*).
//! Cero lógica de negocio, cero acceso directo a `rusqlite` y cero `unsafe`.

#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]

pub mod llave;

use std::path::PathBuf;
use std::sync::Arc;

use mipventax_ffi::{ConfigCoreDto, MIPVentaXCore, ModoUsoDto, RolDto};
use mipventax_tauri::{configurar_builder, EstadoApp};
use tauri::{Manager, RunEvent};

/// Inicializa el núcleo `MIPVentaXCore` y ejecuta la ventana desktop de Tauri 2.
///
/// # Errors
/// Devuelve un mensaje legible si no es posible preparar el directorio local o abrir `SQLCipher`.
pub fn ejecutar() -> Result<(), String> {
    let dir_datos = resolver_dir_datos()?;
    let clave_bd = llave::obtener_o_crear_clave_bd(&dir_datos).map_err(|e| e.to_string())?;
    let device_id = llave::obtener_o_crear_device_id(&dir_datos).map_err(|e| e.to_string())?;
    let ruta_bd = dir_datos.join("mipventax.db");

    let core = MIPVentaXCore::new(ConfigCoreDto {
        ruta_bd: Some(ruta_bd.to_string_lossy().into_owned()),
        clave_bd_hex: (*clave_bd).clone(),
        rol: RolDto::Principal,
        modo_uso: ModoUsoDto::MonoUsuario,
        local_asignado_id: None,
        device_id,
        directorio_trust_json: None,
        epoch_ms_fijo: None,
    })
    .map_err(|e| e.mensaje().to_owned())?;

    let core_cierre = Arc::clone(&core);
    let builder = configurar_builder(tauri::Builder::default(), EstadoApp::nuevo(core));
    let builder = builder.setup(|app| {
        // SEC-05: protección de pantalla activa desde el primer fotograma.
        if let Some(ventana) = app.get_webview_window("main") {
            let _ = ventana.set_content_protected(true);
        }
        Ok(())
    });

    let app = builder
        .build(tauri::generate_context!())
        .map_err(|e| format!("No se pudo iniciar la interfaz de escritorio: {e}"))?;

    app.run(move |_handle, evento| {
        if matches!(evento, RunEvent::Exit) {
            // FFI-05: cierre limpio e idempotente de SQLCipher al salir.
            let _ = core_cierre.close();
        }
    });

    Ok(())
}

fn resolver_dir_datos() -> Result<PathBuf, String> {
    if let Ok(personalizado) = std::env::var("MIPVENTAX_DATA_DIR") {
        let limpio = personalizado.trim();
        if !limpio.is_empty() {
            return Ok(PathBuf::from(limpio));
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return Ok(PathBuf::from(appdata).join("MIPVentaX"));
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return Ok(PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("cu.mipventax.desktop"));
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.trim().is_empty() {
            return Ok(PathBuf::from(xdg).join("mipventax"));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return Ok(PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("mipventax"));
    }
    Err("No se pudo resolver la carpeta de datos locales del usuario.".to_owned())
}
