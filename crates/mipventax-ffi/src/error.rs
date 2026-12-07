// FFI-03, FFI-09, SEC-10, ARQ-08
//! Errores estables para la frontera FFI y aislamiento de pánicos (`catch_unwind`).

use std::panic::{catch_unwind, AssertUnwindSafe};

use mipventax_core::{CategoriaError, MIPVentaXError};
use serde::{Deserialize, Serialize};

/// Resultado canónico de toda operación expuesta por [`crate::MIPVentaXCore`].
pub type FfiResult<T> = Result<T, MipVentaXError>;

/// Error estable proyectado hacia Kotlin (`MipVentaXException`), Swift (`MipVentaXError: Error`)
/// y Desktop/Tauri (`JSON`) con `code` inmutable `MVX-*` (`FFI-03`).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, uniffi::Error, Serialize, Deserialize)]
pub enum MipVentaXError {
    /// Entrada con formato, longitud o rango inválido (`CategoriaError::Validacion`).
    #[error("[{code}] {mensaje}")]
    Validacion {
        /// Código estable `MVX-*`.
        code: String,
        /// Mensaje legible en español (Cuba), seguro para la interfaz.
        mensaje: String,
        /// Indica si reintentar tiene sentido sin cambiar la entrada.
        reintentable: bool,
    },
    /// Violación de regla de negocio (stock, turno, rol, local, totales).
    #[error("[{code}] {mensaje}")]
    Negocio {
        /// Código estable `MVX-*`.
        code: String,
        /// Mensaje legible en español (Cuba), seguro para la interfaz.
        mensaje: String,
        /// Indica si reintentar tiene sentido sin cambiar la entrada.
        reintentable: bool,
    },
    /// Fallo criptográfico, de firma, licencia o integridad.
    #[error("[{code}] {mensaje}")]
    Seguridad {
        /// Código estable `MVX-*`.
        code: String,
        /// Mensaje legible en español (Cuba), seguro para la interfaz.
        mensaje: String,
        /// Indica si reintentar tiene sentido sin cambiar la entrada.
        reintentable: bool,
    },
    /// Fallo de persistencia, E/S, sesión cerrada o pánico capturado.
    #[error("[{code}] {mensaje}")]
    Infraestructura {
        /// Código estable `MVX-*`.
        code: String,
        /// Mensaje legible en español (Cuba), seguro para la interfaz.
        mensaje: String,
        /// Indica si reintentar tiene sentido sin cambiar la entrada.
        reintentable: bool,
    },
}

impl MipVentaXError {
    /// Devuelve el código estable `MVX-*` independientemente de la variante.
    #[must_use]
    pub fn code(&self) -> &str {
        match self {
            Self::Validacion { code, .. }
            | Self::Negocio { code, .. }
            | Self::Seguridad { code, .. }
            | Self::Infraestructura { code, .. } => code,
        }
    }

    /// Devuelve el mensaje humano en español (Cuba).
    #[must_use]
    pub fn mensaje(&self) -> &str {
        match self {
            Self::Validacion { mensaje, .. }
            | Self::Negocio { mensaje, .. }
            | Self::Seguridad { mensaje, .. }
            | Self::Infraestructura { mensaje, .. } => mensaje,
        }
    }

    /// Indica si la operación es reintentable.
    #[must_use]
    pub const fn reintentable(&self) -> bool {
        match self {
            Self::Validacion { reintentable, .. }
            | Self::Negocio { reintentable, .. }
            | Self::Seguridad { reintentable, .. }
            | Self::Infraestructura { reintentable, .. } => *reintentable,
        }
    }

    /// Nombre estable de la categoría funcional.
    #[must_use]
    pub const fn categoria(&self) -> &'static str {
        match self {
            Self::Validacion { .. } => "validacion",
            Self::Negocio { .. } => "negocio",
            Self::Seguridad { .. } => "seguridad",
            Self::Infraestructura { .. } => "infraestructura",
        }
    }
}

impl From<MIPVentaXError> for MipVentaXError {
    fn from(err: MIPVentaXError) -> Self {
        let code = err.codigo().to_owned();
        let mensaje = err.mensaje_usuario();
        let reintentable = err.es_reintentable();
        match err.categoria() {
            CategoriaError::Validacion => Self::Validacion {
                code,
                mensaje,
                reintentable,
            },
            CategoriaError::Negocio => Self::Negocio {
                code,
                mensaje,
                reintentable,
            },
            CategoriaError::Seguridad => Self::Seguridad {
                code,
                mensaje,
                reintentable,
            },
            CategoriaError::Infraestructura => Self::Infraestructura {
                code,
                mensaje,
                reintentable,
            },
        }
    }
}

/// Ejecuta un cierre síncrono aislando cualquier pánico (`FFI-09`, `SEC-10`).
pub(crate) fn ejecutar_seguro<T, F>(f: F) -> FfiResult<T>
where
    F: FnOnce() -> Result<T, MIPVentaXError>,
{
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(res) => res.map_err(MipVentaXError::from),
        Err(_) => Err(MipVentaXError::from(MIPVentaXError::PanicoInterno)),
    }
}

/// Ejecuta una operación bloqueante (`SQLCipher`, `Argon2id`, E/S) fuera del hilo de UI/async
/// mediante `tokio::task::spawn_blocking`, con `catch_unwind` explícito (`FFI-02`, `FFI-09`).
pub(crate) async fn ejecutar_async<T, F>(f: F) -> FfiResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, MIPVentaXError> + Send + 'static,
{
    let handle = tokio::task::spawn_blocking(move || ejecutar_seguro(f));
    match handle.await {
        Ok(res) => res,
        Err(_) => Err(MipVentaXError::from(MIPVentaXError::PanicoInterno)),
    }
}
