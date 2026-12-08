// RUST-09, ARQ-02, ARQ-11, FFI-01..10, SEC-10, TST-05
//! Fachada única de `MIPVentaX` (`MIPVentaXCore`) exportada vía `UniFFI` para Android (Kotlin),
//! iOS (Swift) y reutilizada directamente por Desktop (`mipventax-tauri`) y CLI (`mipventax-cli`).
//!
//! Ningún tipo interno de `rusqlite`, `ed25519_dalek` o `chacha20poly1305` se expone aquí.

#![deny(clippy::float_arithmetic)]

pub mod dto;
pub mod error;
pub mod nucleo;

pub use dto::{
    AbrirTurnoEntrada, CerrarTurnoEntrada, ClienteFijoDto, ConfigCoreDto, ConsolidadoDto,
    CrearClienteEntrada, CrearInsumoEntrada, CrearProductoEntrada, CrearServicioEntrada,
    DenominacionConteoDto, DestinoRaizDto, DetalleVentaDto, EstadoLicenciaDto, EstadoTurnoDto,
    InfoNucleoDto, InsumoDto, LineaVentaEntrada, LocalActivoDto, LocalDto, MetodoPagoDto,
    ModoUsoDto, PerfilDto, PrecioHistoricoDto, ProductoDto, RegistrarVentaEntrada,
    RegistroAuditoriaDto, RespaldoExportadoDto, ResultadoProductoDto, ResultadoRespaldoDto,
    ResumenLocalDto, RevincularEntrada, RolDto, ServicioDto, TarjetaCobroDto, TelefonoCobroDto,
    TipoLicenciaDto, TurnoDto, VentaDto, VinculacionDto, VincularSecundariaEntrada,
    MAX_BYTES_RESPALDO_FFI,
};
pub use error::{FfiResult, MipVentaXError};
pub use nucleo::{
    formatear_cup, generar_clave_bd_hex, parsear_cup, verificar_panic_safety, version_nucleo,
    MIPVentaXCore,
};

uniffi::setup_scaffolding!();
