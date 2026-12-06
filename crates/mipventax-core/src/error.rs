// ARQ-08, REG-11, USE-07
//! Errores tipados estables y mensajes en español (Cuba) para `MIPVentaX`.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Alias estándar de resultado para todo el núcleo Rust (`RUST-01`).
pub type AppResult<T> = Result<T, MIPVentaXError>;

/// Clasificación general del error para decidir presentación y recuperación en UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CategoriaError {
    /// Datos de entrada con formato o rango inválido.
    Validacion,
    /// Violación de una regla de dominio (stock, turno, rol, totales).
    Negocio,
    /// Fallo criptográfico, de firma o de integridad.
    Seguridad,
    /// Fallo de almacenamiento o sistema.
    Infraestructura,
}

/// Representación segura orientada a la interfaz de usuario (`rust.md` §5.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorUsuario {
    /// Código estable `MVX-*` para trazabilidad y soporte.
    pub codigo: String,
    /// Mensaje humano en español (Cuba): qué pasó, por qué y qué hacer.
    pub mensaje: String,
    /// Categoría funcional del error.
    pub categoria: CategoriaError,
    /// Indica si la UI puede ofrecer un botón de reintento.
    pub reintentable: bool,
}

/// Catálogo cerrado de errores del núcleo `MIPVentaX` (`ARQ-08`).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MIPVentaXError {
    /// Desbordamiento aritmético al calcular importes o cantidades.
    #[error("El importe supera el límite permitido. Revisa las cantidades ingresadas.")]
    DesbordamientoMonetario,

    /// Se intentó usar un importe negativo donde solo se permiten valores `>= 0`.
    #[error("El importe no puede ser negativo. Ingresa un valor mayor o igual a cero.")]
    ImporteNegativo,

    /// Cadena de dinero con formato inválido.
    #[error(
        "El importe «{entrada}» no tiene un formato válido. Usa dígitos y punto o coma decimal."
    )]
    ImporteInvalido {
        /// Texto ingresado por el usuario.
        entrada: String,
    },

    /// División entre cero en un cálculo monetario o de cantidad.
    #[error("No se puede dividir entre cero. Revisa el divisor ingresado.")]
    DivisionPorCero,

    /// Cadena o valor de cantidad decimal inválido (máximo 3 decimales).
    #[error("La cantidad «{entrada}» no es válida. Usa hasta tres cifras decimales.")]
    CantidadInvalida {
        /// Texto ingresado.
        entrada: String,
    },

    /// Se exigía una cantidad estrictamente positiva (`> 0`).
    #[error("La cantidad debe ser mayor que cero.")]
    CantidadNoPositiva,

    /// Se exigía una cantidad no negativa (`>= 0`).
    #[error("La cantidad no puede ser negativa.")]
    CantidadNegativa,

    /// Cadena hexadecimal con longitud impar o carácter fuera de `[0-9a-fA-F]`.
    #[error("El texto hexadecimal está dañado o tiene caracteres no permitidos.")]
    HexInvalido,

    /// Identificador vacío o UUID mal formado.
    #[error("El identificador «{tipo}» no es válido.")]
    IdentificadorInvalido {
        /// Nombre del tipo de identificador.
        tipo: String,
    },

    /// Campo obligatorio vacío o solo con espacios.
    #[error("El campo {campo} es obligatorio. Complétalo para continuar.")]
    CampoVacio {
        /// Nombre legible del campo.
        campo: String,
    },

    /// Campo que excede la longitud máxima permitida.
    #[error("El campo {campo} supera el máximo de {maximo} caracteres.")]
    CampoDemasiadoLargo {
        /// Nombre legible del campo.
        campo: String,
        /// Máximo permitido en caracteres.
        maximo: usize,
    },

    /// Carnet de identidad cubano distinto de 11 dígitos numéricos (`DB-10`).
    #[error("El carnet de identidad debe tener exactamente 11 dígitos numéricos.")]
    CarnetIdentidadInvalido,

    /// Número de tarjeta o teléfono de cobro inválido (`DB-12`).
    #[error("El dato de cobro ({campo}) no tiene un formato válido.")]
    DatoCobroInvalido {
        /// Nombre del campo (`tarjeta` o `teléfono`).
        campo: String,
    },

    /// Existencia insuficiente en el local activo (`DB-02`).
    #[error("No hay suficiente existencia de {producto}. Disponible: {disponible}.")]
    StockInsuficiente {
        /// Nombre del producto o insumo.
        producto: String,
        /// Existencia disponible formateada.
        disponible: String,
    },

    /// Venta sin al menos una línea de detalle (`DB-06`).
    #[error("Agrega al menos un producto o servicio antes de registrar la venta.")]
    VentaSinDetalles,

    /// Inconsistencia entre el total declarado y la suma de detalles (`ARQ-06`).
    #[error("El total de la venta no coincide con la suma de sus líneas.")]
    TotalInconsistente,

    /// Venta por transferencia sin número de transacción (`MOD-02`).
    #[error("Ingresa el número de transacción para ventas por transferencia.")]
    TransferenciaSinReferencia,

    /// Turno ya abierto en el local (`DB-08`, `LOC-07`).
    #[error("Ya existe un turno abierto en este local. Ciérralo antes de abrir otro.")]
    TurnoYaAbierto,

    /// Turno ya cerrado que no admite modificaciones (`DB-08`).
    #[error("Este turno ya fue cerrado y no admite nuevos cambios.")]
    TurnoYaCerrado,

    /// Turno con solicitud de cierre offline pendiente de confirmación del principal (`USR-08`).
    #[error(
        "El cierre de este turno está pendiente de confirmación por el dispositivo principal."
    )]
    TurnoPendienteConfirmacion,

    /// Se intentó confirmar cierre de un turno que no estaba pendiente (`USR-08`).
    #[error("Este turno no tiene una solicitud de cierre pendiente de confirmar.")]
    TurnoSinSolicitudCierre,

    /// Insumo duplicado dentro de la misma receta (`DB-05`).
    #[error("Este insumo ya forma parte de la receta del producto.")]
    RecetaDuplicada,

    /// Operación sobre un local desactivado (`DB-01`).
    #[error("El local está desactivado y no permite nuevas operaciones.")]
    LocalInactivo,

    /// Intento de mezclar entidades de distintos locales (`ARQ-14`, `LOC-02`).
    #[error("No se pueden mezclar registros de locales distintos.")]
    LocalInconsistente,

    /// Intento de desactivar o eliminar el último local activo (`DB-01`, `LOC-01`).
    #[error("Debe permanecer al menos un local activo en el negocio.")]
    UltimoLocalActivo,

    /// Acción bloqueada por el rol del dispositivo (`USR-03`, `USR-04`).
    #[error("Tu dispositivo con rol {rol} no tiene permiso para esta acción.")]
    PermisoDenegado {
        /// Etiqueta del rol actual.
        rol: String,
    },

    /// Rango de fechas invertido (`desde > hasta`).
    #[error("La fecha inicial no puede ser posterior a la fecha final.")]
    RangoFechasInvalido,

    /// Fallo al cifrar un mensaje con AEAD (`RUST-04`).
    #[error("No se pudieron cifrar los datos de forma segura. Inténtalo de nuevo.")]
    CriptoCifrado,

    /// Fallo al descifrar o autenticar un mensaje con AEAD (`RUST-04`, `SEC-02`).
    #[error(
        "No se pudieron descifrar los datos. Verifica la contraseña o si el archivo está dañado."
    )]
    CriptoDescifrado,

    /// Firma digital Ed25519 inválida o mensaje alterado (`RUST-04`, `SEC-03`).
    #[error("La firma digital no es válida o los datos fueron alterados.")]
    CriptoFirmaInvalida,

    /// Parámetros Argon2id por debajo de los mínimos seguros (`BKP-03`).
    #[error("Los parámetros de seguridad ({detalle}) son demasiado débiles y fueron rechazados.")]
    CriptoKdfDebil {
        /// Descripción breve del parámetro rechazado (sin secretos).
        detalle: String,
    },

    /// Longitud inválida de clave, nonce, sal o firma (`RUST-04`).
    #[error("El elemento criptográfico ({elemento}) no tiene la longitud esperada.")]
    CriptoLongitudInvalida {
        /// Nombre del elemento (p. ej. `clave`, `nonce`, `sal`).
        elemento: String,
    },

    /// Fallo al obtener entropía del sistema operativo.
    #[error("No se pudo generar aleatoriedad segura en este dispositivo.")]
    CriptoAleatoriedad,

    /// Error de lectura/escritura en `SecureDataStore` (`SEC-06`).
    #[error("No se pudo leer o guardar en el almacenamiento seguro del dispositivo.")]
    AlmacenIo,

    /// Registro de `SecureDataStore` corrupto o versión incompatible (`SEC-06`).
    #[error("El registro del almacenamiento seguro está dañado o tiene una versión incompatible.")]
    AlmacenFormatoInvalido,

    /// Marca de tiempo fuera del rango soportado (`ARQ-07`).
    #[error("La marca de tiempo está fuera del rango soportado.")]
    RelojInvalido,

    /// Registro no encontrado en la base de datos local (`RUST-03`).
    #[error("No se encontró el registro solicitado ({entidad}).")]
    NoEncontrado {
        /// Nombre legible de la entidad.
        entidad: String,
    },

    /// Violación de restricción de unicidad en la base de datos (`DB-10`, `DB-16`, `DB-18`).
    #[error("Ya existe un registro con el mismo valor ({detalle}).")]
    RegistroDuplicado {
        /// Campo o clave duplicada (sin secretos).
        detalle: String,
    },

    /// Violación de clave foránea o referencia entre locales (`DB-21`, `LOC-02`).
    #[error("La referencia indicada ({detalle}) no existe o pertenece a otro local.")]
    ReferenciaInvalida {
        /// Entidad o relación afectada.
        detalle: String,
    },

    /// Intento de modificar o borrar una tabla *append-only* o inmutable (`DB-17`, `SEC-08`).
    #[error("Los registros de {entidad} son inmutables y no pueden modificarse ni eliminarse.")]
    RegistroInmutable {
        /// Nombre de la tabla o entidad inmutable.
        entidad: String,
    },

    /// Clave de `SQLCipher` incorrecta o archivo no cifrado/dañado (`DB-20`, `SEC-01`).
    #[error(
        "No se pudo abrir la base de datos cifrada. Verifica la clave de seguridad del dispositivo."
    )]
    BaseDatosClaveInvalida,

    /// Error al aplicar una migración versionada (`ARQ-15`, `DB-22`).
    #[error(
        "Falló la actualización de la base de datos a la versión {version}. Tus datos no fueron modificados."
    )]
    BaseDatosMigracion {
        /// Número de versión de la migración fallida.
        version: u32,
    },

    /// Base de datos creada por una versión más reciente de la aplicación (`ARQ-15`).
    #[error(
        "La base de datos corresponde a una versión más reciente (v{encontrada}, máxima soportada v{soportada}). Actualiza la aplicación."
    )]
    BaseDatosVersionFutura {
        /// `PRAGMA user_version` encontrado.
        encontrada: u32,
        /// Última versión conocida por este binario.
        soportada: u32,
    },

    /// Error general de acceso a la base de datos SQLite/SQLCipher (`RUST-03`).
    #[error("No se pudo completar la operación en la base de datos local. Inténtalo nuevamente.")]
    BaseDatosError,

    /// Error interno capturado sin tumbar la aplicación (`FFI-09`, `REG-11`).
    #[error(
        "Ocurrió un fallo inesperado. Tus datos locales están protegidos; inténtalo nuevamente."
    )]
    Interno,
}

