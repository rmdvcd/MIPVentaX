// RUST-03, ARQ-08, SEC-07
//! Traducción privada de errores `rusqlite`/`SQLCipher` a [`MIPVentaXError`] sin filtrar SQL.

use mipventax_core::MIPVentaXError;
use rusqlite::{ffi, Error as SqlError, ErrorCode};

/// Traduce un error de `rusqlite` a una variante estable `MVX-*`.
pub(crate) fn mapear_error(err: &SqlError, contexto: &str) -> MIPVentaXError {
    match err {
        SqlError::SqliteFailure(ffi_err, mensaje) => {
            if ffi_err.code == ErrorCode::NotADatabase {
                return MIPVentaXError::BaseDatosClaveInvalida;
            }
            let texto = mensaje.as_deref().unwrap_or("");
            if let Some(entidad) = texto.strip_prefix("MVX_INMUTABLE:") {
                return MIPVentaXError::RegistroInmutable {
                    entidad: entidad.trim().to_owned(),
                };
            }
            if texto.contains("MVX_ULTIMO_LOCAL") {
                return MIPVentaXError::UltimoLocalActivo;
            }
            match ffi_err.extended_code {
                ffi::SQLITE_CONSTRAINT_UNIQUE | ffi::SQLITE_CONSTRAINT_PRIMARYKEY => {
                    if texto.contains("turno.local_id")
                        || texto.contains("idx_turno_unico_abierto_por_local")
                    {
                        MIPVentaXError::TurnoYaAbierto
                    } else if texto.contains("elaboracion.producto_id") {
                        MIPVentaXError::RecetaDuplicada
                    } else {
                        MIPVentaXError::RegistroDuplicado {
                            detalle: contexto.to_owned(),
                        }
                    }
                }
                ffi::SQLITE_CONSTRAINT_FOREIGNKEY => MIPVentaXError::ReferenciaInvalida {
                    detalle: contexto.to_owned(),
                },
                ffi::SQLITE_CONSTRAINT_TRIGGER => {
                    if let Some((_, resto)) = texto.split_once("MVX_INMUTABLE:") {
                        MIPVentaXError::RegistroInmutable {
                            entidad: resto.trim().to_owned(),
                        }
                    } else {
                        MIPVentaXError::BaseDatosError
                    }
                }
                _ => MIPVentaXError::BaseDatosError,
            }
        }
        SqlError::QueryReturnedNoRows => MIPVentaXError::NoEncontrado {
            entidad: contexto.to_owned(),
        },
        _ => MIPVentaXError::BaseDatosError,
    }
}
