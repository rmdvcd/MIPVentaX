//! Pruebas de humo de los 4 subcomandos de `mipventax-cli` (`RUST-11`, `TST-04`).
// test:RUST-11, test:TST-04
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use mipventax_cli::{ejecutar_dump, ejecutar_seed, ejecutar_sync_sim, ejecutar_vectors};
use mipventax_ffi::generar_clave_bd_hex;

/// `test:RUST-11` — verifica `seed`, `dump`, `vectors` y `sync-sim`.
#[tokio::test]
async fn cli_cuatro_subcomandos_ok() {
    let tmp = tempfile::tempdir().unwrap();
    let ruta = tmp.path().join("demo.db");
    let clave = generar_clave_bd_hex().unwrap();

    // 1. seed
    let seed = ejecutar_seed(&ruta, &clave).await.unwrap();
    assert_eq!(seed.locales_creados.len(), 3);
    assert_eq!(seed.ventas_creadas, 3);
    // 2*(120 + 145 + 110) CUP = 750.00 CUP = 75_000 centavos.
    assert_eq!(seed.total_consolidado_centavos, 75_000);

    // 2. dump (nunca expone la clave)
    let dump = ejecutar_dump(&ruta, &clave).await.unwrap();
    assert_eq!(dump.locales_activos, 3);
    assert_eq!(dump.ventas_total_centavos, 75_000);
    assert_eq!(dump.turnos_abiertos, 3);
    let dump_json = serde_json::to_string(&dump).unwrap();
    assert!(!dump_json.contains(&clave));

    // 3. vectors
    let dir_golden = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("tests")
        .join("golden");
    let vecs = ejecutar_vectors(&dir_golden).unwrap();
    assert_eq!(vecs.archivos_verificados.len(), 4);
    assert!(vecs.comprobaciones_ok >= 4);

    // 4. sync-sim
    let sim = ejecutar_sync_sim("hotspot-reconexion").unwrap();
    assert_eq!(sim.comandos_aceptados, 3);
    assert_eq!(sim.duplicados_descartados, 2);
    assert_eq!(sim.cruces_rechazados, 1);
}