impl MIPVentaXError {
    /// Código estable de error para FFI (`FFI-03`), telemetría local y soporte.
    #[must_use]
    pub const fn codigo(&self) -> &'static str {
        match self {
            Self::DesbordamientoMonetario => "MVX-DIN-001",
            Self::ImporteNegativo => "MVX-DIN-002",
            Self::ImporteInvalido { .. } => "MVX-DIN-003",
            Self::DivisionPorCero => "MVX-DIN-004",
            Self::CantidadInvalida { .. } => "MVX-CNT-001",
            Self::CantidadNoPositiva => "MVX-CNT-002",
            Self::CantidadNegativa => "MVX-CNT-003",
            Self::HexInvalido => "MVX-FMT-001",
            Self::IdentificadorInvalido { .. } => "MVX-FMT-002",
            Self::CampoVacio { .. } => "MVX-VAL-001",
            Self::CampoDemasiadoLargo { .. } => "MVX-VAL-002",
            Self::CarnetIdentidadInvalido => "MVX-VAL-003",
            Self::DatoCobroInvalido { .. } => "MVX-VAL-004",
            Self::RangoFechasInvalido => "MVX-VAL-005",
            Self::StockInsuficiente { .. } => "MVX-INV-001",
            Self::VentaSinDetalles => "MVX-VNT-001",
            Self::TotalInconsistente => "MVX-VNT-002",
            Self::TransferenciaSinReferencia => "MVX-VNT-003",
            Self::TurnoYaAbierto => "MVX-TRN-001",
            Self::TurnoYaCerrado => "MVX-TRN-002",
            Self::TurnoPendienteConfirmacion => "MVX-TRN-003",
            Self::TurnoSinSolicitudCierre => "MVX-TRN-004",
            Self::RecetaDuplicada => "MVX-CAT-001",
            Self::LocalInactivo => "MVX-LOC-001",
            Self::LocalInconsistente => "MVX-LOC-002",
            Self::UltimoLocalActivo => "MVX-LOC-003",
            Self::PermisoDenegado { .. } => "MVX-ROL-001",
            Self::CriptoCifrado => "MVX-SEC-001",
            Self::CriptoDescifrado => "MVX-SEC-002",
            Self::CriptoFirmaInvalida => "MVX-SEC-003",
            Self::CriptoKdfDebil { .. } => "MVX-SEC-004",
            Self::CriptoLongitudInvalida { .. } => "MVX-SEC-005",
            Self::CriptoAleatoriedad => "MVX-SEC-006",
            Self::AlmacenIo => "MVX-INF-001",
            Self::AlmacenFormatoInvalido => "MVX-INF-002",
            Self::RelojInvalido => "MVX-INF-003",
            Self::NoEncontrado { .. } => "MVX-DB-001",
            Self::RegistroDuplicado { .. } => "MVX-DB-002",
            Self::ReferenciaInvalida { .. } => "MVX-DB-003",
            Self::RegistroInmutable { .. } => "MVX-DB-004",
            Self::BaseDatosClaveInvalida => "MVX-DB-005",
            Self::BaseDatosMigracion { .. } => "MVX-DB-006",
            Self::BaseDatosVersionFutura { .. } => "MVX-DB-007",
            Self::BaseDatosError => "MVX-DB-008",
            Self::Interno => "MVX-INF-999",
        }
    }

    /// Categoría funcional del error.
    #[must_use]
    pub const fn categoria(&self) -> CategoriaError {
        match self {
            Self::ImporteNegativo
            | Self::ImporteInvalido { .. }
            | Self::CantidadInvalida { .. }
            | Self::CantidadNoPositiva
            | Self::CantidadNegativa
            | Self::HexInvalido
            | Self::IdentificadorInvalido { .. }
            | Self::CampoVacio { .. }
            | Self::CampoDemasiadoLargo { .. }
            | Self::CarnetIdentidadInvalido
            | Self::DatoCobroInvalido { .. }
            | Self::RangoFechasInvalido => CategoriaError::Validacion,

            Self::DesbordamientoMonetario
            | Self::DivisionPorCero
            | Self::StockInsuficiente { .. }
            | Self::VentaSinDetalles
            | Self::TotalInconsistente
            | Self::TransferenciaSinReferencia
            | Self::TurnoYaAbierto
            | Self::TurnoYaCerrado
            | Self::TurnoPendienteConfirmacion
            | Self::TurnoSinSolicitudCierre
            | Self::RecetaDuplicada
            | Self::LocalInactivo
            | Self::LocalInconsistente
            | Self::UltimoLocalActivo
            | Self::NoEncontrado { .. }
            | Self::RegistroDuplicado { .. }
            | Self::ReferenciaInvalida { .. }
            | Self::PermisoDenegado { .. } => CategoriaError::Negocio,

            Self::CriptoCifrado
            | Self::CriptoDescifrado
            | Self::CriptoFirmaInvalida
            | Self::CriptoKdfDebil { .. }
            | Self::CriptoLongitudInvalida { .. }
            | Self::CriptoAleatoriedad
            | Self::RegistroInmutable { .. }
            | Self::BaseDatosClaveInvalida => CategoriaError::Seguridad,

            Self::AlmacenIo
            | Self::AlmacenFormatoInvalido
            | Self::RelojInvalido
            | Self::BaseDatosMigracion { .. }
            | Self::BaseDatosVersionFutura { .. }
            | Self::BaseDatosError
            | Self::Interno => CategoriaError::Infraestructura,
        }
    }

    /// Indica si reintentar sin cambiar la entrada tiene sentido.
    #[must_use]
    pub const fn es_reintentable(&self) -> bool {
        matches!(
            self,
            Self::AlmacenIo
                | Self::BaseDatosError
                | Self::CriptoCifrado
                | Self::CriptoAleatoriedad
                | Self::Interno
        )
    }

    /// Mensaje legible en español (Cuba) seguro para mostrar en la interfaz.
    #[must_use]
    pub fn mensaje_usuario(&self) -> String {
        self.to_string()
    }

    /// Convierte el error en DTO seguro para UI (`ErrorUsuario`).
    #[must_use]
    pub fn para_usuario(&self) -> ErrorUsuario {
        ErrorUsuario {
            codigo: self.codigo().to_owned(),
            mensaje: self.mensaje_usuario(),
            categoria: self.categoria(),
            reintentable: self.es_reintentable(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// `test:ARQ-08` — cada variante tiene código único estable y mensaje es-CU no vacío.
    #[test]
    fn todas_las_variantes_tienen_codigo_unico_y_mensaje_es_cu() {
        let muestras = vec![
            MIPVentaXError::DesbordamientoMonetario,
            MIPVentaXError::ImporteNegativo,
            MIPVentaXError::ImporteInvalido {
                entrada: "abc".into(),
            },
            MIPVentaXError::DivisionPorCero,
            MIPVentaXError::CantidadInvalida {
                entrada: "1.2345".into(),
            },
            MIPVentaXError::CantidadNoPositiva,
            MIPVentaXError::CantidadNegativa,
            MIPVentaXError::HexInvalido,
            MIPVentaXError::IdentificadorInvalido {
                tipo: "LocalId".into(),
            },
            MIPVentaXError::CampoVacio {
                campo: "nombre".into(),
            },
            MIPVentaXError::CampoDemasiadoLargo {
                campo: "nombre".into(),
                maximo: 80,
            },
            MIPVentaXError::CarnetIdentidadInvalido,
            MIPVentaXError::DatoCobroInvalido {
                campo: "tarjeta".into(),
            },
            MIPVentaXError::RangoFechasInvalido,
            MIPVentaXError::StockInsuficiente {
                producto: "Café".into(),
                disponible: "2".into(),
            },
            MIPVentaXError::VentaSinDetalles,
            MIPVentaXError::TotalInconsistente,
            MIPVentaXError::TransferenciaSinReferencia,
            MIPVentaXError::TurnoYaAbierto,
            MIPVentaXError::TurnoYaCerrado,
            MIPVentaXError::TurnoPendienteConfirmacion,
            MIPVentaXError::TurnoSinSolicitudCierre,
            MIPVentaXError::RecetaDuplicada,
            MIPVentaXError::LocalInactivo,
            MIPVentaXError::LocalInconsistente,
            MIPVentaXError::UltimoLocalActivo,
            MIPVentaXError::PermisoDenegado {
                rol: "Secundaria".into(),
            },
            MIPVentaXError::CriptoCifrado,
            MIPVentaXError::CriptoDescifrado,
            MIPVentaXError::CriptoFirmaInvalida,
            MIPVentaXError::CriptoKdfDebil {
                detalle: "memoria".into(),
            },
            MIPVentaXError::CriptoLongitudInvalida {
                elemento: "clave".into(),
            },
            MIPVentaXError::CriptoAleatoriedad,
            MIPVentaXError::AlmacenIo,
            MIPVentaXError::AlmacenFormatoInvalido,
            MIPVentaXError::RelojInvalido,
            MIPVentaXError::NoEncontrado {
                entidad: "producto".into(),
            },
            MIPVentaXError::RegistroDuplicado {
                detalle: "ci".into(),
            },
            MIPVentaXError::ReferenciaInvalida {
                detalle: "local".into(),
            },
            MIPVentaXError::RegistroInmutable {
                entidad: "auditoria".into(),
            },
            MIPVentaXError::BaseDatosClaveInvalida,
            MIPVentaXError::BaseDatosMigracion { version: 1 },
            MIPVentaXError::BaseDatosVersionFutura {
                encontrada: 9,
                soportada: 1,
            },
            MIPVentaXError::BaseDatosError,
            MIPVentaXError::Interno,
        ];

        let mut codigos = HashSet::new();
        for error in &muestras {
            let dto = error.para_usuario();
            assert!(
                dto.codigo.starts_with("MVX-"),
                "código inválido: {}",
                dto.codigo
            );
            assert!(
                codigos.insert(dto.codigo.clone()),
                "código duplicado: {}",
                dto.codigo
            );
            assert_ne!(dto.mensaje.trim(), "");
        }
        assert_eq!(codigos.len(), muestras.len());
        assert!(MIPVentaXError::AlmacenIo.es_reintentable());
        assert!(!MIPVentaXError::CarnetIdentidadInvalido.es_reintentable());
    }
}
