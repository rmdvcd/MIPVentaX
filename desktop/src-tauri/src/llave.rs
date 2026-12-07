//! Gestión local de la llave `AES-256` de `SQLCipher` y del identificador de dispositivo (`SEC-01`, `DB-20`).
//!
//! Prioridad de resolución:
//! 1. Variable de entorno `MIPVENTAX_DB_KEY` (64 hex, útil para entornos automatizados o respaldo administrado).
//! 2. Archivo protegido `mipventax.key` dentro del directorio de datos de la app (`chmod 0600` en Unix).
//!
//! Nunca registra claves ni identificadores secretos en logs (`SEC-07`).

use std::fs;
use std::path::Path;

use mipventax_ffi::generar_clave_bd_hex;
use zeroize::Zeroizing;

/// Nombre del archivo de llave de base de datos local.
const ARCHIVO_LLAVE: &str = "mipventax.key";
/// Nombre del archivo de material estable de dispositivo (`LIC-08`).
const ARCHIVO_DISPOSITIVO: &str = "mipventax.device";

/// Errores de arranque de almacenamiento local del cascarón desktop.
#[derive(Debug)]
pub enum ErrorArranque {
    /// Fallo de entrada/salida al preparar carpeta o archivos.
    Io(String),
    /// Clave con formato distinto a 64 caracteres hexadecimales.
    ClaveInvalida,
    /// Error al generar material aleatorio desde el núcleo FFI.
    Generacion(String),
}

impl std::fmt::Display for ErrorArranque {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(msg) => write!(f, "Error de acceso a datos locales: {msg}"),
            Self::ClaveInvalida => {
                write!(f, "La clave local no tiene 64 caracteres hexadecimales válidos.")
            }
            Self::Generacion(msg) => write!(f, "No se pudo generar llave criptográfica: {msg}"),
        }
    }
}

/// Valida que una cadena tenga exactamente 64 dígitos hexadecimales (`AES-256`).
#[must_use]
pub fn es_clave_hex_valida(valor: &str) -> bool {
    let limpia = valor.trim();
    limpia.len() == 64 && limpia.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Obtiene o crea la llave `AES-256` local de `SQLCipher` en `dir_datos`.
///
/// # Errors
/// Devuelve [`ErrorArranque`] si `MIPVENTAX_DB_KEY` o `mipventax.key` no tienen 64 hex válidos,
/// si falla el acceso a disco o si no puede generarse entropía desde el núcleo.
pub fn obtener_o_crear_clave_bd(dir_datos: &Path) -> Result<Zeroizing<String>, ErrorArranque> {
    if let Ok(env_clave) = std::env::var("MIPVENTAX_DB_KEY") {
        let limpia = Zeroizing::new(env_clave.trim().to_owned());
        if !es_clave_hex_valida(&limpia) {
            return Err(ErrorArranque::ClaveInvalida);
        }
        return Ok(limpia);
    }

    fs::create_dir_all(dir_datos).map_err(|e| ErrorArranque::Io(e.to_string()))?;
    let ruta = dir_datos.join(ARCHIVO_LLAVE);
    if ruta.exists() {
        let bruto = fs::read_to_string(&ruta).map_err(|e| ErrorArranque::Io(e.to_string()))?;
        let contenido = Zeroizing::new(bruto);
        let limpia = Zeroizing::new(contenido.trim().to_owned());
        if !es_clave_hex_valida(&limpia) {
            return Err(ErrorArranque::ClaveInvalida);
        }
        return Ok(limpia);
    }

    let nueva = Zeroizing::new(
        generar_clave_bd_hex().map_err(|e| ErrorArranque::Generacion(e.mensaje().to_owned()))?,
    );
    escribir_archivo_privado(&ruta, &nueva)?;
    Ok(nueva)
}

/// Obtiene o crea un material estable de dispositivo para licenciamiento (`LIC-08`).
///
/// # Errors
/// Devuelve [`ErrorArranque`] si falla la lectura/escritura en `dir_datos` o la generación aleatoria.
pub fn obtener_o_crear_device_id(dir_datos: &Path) -> Result<String, ErrorArranque> {
    fs::create_dir_all(dir_datos).map_err(|e| ErrorArranque::Io(e.to_string()))?;
    let ruta = dir_datos.join(ARCHIVO_DISPOSITIVO);
    if ruta.exists() {
        let contenido = fs::read_to_string(&ruta).map_err(|e| ErrorArranque::Io(e.to_string()))?;
        let limpio = contenido.trim().to_owned();
        if !limpio.is_empty() {
            return Ok(limpio);
        }
    }
    let semilla =
        generar_clave_bd_hex().map_err(|e| ErrorArranque::Generacion(e.mensaje().to_owned()))?;
    let id = format!("desktop-{semilla}");
    escribir_archivo_privado(&ruta, &id)?;
    Ok(id)
}

fn escribir_archivo_privado(ruta: &Path, contenido: &str) -> Result<(), ErrorArranque> {
    fs::write(ruta, contenido.as_bytes()).map_err(|e| ErrorArranque::Io(e.to_string()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let permisos = fs::Permissions::from_mode(0o600);
        fs::set_permissions(ruta, permisos).map_err(|e| ErrorArranque::Io(e.to_string()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genera_y_reutiliza_llave_y_dispositivo() {
        let tmp = tempfile::tempdir().ok();
        assert!(tmp.is_some());
        if let Some(dir) = tmp {
            let k1 = obtener_o_crear_clave_bd(dir.path()).ok();
            let k2 = obtener_o_crear_clave_bd(dir.path()).ok();
            assert!(k1.is_some());
            assert_eq!(k1.as_deref(), k2.as_deref());
            assert!(k1.as_deref().is_some_and(es_clave_hex_valida));

            let d1 = obtener_o_crear_device_id(dir.path()).ok();
            let d2 = obtener_o_crear_device_id(dir.path()).ok();
            assert!(d1.is_some());
            assert_eq!(d1, d2);
        }
    }
}
