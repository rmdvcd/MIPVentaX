// RUST-10, ARQ-02, ARQ-11, FFI-08
//! Crate de comandos Tauri 2 para `MIPVentaX` (Desktop sin *sidecar*, enlazado en el mismo binario).
//!
//! No contiene lógica de negocio ni acceso directo a `SQLCipher`; delega el 100 % en `mipventax-ffi`.

#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]

pub mod comandos;
pub mod estado;

pub use comandos::configurar_builder;
pub use estado::{
    ErrorComando, EstadoApp, PayloadEntidad, PayloadLocalActivo, ResultadoComando, EVENTO_LICENCIA,
    EVENTO_LOCAL_ACTIVO, EVENTO_RESPALDO, EVENTO_SYNC, EVENTO_TURNO, EVENTO_VENTA,
};
