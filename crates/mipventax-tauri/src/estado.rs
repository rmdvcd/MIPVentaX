// RUST-10, ARQ-02, ARQ-11, FFI-08
//! Estado compartido y eventos emitidos hacia el *frontend* `Svelte 5` (`desktop/`).

use std::sync::Arc;

use mipventax_ffi::{LocalActivoDto, MIPVentaXCore, MipVentaXError};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Runtime};

/// Nombre de evento cuando cambia el local activo o la vista consolidada.
pub const EVENTO_LOCAL_ACTIVO: &str = "mipventax://local-activo-cambiado";
/// Nombre de evento cuando se abre, solicita cierre o cierra un turno.
pub const EVENTO_TURNO: &str = "mipventax://turno-actualizado";
/// Nombre de evento cuando se registra una venta.
pub const EVENTO_VENTA: &str = "mipventax://venta-registrada";
/// Nombre de evento cuando cambia el estado de la licencia.
pub const EVENTO_LICENCIA: &str = "mipventax://licencia-actualizada";
/// Nombre de evento cuando finaliza una exportación o importación de respaldo `.mipventax`.
pub const EVENTO_RESPALDO: &str = "mipventax://respaldo-completado";
/// Nombre de evento cuando cambia el estado de sincronización o se completa un ciclo (`SYN-12`).
pub const EVENTO_SYNC: &str = "mipventax://sync-actualizada";

/// Estado único registrado en `tauri::Builder::manage(EstadoApp::nuevo(core))`.
///
/// Contiene únicamente la referencia a [`MIPVentaXCore`] (`ARQ-02`).
#[derive(Clone)]
pub struct EstadoApp {
    core: Arc<MIPVentaXCore>,
}

impl EstadoApp {
    /// Crea el contenedor de estado a partir de una instancia única de [`MIPVentaXCore`].
    #[must_use]
    pub const fn nuevo(core: Arc<MIPVentaXCore>) -> Self {
        Self { core }
    }

    /// Acceso de solo lectura a la fachada única `MIPVentaXCore`.
    #[must_use]
    pub fn core(&self) -> &MIPVentaXCore {
        &self.core
    }
}

/// Error JSON plano y estable devuelto por todos los `#[tauri::command]` (`FFI-03`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorComando {
    /// Código estable `MVX-*`.
    pub code: String,
    /// Categoría funcional (`validacion`, `negocio`, `seguridad`, `infraestructura`).
    pub categoria: String,
    /// Mensaje legible en español (Cuba) seguro para mostrar en la UI.
    pub mensaje: String,
    /// Si reintentar tiene sentido sin modificar la entrada.
    pub reintentable: bool,
}

impl From<MipVentaXError> for ErrorComando {
    fn from(err: MipVentaXError) -> Self {
        Self {
            code: err.code().to_owned(),
            categoria: err.categoria().to_owned(),
            mensaje: err.mensaje().to_owned(),
            reintentable: err.reintentable(),
        }
    }
}

/// Resultado estándar de un comando Tauri.
pub type ResultadoComando<T> = Result<T, ErrorComando>;

/// Carga útil emitida cuando cambia el local activo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayloadLocalActivo {
    /// Nueva selección activa.
    pub seleccion: LocalActivoDto,
}

/// Carga útil emitida para eventos de entidad (`turno`, `venta`, `respaldo`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayloadEntidad {
    /// Identificador o nombre legible del recurso actualizado.
    pub referencia: String,
    /// Local afectado si aplica.
    pub local_id: Option<String>,
}

pub(crate) fn emitir_seguro<R: Runtime, P: Serialize + Clone>(
    app: &AppHandle<R>,
    evento: &str,
    payload: P,
) {
    // Emitir eventos de notificación al frontend nunca debe abortar un comando ya persistido.
    let _ = app.emit(evento, payload);
}
