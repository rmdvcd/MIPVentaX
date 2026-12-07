//! Punto de entrada de `mipventax-cli` (`RUST-11`, excluida del bundler de producción).
#![forbid(unsafe_code)]
#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use mipventax_cli::{ejecutar_dump, ejecutar_seed, ejecutar_sync_sim, ejecutar_vectors};

#[derive(Debug, Parser)]
#[command(
    name = "mipventax-cli",
    version,
    about = "Herramienta de desarrollo MIPVentaX (seed, dump, vectors, sync-sim)"
)]
struct Cli {
    #[command(subcommand)]
    comando: Subcomando,
}

#[derive(Debug, Subcommand)]
enum Subcomando {
    /// Crea y puebla una base `SQLCipher` de desarrollo con 3 locales cubanos.
    Seed {
        /// Ruta del archivo `.db` a crear o abrir.
        #[arg(long)]
        bd: PathBuf,
        /// Clave AES-256 en 64 hex (o variable de entorno `MIPVENTAX_DEV_KEY`).
        #[arg(long, env = "MIPVENTAX_DEV_KEY")]
        clave_hex: String,
    },
    /// Inspecciona una base `SQLCipher` e imprime resumen JSON seguro (sin claves).
    Dump {
        /// Ruta del archivo `.db` existente.
        #[arg(long)]
        bd: PathBuf,
        /// Clave AES-256 en 64 hex (o variable de entorno `MIPVENTAX_DEV_KEY`).
        #[arg(long, env = "MIPVENTAX_DEV_KEY")]
        clave_hex: String,
    },
    /// Verifica byte a byte los vectores golden (`dinero`, `crypto`, `licencia`, `respaldo`).
    Vectors {
        /// Directorio de vectores golden (por defecto `tests/golden`).
        #[arg(long, default_value = "tests/golden")]
        dir: PathBuf,
    },
    /// Ejecuta simulación determinista multi-local de sincronización (hotspot/`Wi-Fi`/dedupe).
    SyncSim {
        /// Nombre del escenario a simular (`hotspot-reconexion`, `wifi-lan`, etc.).
        #[arg(long, default_value = "hotspot-reconexion")]
        escenario: String,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let res: Result<String, String> = match cli.comando {
        Subcomando::Seed { bd, clave_hex } => ejecutar_seed(&bd, &clave_hex)
            .await
            .and_then(|r| serde_json::to_string_pretty(&r).map_err(|e| e.to_string())),
        Subcomando::Dump { bd, clave_hex } => ejecutar_dump(&bd, &clave_hex)
            .await
            .and_then(|r| serde_json::to_string_pretty(&r).map_err(|e| e.to_string())),
        Subcomando::Vectors { dir } => ejecutar_vectors(&dir)
            .and_then(|r| serde_json::to_string_pretty(&r).map_err(|e| e.to_string())),
        Subcomando::SyncSim { escenario } => ejecutar_sync_sim(&escenario)
            .map_err(|e| e.to_string())
            .and_then(|r| serde_json::to_string_pretty(&r).map_err(|e| e.to_string())),
    };

    match res {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
