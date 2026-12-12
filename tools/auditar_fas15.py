#!/usr/bin/env python3
"""FAS-15: Auditoría automatizada de DIS-04 (versión única) y SEC-07 (0 secretos en logs)."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def verificar_dis04() -> str:
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'^version\s*=\s*"([^"]+)"', cargo, re.MULTILINE)
    if not m:
        raise RuntimeError("No se encontró version en Cargo.toml")
    ver_cargo = m.group(1)

    pkg = json.loads((ROOT / "desktop/package.json").read_text(encoding="utf-8"))["version"]
    tauri = json.loads((ROOT / "desktop/src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"]
    web = (ROOT / "website/index.html").read_text(encoding="utf-8")
    if pkg != ver_cargo or tauri != ver_cargo or f"v{ver_cargo}" not in web:
        raise RuntimeError(f"DIS-04 desalineado: Cargo={ver_cargo}, pkg={pkg}, tauri={tauri}")
    return ver_cargo


def verificar_sec07() -> None:
    patron_log = re.compile(r"(println!|eprintln!|tracing::info!|Log\.d\(|NSLog\()")
    patron_secreto = re.compile(r"(clave_bd_hex|password|secret_key|private_key)", re.IGNORECASE)
    for carpeta in ["crates", "android/app/src/main", "ios/Sources"]:
        base = ROOT / carpeta
        if not base.exists():
            continue
        for ruta in base.rglob("*"):
            if ruta.suffix not in {".rs", ".kt", ".swift"}:
                continue
            for idx, linea in enumerate(ruta.read_text(encoding="utf-8", errors="ignore").splitlines(), 1):
                if patron_log.search(linea) and patron_secreto.search(linea):
                    raise RuntimeError(f"SEC-07 posible secreto en log: {ruta}:{idx}")


def verificar_rust_unsafe() -> None:
    crates_seguros = [
        "mipventax-core",
        "mipventax-crypto",
        "mipventax-data",
        "mipventax-domain",
        "mipventax-licencia",
        "mipventax-multilocal",
        "mipventax-respaldo",
        "mipventax-sync",
    ]
    for crate in crates_seguros:
        lib_rs = ROOT / "crates" / crate / "src" / "lib.rs"
        if not lib_rs.exists() or "#![forbid(unsafe_code)]" not in lib_rs.read_text(encoding="utf-8"):
            raise RuntimeError(f"rust.md: falta #![forbid(unsafe_code)] en {lib_rs}")


def main() -> int:
    ver = verificar_dis04()
    verificar_sec07()
    verificar_rust_unsafe()
    print(f"OK FAS-15 + Skills: DIS-04 ({ver}), SEC-07 (0 secretos en logs) y rust.md (#![forbid(unsafe_code)]) verificados.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
