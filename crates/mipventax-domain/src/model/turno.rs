// DB-08, DB-09, LOC-07, MOD-03
//! Modelos de turno de caja, conteo de billetes `CUP` y movimientos auditados.

use std::collections::BTreeMap;

use mipventax_core::{AppResult, Cup, EntidadId, Instante, LocalId, MIPVentaXError, OperacionId};
use serde::{Deserialize, Serialize};

use crate::validacion::texto_requerido;

const MAX_USUARIO: usize = 80;
const MAX_MOTIVO: usize = 200;

/// Denominaciones oficiales de billetes vigentes en pesos cubanos (`CUP`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum DenominacionCup {
    /// 1 CUP.
    Uno = 1,
    /// 3 CUP.
    Tres = 3,
    /// 5 CUP.
    Cinco = 5,
    /// 10 CUP.
    Diez = 10,
    /// 20 CUP.
    Veinte = 20,
    /// 50 CUP.
    Cincuenta = 50,
    /// 100 CUP.
    Cien = 100,
    /// 200 CUP.
    Doscientos = 200,
    /// 500 CUP.
    Quinientos = 500,
    /// 1000 CUP.
    Mil = 1000,
}

impl DenominacionCup {
    /// Lista ordenada de mayor a menor para el asistente de cierre de caja.
    pub const TODAS_DESC: [Self; 10] = [
        Self::Mil,
        Self::Quinientos,
        Self::Doscientos,
        Self::Cien,
        Self::Cincuenta,
        Self::Veinte,
        Self::Diez,
        Self::Cinco,
        Self::Tres,
        Self::Uno,
    ];

    /// Valor facial en pesos cubanos.
    #[must_use]
    pub const fn pesos(self) -> i64 {
        self as i64
    }

    /// Valor facial en [`Cup`] (centavos).
    #[must_use]
    pub const fn valor_cup(self) -> Cup {
        Cup::desde_centavos((self as i64) * 100)
    }
}

/// Conteo físico ciego de billetes y monedas al cierre del turno (`MOD-03`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ConteoCaja {
    billetes: BTreeMap<DenominacionCup, u32>,
    monedas: Cup,
}

impl ConteoCaja {
    /// Construye un conteo validando que las monedas no sean negativas.
    pub fn nuevo(billetes: BTreeMap<DenominacionCup, u32>, monedas: Cup) -> AppResult<Self> {
        if monedas.es_negativo() {
            return Err(MIPVentaXError::ImporteNegativo);
        }
        Ok(Self { billetes, monedas })
    }

    /// Cantidades contadas por denominación.
    #[must_use]
    pub const fn billetes(&self) -> &BTreeMap<DenominacionCup, u32> {
        &self.billetes
    }

    /// Importe en monedas sueltas.
    #[must_use]
    pub const fn monedas(&self) -> Cup {
        self.monedas
    }

    /// Suma exacta del efectivo contado.
    pub fn total(&self) -> AppResult<Cup> {
        let mut acumulado = self.monedas;
        for (&denom, &cantidad) in &self.billetes {
            let parcial = denom.valor_cup().multiplicar_entero(i64::from(cantidad))?;
            acumulado = acumulado.sumar(parcial)?;
        }
        Ok(acumulado)
    }

    /// Calcula `contado - esperado`: positivo = sobrante, negativo = faltante, cero = cuadrado.
    pub fn diferencia_contra(&self, esperado: Cup) -> AppResult<Cup> {
        self.total()?.restar(esperado)
    }
}

/// Resumen financiero de un turno cerrado (`DB-08`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumenTurno {
    /// Fondo inicial declarado en la apertura.
    pub fondo_inicial: Cup,
    /// Total cobrado en efectivo.
    pub ventas_efectivo: Cup,
    /// Total cobrado por transferencia.
    pub ventas_transferencia: Cup,
    /// Entradas manuales de efectivo registradas.
    pub entradas_caja: Cup,
    /// Salidas/extracciones de efectivo registradas.
    pub salidas_caja: Cup,
    /// Cantidad de ventas registradas en el turno.
    pub cantidad_ventas: u64,
}

impl ResumenTurno {
    /// Efectivo esperado en caja (`fondo + ventas_efectivo + entradas - salidas`).
    pub fn efectivo_esperado(&self) -> AppResult<Cup> {
        self.fondo_inicial
            .sumar(self.ventas_efectivo)?
            .sumar(self.entradas_caja)?
            .restar(self.salidas_caja)
    }

    /// Total vendido (`efectivo + transferencia`).
    pub fn total_ventas(&self) -> AppResult<Cup> {
        self.ventas_efectivo.sumar(self.ventas_transferencia)
    }
}

/// Turno de caja asociado a un único local (`DB-08`, `LOC-07`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turno {
    id: EntidadId,
    local_id: LocalId,
    abierto_en: Instante,
    cerrado_en: Option<Instante>,
    abierto_por: String,
    cerrado_por: Option<String>,
    fondo_inicial: Cup,
    resumen: Option<ResumenTurno>,
    conteo: Option<ConteoCaja>,
}

impl Turno {
    /// Abre un nuevo turno con fondo inicial `>= 0`.
    pub fn abrir(
        id: EntidadId,
        local_id: LocalId,
        abierto_en: Instante,
        abierto_por: &str,
        fondo_inicial: Cup,
    ) -> AppResult<Self> {
        if fondo_inicial.es_negativo() {
            return Err(MIPVentaXError::ImporteNegativo);
        }
        Ok(Self {
            id,
            local_id,
            abierto_en,
            cerrado_en: None,
            abierto_por: texto_requerido(abierto_por, "abierto por", MAX_USUARIO)?,
            cerrado_por: None,
            fondo_inicial,
            resumen: None,
            conteo: None,
        })
    }

