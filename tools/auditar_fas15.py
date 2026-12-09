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
    if pkg != ver_cargo or tauri != ver_cargo:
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


def main() -> int:
    ver = verificar_dis04()
    verificar_sec07()
    print(f"OK FAS-15: DIS-04 versión única ({ver}) y SEC-07 (0 secretos en logs) verificados.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
