#!/usr/bin/env python3
"""ARQ-01/03/04/06/07, LIC-02, SEC-07, REG-01..10 — Verificador estático de reglas."""

from __future__ import annotations

import re
import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent

PATRON_FLOAT_RUST = re.compile(r"\b(f32|f64)\b")
PATRON_RELOJ_RUST = re.compile(
    r"\b(Instant::now|SystemTime::now|Utc::now|Local::now|Timestamp::now)\s*\("
)
PATRON_DROP_TABLE_SQL = re.compile(r"\bDROP\s+TABLE\b", re.IGNORECASE)
PATRON_CREATE_TABLE_SQL = re.compile(r"\bCREATE\s+TABLE\b", re.IGNORECASE)
PATRON_LOG_SECRETO = re.compile(
    r"(?:tracing::(?:trace|debug|info|warn|error)|println|eprintln)!\s*\([^)]*"
    r"\b(password|contrasena|secret|private_key|clave_privada|seed_bytes|token_plano)\b",
    re.IGNORECASE,
)
PATRON_CLAVE_PRIVADA_PEM = re.compile(r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----")
PATRON_PERSISTENCIA_UI = re.compile(
    r"\b(androidx\.room|import\s+CoreData|import\s+SwiftData|indexedDB)\b"
)
PATRON_ED25519_UI = re.compile(r"\b(Ed25519|ed25519|Curve25519\.Signing)\b")
PATRON_DINERO_FLOAT_UI = re.compile(
    r"\b(precio|total|subtotal|costo|importe|cambio|fondo)\w*\s*:\s*(Double|Float)\b",
    re.IGNORECASE,
)
PATRON_VERSION_CARGO = re.compile(r'^version\s*=\s*"([^"]+)"', re.MULTILINE)


def quitar_comentarios_linea_rust(linea: str) -> str:
    idx = linea.find("//")
    return linea[:idx] if idx >= 0 else linea


def verificar_repositorio(raiz: Path) -> list[str]:
    errores: list[str] = []

    # DIS-04 / REG-10: una sola versión de producto.
    archivo_version = raiz / "VERSION"
    cargo_toml = raiz / "Cargo.toml"
    if archivo_version.exists() and cargo_toml.exists():
        version_canonica = archivo_version.read_text(encoding="utf-8").strip()
        coincidencia = PATRON_VERSION_CARGO.search(cargo_toml.read_text(encoding="utf-8"))
        if not coincidencia or coincidencia.group(1) != version_canonica:
            encontrada = coincidencia.group(1) if coincidencia else "ausente"
            errores.append(
                f"[DIS-04/REG-10] Cargo.toml version={encontrada!r} != VERSION={version_canonica!r}"
            )

    # Revisión de crates Rust (ARQ-06, ARQ-07, SEC-07, LIC-02).
    crates_dir = raiz / "crates"
    if crates_dir.exists():
        for archivo in sorted(crates_dir.rglob("*.rs")):
            rel = archivo.relative_to(raiz).as_posix()
            es_src = "/src/" in rel
            texto = archivo.read_text(encoding="utf-8")

            if PATRON_CLAVE_PRIVADA_PEM.search(texto):
                errores.append(f"[LIC-02/REG-07] Bloque PRIVATE KEY prohibido en {rel}")

            if not es_src:
                continue

            en_bloque_test = False
            for num, linea in enumerate(texto.splitlines(), start=1):
                if linea.strip().startswith("#[cfg(test)]"):
                    en_bloque_test = True
                codigo = quitar_comentarios_linea_rust(linea)

                # ARQ-06 / REG-02: cero f32/f64 en los crates del núcleo y fachada (producción).
                if not en_bloque_test and (
                    rel.startswith("crates/mipventax-core/")
                    or rel.startswith("crates/mipventax-domain/")
                    or rel.startswith("crates/mipventax-data/")
                    or rel.startswith("crates/mipventax-licencia/")
                    or rel.startswith("crates/mipventax-respaldo/")
                    or rel.startswith("crates/mipventax-multilocal/")
                    or rel.startswith("crates/mipventax-sync/")
                    or rel.startswith("crates/mipventax-ffi/")
                    or rel.startswith("crates/mipventax-tauri/")
                    or rel.startswith("crates/mipventax-cli/")
                ):
                    if PATRON_FLOAT_RUST.search(codigo):
                        errores.append(
                            f"[ARQ-06/REG-02] Punto flotante prohibido en {rel}:{num}: {linea.strip()}"
                        )

                # FFI-09 / SEC-10: cero bloques `unsafe` escritos a mano en la fachada FFI/Tauri/CLI.
                if (
                    not en_bloque_test
                    and (
                        rel.startswith("crates/mipventax-ffi/src/")
                        or rel.startswith("crates/mipventax-tauri/src/")
                        or rel.startswith("crates/mipventax-cli/src/")
                    )
                    and re.search(r"\bunsafe\b", codigo)
                ):
                    errores.append(
                        f"[FFI-09] Código unsafe manual prohibido en {rel}:{num}: {linea.strip()}"
                    )

                # ARQ-02 / ARQ-11: `mipventax-tauri` es fachada delgada; solo llama a `mipventax-ffi`.
                if (
                    not en_bloque_test
                    and rel.startswith("crates/mipventax-tauri/src/")
                    and re.search(
                        r"\b(rusqlite|ed25519_dalek|chacha20poly1305|mipventax_data)\b",
                        codigo,
                    )
                ):
                    errores.append(
                        f"[ARQ-02] mipventax-tauri no puede depender directamente de internals ({rel}:{num}): {linea.strip()}"
                    )

                # LIC-02 / REG-07 / SEC-03: `mipventax-licencia` SOLO verifica; nunca firma.
                if (
                    not en_bloque_test
                    and rel.startswith("crates/mipventax-licencia/src/")
                    and re.search(r"\b(ClaveSecretaEd25519|Signer::sign|SigningKey)\b", codigo)
                ):
                    errores.append(
                        f"[LIC-02/REG-07] Primitiva de firma prohibida en mipventax-licencia ({rel}:{num}): {linea.strip()}"
                    )

                # ARQ-15: prohibido CREATE TABLE ad-hoc en repositorios fuera de migraciones.
                if (
                    not en_bloque_test
                    and rel.startswith("crates/mipventax-data/src/repo/")
                    and PATRON_CREATE_TABLE_SQL.search(codigo)
                ):
                    errores.append(
                        f"[ARQ-15] CREATE TABLE ad-hoc prohibido en {rel}:{num}: {linea.strip()}"
                    )

                # ARQ-07: reloj solo dentro del adaptador SystemClock.
                if (
                    not en_bloque_test
                    and rel != "crates/mipventax-core/src/reloj.rs"
                    and PATRON_RELOJ_RUST.search(codigo)
                ):
                    errores.append(
                        f"[ARQ-07] Uso directo de reloj del sistema en {rel}:{num}: {linea.strip()}"
                    )

                # SEC-07 / REG-04: cero secretos en logs.
                if PATRON_LOG_SECRETO.search(codigo):
                    errores.append(
                        f"[SEC-07/REG-04] Posible secreto en log en {rel}:{num}: {linea.strip()}"
                    )

        # DB-22: prohibido DROP TABLE en migraciones SQL sin respaldo explícito.
        for archivo_sql in sorted(crates_dir.rglob("*.sql")):
            rel_sql = archivo_sql.relative_to(raiz).as_posix()
            texto_sql = archivo_sql.read_text(encoding="utf-8")
            if PATRON_DROP_TABLE_SQL.search(texto_sql):
                errores.append(f"[DB-22] DROP TABLE prohibido en migración {rel_sql}")

    # Revisión de carpetas de UI cuando existan (FAS-07..09): ARQ-01/03/04, LIC-13, DIS-04.
    directorios_ignorados_ui = {
        "node_modules",
        "dist",
        "target",
        ".svelte-kit",
        "playwright-report",
        "test-results",
        "build",
        ".gradle",
        ".build",
        "Generated",
        "MIPVentaX.xcodeproj",
    }
    if archivo_version.exists():
        version_canonica = archivo_version.read_text(encoding="utf-8").strip()
        for ruta_json_rel in ("desktop/package.json", "desktop/src-tauri/tauri.conf.json"):
            ruta_json = raiz / ruta_json_rel
            if ruta_json.exists():
                import json

                data_json = json.loads(ruta_json.read_text(encoding="utf-8"))
                ver = data_json.get("version")
                if ver != version_canonica:
                    errores.append(
                        f"[DIS-04/REG-10] {ruta_json_rel} version={ver!r} != VERSION={version_canonica!r}"
                    )
        ios_plist = raiz / "ios" / "App" / "Info.plist"
        if ios_plist.exists():
            import plistlib

            with ios_plist.open("rb") as fh:
                plist = plistlib.load(fh)
            ver_ios = plist.get("CFBundleShortVersionString")
            if ver_ios != version_canonica:
                errores.append(
                    f"[DIS-04/REG-10] ios/App/Info.plist CFBundleShortVersionString={ver_ios!r} != VERSION={version_canonica!r}"
                )
        pares_ios = (
            ("generated/ios/theme/MIPVentaXTheme.swift", "ios/Sources/MIPVentaXKit/Tema/MIPVentaXTheme.swift", "ARQ-10"),
            (
                "generated/ios/es-CU.lproj/Localizable.strings",
                "ios/Sources/MIPVentaXKit/Resources/es-CU.lproj/Localizable.strings",
                "ARQ-09",
            ),
        )
        for origen_rel, copia_rel, regla in pares_ios:
            origen_p = raiz / origen_rel
            copia_p = raiz / copia_rel
            if origen_p.exists() and copia_p.exists() and origen_p.read_bytes() != copia_p.read_bytes():
                errores.append(f"[{regla}] {copia_rel} difiere de {origen_rel}; resincronizar.")

    tauri_app_src = raiz / "desktop" / "src-tauri" / "src"
    if tauri_app_src.exists():
        for archivo in sorted(tauri_app_src.rglob("*.rs")):
            rel = archivo.relative_to(raiz).as_posix()
            texto = archivo.read_text(encoding="utf-8")
            if PATRON_CLAVE_PRIVADA_PEM.search(texto):
                errores.append(f"[LIC-02/REG-07] Bloque PRIVATE KEY prohibido en {rel}")
            en_bloque_test = False
            for num, linea in enumerate(texto.splitlines(), start=1):
                if linea.strip().startswith("#[cfg(test)]"):
                    en_bloque_test = True
                codigo = quitar_comentarios_linea_rust(linea)
                if not en_bloque_test:
                    if PATRON_FLOAT_RUST.search(codigo):
                        errores.append(
                            f"[ARQ-06/REG-02] Punto flotante prohibido en {rel}:{num}: {linea.strip()}"
                        )
                    if re.search(r"\bunsafe\b", codigo):
                        errores.append(
                            f"[FFI-09] Código unsafe manual prohibido en {rel}:{num}: {linea.strip()}"
                        )
                    if re.search(
                        r"\b(rusqlite|ed25519_dalek|chacha20poly1305|mipventax_data)\b",
                        codigo,
                    ):
                        errores.append(
                            f"[ARQ-02] desktop/src-tauri no puede depender de internals ({rel}:{num}): {linea.strip()}"
                        )
                if PATRON_LOG_SECRETO.search(codigo):
                    errores.append(
                        f"[SEC-07/REG-04] Posible secreto en log en {rel}:{num}: {linea.strip()}"
                    )

    for carpeta_ui in ("android", "ios", "desktop"):
        ruta_ui = raiz / carpeta_ui
        if not ruta_ui.exists():
            continue
        for archivo in sorted(ruta_ui.rglob("*")):
            if any(parte in directorios_ignorados_ui for parte in archivo.relative_to(ruta_ui).parts):
                continue
            if archivo.suffix not in {".kt", ".kts", ".swift", ".ts", ".tsx", ".js", ".svelte", ".vue"}:
                continue
            rel = archivo.relative_to(raiz).as_posix()
            if rel.endswith("cu/mipventax/core/mipventax_ffi.kt") or rel.endswith("ios/Generated/swift/MIPVentaX.swift"):
                continue
            texto = archivo.read_text(encoding="utf-8", errors="ignore")
            if PATRON_PERSISTENCIA_UI.search(texto):
                errores.append(f"[ARQ-04] Persistencia nativa prohibida en UI: {rel}")
            if PATRON_ED25519_UI.search(texto):
                errores.append(f"[LIC-13] Librería Ed25519 prohibida en UI: {rel}")
            if PATRON_DINERO_FLOAT_UI.search(texto):
                errores.append(f"[ARQ-01/ARQ-06] Dinero con Double/Float en UI: {rel}")
            if PATRON_CLAVE_PRIVADA_PEM.search(texto):
                errores.append(f"[LIC-02/REG-07] Clave privada prohibida en UI: {rel}")

    return errores


def main() -> int:
    errores = verificar_repositorio(RAIZ)
    if errores:
        for err in errores:
            print(f"ERROR {err}", file=sys.stderr)
        return 1
    print("OK ARQ/REG/SEC: todas las comprobaciones estáticas pasaron.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