    /// Cierra un turno abierto devolviendo una nueva instancia inmutable.
    pub fn cerrar(
        &self,
        cerrado_en: Instante,
        cerrado_por: &str,
        resumen: ResumenTurno,
        conteo: ConteoCaja,
    ) -> AppResult<Self> {
        if self.cerrado_en.is_some() {
            return Err(MIPVentaXError::TurnoYaCerrado);
        }
        if cerrado_en < self.abierto_en {
            return Err(MIPVentaXError::RangoFechasInvalido);
        }
        // Verifica que el conteo no desborde al cerrar.
        let _ = conteo.total()?;
        let _ = resumen.efectivo_esperado()?;
        let mut cerrado = self.clone();
        cerrado.cerrado_en = Some(cerrado_en);
        cerrado.cerrado_por = Some(texto_requerido(cerrado_por, "cerrado por", MAX_USUARIO)?);
        cerrado.resumen = Some(resumen);
        cerrado.conteo = Some(conteo);
        Ok(cerrado)
    }

    /// Identificador del turno.
    #[must_use]
    pub const fn id(&self) -> &EntidadId {
        &self.id
    }

    /// Local propietario (`LOC-07`).
    #[must_use]
    pub const fn local_id(&self) -> &LocalId {
        &self.local_id
    }

    /// Indica si el turno continúa abierto.
    #[must_use]
    pub const fn esta_abierto(&self) -> bool {
        self.cerrado_en.is_none()
    }

    /// Instante de apertura UTC.
    #[must_use]
    pub const fn abierto_en(&self) -> Instante {
        self.abierto_en
    }

    /// Instante de cierre UTC si ya fue cerrado.
    #[must_use]
    pub const fn cerrado_en(&self) -> Option<Instante> {
        self.cerrado_en
    }

    /// Usuario que abrió el turno.
    #[must_use]
    pub fn abierto_por(&self) -> &str {
        &self.abierto_por
    }

    /// Usuario que cerró el turno.
    #[must_use]
    pub fn cerrado_por(&self) -> Option<&str> {
        self.cerrado_por.as_deref()
    }

    /// Fondo inicial en CUP.
    #[must_use]
    pub const fn fondo_inicial(&self) -> Cup {
        self.fondo_inicial
    }

    /// Resumen de cierre si el turno está cerrado.
    #[must_use]
    pub const fn resumen(&self) -> Option<&ResumenTurno> {
        self.resumen.as_ref()
    }

    /// Conteo de billetes de cierre si el turno está cerrado.
    #[must_use]
    pub const fn conteo(&self) -> Option<&ConteoCaja> {
        self.conteo.as_ref()
    }
}

/// Tipo de movimiento auditado de caja (`DB-09`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TipoMovimientoCaja {
    /// Ingreso de efectivo al fondo.
    Entrada,
    /// Extracción/gasto en efectivo.
    Salida,
    /// Corrección auditada vinculada a una venta.
    CorreccionVenta,
}

/// Movimiento de caja append-only con motivo obligatorio (`DB-09`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovimientoCaja {
    id: EntidadId,
    operacion_id: OperacionId,
    local_id: LocalId,
    turno_id: EntidadId,
    tipo: TipoMovimientoCaja,
    importe: Cup,
    motivo: String,
    creado_en: Instante,
}

impl MovimientoCaja {
    /// Crea un movimiento exigiendo `importe > 0` (salvo correcciones que pueden tener signo != 0)
    /// y `motivo` no vacío.
    #[allow(clippy::too_many_arguments)]
    pub fn nuevo(
        id: EntidadId,
        operacion_id: OperacionId,
        local_id: LocalId,
        turno_id: EntidadId,
        tipo: TipoMovimientoCaja,
        importe: Cup,
        motivo: &str,
        creado_en: Instante,
    ) -> AppResult<Self> {
        if importe.es_cero() {
            return Err(MIPVentaXError::CantidadNoPositiva);
        }
        if tipo != TipoMovimientoCaja::CorreccionVenta && importe.es_negativo() {
            return Err(MIPVentaXError::ImporteNegativo);
        }
        Ok(Self {
            id,
            operacion_id,
            local_id,
            turno_id,
            tipo,
            importe,
            motivo: texto_requerido(motivo, "motivo del movimiento", MAX_MOTIVO)?,
            creado_en,
        })
    }

    /// Identificador del movimiento.
    #[must_use]
    pub const fn id(&self) -> &EntidadId {
        &self.id
    }

    /// Identificador de idempotencia.
    #[must_use]
    pub const fn operacion_id(&self) -> &OperacionId {
        &self.operacion_id
    }

    /// Local propietario.
    #[must_use]
    pub const fn local_id(&self) -> &LocalId {
        &self.local_id
    }

    /// Turno asociado.
    #[must_use]
    pub const fn turno_id(&self) -> &EntidadId {
        &self.turno_id
    }

    /// Tipo de movimiento.
    #[must_use]
    pub const fn tipo(&self) -> TipoMovimientoCaja {
        self.tipo
    }

    /// Importe del movimiento.
    #[must_use]
    pub const fn importe(&self) -> Cup {
        self.importe
    }

    /// Motivo registrado.
    #[must_use]
    pub fn motivo(&self) -> &str {
        &self.motivo
    }

    /// Fecha UTC de creación.
    #[must_use]
    pub const fn creado_en(&self) -> Instante {
        self.creado_en
    }
}
