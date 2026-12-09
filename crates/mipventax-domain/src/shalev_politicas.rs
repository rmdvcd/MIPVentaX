//! Políticas de integridad, licencias, FEFO, conversión de roles e idempotencia
//! reutilizadas de la auditoría de Shalev (`rmdvcd/Shalev`).

use serde::{Deserialize, Serialize};

/// Resultado de validar una referencia de transferencia (`Punto 1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResultadoReferenciaCobro {
    Valida,
    RechazadaDuplicadaLocal,
    MarcadaParaRevisionSync,
}

/// Rechaza referencias repetidas en ventas locales válidas; en ventas offline
/// recibidas por sincronización las marca para revisión sin descartarlas.
#[must_use]
pub fn validar_referencia_transferencia(
    referencia: &str,
    referencias_existentes: &[String],
    es_sync_offline: bool,
) -> ResultadoReferenciaCobro {
    let ref_norm = referencia.trim();
    if ref_norm.is_empty() {
        return ResultadoReferenciaCobro::Valida;
    }
    let duplicada = referencias_existentes
        .iter()
        .any(|r| r.trim().eq_ignore_ascii_case(ref_norm));
    if !duplicada {
        ResultadoReferenciaCobro::Valida
    } else if es_sync_offline {
        ResultadoReferenciaCobro::MarcadaParaRevisionSync
    } else {
        ResultadoReferenciaCobro::RechazadaDuplicadaLocal
    }
}

/// Revalida dentro del commit que los precios del carrito coincidan con los vigentes.
#[must_use]
pub fn revalidar_precios_en_commit(
    precios_carrito: &[(String, i64)],
    precios_vigentes: &[(String, i64)],
) -> bool {
    precios_carrito.iter().all(|(id, precio_carrito)| {
        precios_vigentes
            .iter()
            .find(|(vid, _)| vid == id)
            .is_some_and(|(_, precio_vigente)| precio_vigente == precio_carrito)
    })
}

/// Regla `S3` (`Absorbed`): preserva la licencia de mayor cobertura si la nueva no extiende el vencimiento.
#[must_use]
pub fn es_renovacion_dominada(vence_actual_ms: i64, vence_nueva_ms: i64) -> bool {
    vence_nueva_ms <= vence_actual_ms
}

/// Regla `S4` (`CLOCK_SKEW`): permite recuperar `ClockTampered` cuando el reloj vuelve a estar en rango.
#[must_use]
pub fn puede_recuperar_clock_tampered(
    ultimo_epoch_ms: i64,
    epoch_actual_ms: i64,
    tolerancia_ms: i64,
) -> bool {
    epoch_actual_ms + tolerancia_ms >= ultimo_epoch_ms
}

/// Regla de conversión Principal -> Secundaria (`Punto 4`).
#[must_use]
pub fn puede_convertir_a_secundaria(
    tiene_respaldo_registrado: bool,
    es_primer_vinculo_sin_empleados: bool,
) -> bool {
    tiene_respaldo_registrado || es_primer_vinculo_sin_empleados
}

/// Verifica tamaño y SHA-256 de una copia remota autorizada de BD (`Punto 4`).
#[must_use]
pub fn verificar_copia_remota_sha256(
    tamano_esperado: u64,
    tamano_recibido: u64,
    sha256_esperado: &str,
    sha256_recibido: &str,
) -> bool {
    tamano_esperado > 0
        && tamano_esperado == tamano_recibido
        && !sha256_esperado.is_empty()
        && sha256_esperado.eq_ignore_ascii_case(sha256_recibido)
}

/// Lote de inventario para asignación contable FEFO (`Punto 5`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoteFefo {
    pub lote_id: String,
    pub caducidad_epoch_ms: i64,
    pub disponible_milesimas: i64,
}

/// Asigna salidas por FEFO contable (primero el lote con caducidad más próxima).
#[must_use]
pub fn asignar_salida_fefo(
    lotes: &[LoteFefo],
    cantidad_milesimas: i64,
) -> Vec<(String, i64)> {
    if cantidad_milesimas <= 0 {
        return Vec::new();
    }
    let mut ordenados = lotes.to_vec();
    ordenados.sort_by_key(|l| l.caducidad_epoch_ms);
    let mut restante = cantidad_milesimas;
    let mut asignados = Vec::new();
    for lote in ordenados {
        if restante <= 0 {
            break;
        }
        if lote.disponible_milesimas <= 0 {
            continue;
        }
        let tomar = restante.min(lote.disponible_milesimas);
        asignados.push((lote.lote_id, tomar));
        restante -= tomar;
    }
    asignados
}

/// Clave idempotente durable para recuperación de comandos remotos (`Punto 6`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaveIdempotenteRemota {
    pub clave: String,
    pub confirmada: bool,
}

impl ClaveIdempotenteRemota {
    #[must_use]
    pub fn nueva(clave: impl Into<String>) -> Self {
        Self {
            clave: clave.into(),
            confirmada: false,
        }
    }

    pub fn marcar_confirmada(&mut self) {
        self.confirmada = true;
    }

    #[must_use]
    pub fn debe_reintentar(&self) -> bool {
        !self.confirmada
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prueba_referencia_duplicada_local_vs_sync() {
        let existentes = vec!["TX-100".to_owned()];
        assert_eq!(
            validar_referencia_transferencia("tx-100", &existentes, false),
            ResultadoReferenciaCobro::RechazadaDuplicadaLocal
        );
        assert_eq!(
            validar_referencia_transferencia("tx-100", &existentes, true),
            ResultadoReferenciaCobro::MarcadaParaRevisionSync
        );
        assert_eq!(
            validar_referencia_transferencia("TX-200", &existentes, false),
            ResultadoReferenciaCobro::Valida
        );
    }

    #[test]
    fn prueba_fefo_ordena_por_caducidad() {
        let lotes = vec![
            LoteFefo {
                lote_id: "L2".to_owned(),
                caducidad_epoch_ms: 2000,
                disponible_milesimas: 5000,
            },
            LoteFefo {
                lote_id: "L1".to_owned(),
                caducidad_epoch_ms: 1000,
                disponible_milesimas: 3000,
            },
        ];
        let res = asignar_salida_fefo(&lotes, 4000);
        assert_eq!(
            res,
            vec![("L1".to_owned(), 3000), ("L2".to_owned(), 1000)]
        );
    }
}
