# AGENTS.md — Convenciones de ingeniería de MIPVentaX

Antes de diseñar o modificar código, lee `mipventax-spec.md`, `SKILL.md` y `design-system.md`.

## Reglas no negociables
- **USE-01..09:** Requisitos atómicos; citar IDs (`// ARQ-06`, `test:TST-03`) en código, tests y commits.
- **USE-04 / REG-12:** Toda fila marcada `⚠ DECISIÓN` requiere confirmación explícita del dueño antes de implementar la fase que la toca (ver `docs/decisiones.md`).
- **USE-07:** Idioma de producto, mensajes al usuario, identificadores y comentarios técnicos en **español (Cuba)** (salvo nombres exactos fijados por la spec).
- **ARQ-01 / REG-01:** Toda regla de negocio, dinero, persistencia, cifrado, licencia, respaldo, sync y multi-local vive en `crates/` (Rust).
- **ARQ-06 / REG-02:** Dinero exclusivamente con `mipventax_core::Cup` (`i64` en centavos CUP) y `Cantidad` (escala 3). Cero `f32`/`f64`.
- **ARQ-07:** Reloj siempre inyectado vía `Clock` (`SystemClock` en producción, `FixedClock` en tests). Zona `America/Havana`.
- **ARQ-08 / REG-11:** Errores tipados en `MIPVentaXError` con `codigo` estable y mensaje humano es-CU. Sin `unwrap()`, `expect()` ni `panic!()` en producción.
- **ARQ-09 / REG-03:** Textos de UI solo desde `shared/i18n/strings.es-CU.json` vía `python3 tools/generar_i18n.py`.
- **ARQ-10:** Tokens visuales solo desde `shared/design/tokens.json` vía `python3 tools/generar_tokens.py` y respetando `design-system.md`.
- **ARQ-14 / REG-13:** Toda entidad de negocio incluye `local_id: LocalId` obligatorio.
- **LIC-01 / LIC-02 / REG-07 / REG-15:** El generador de licencias y su clave privada viven **fuera** de este repositorio. La app solo verifica.
- **SEC-07 / REG-04:** Cero secretos ni PII en logs. Los tipos de clave redactan `Debug` y limpian memoria con `zeroize`.
- **DIS-04 / REG-10:** Una sola versión de producto definida en `VERSION`.

## Verificación obligatoria antes de cerrar una iteración
```bash
python3 tools/generar_i18n.py --verificar
python3 tools/generar_tokens.py --verificar
python3 tools/verificar_arquitectura.py
python3 -m unittest discover -s tools -p 'test_*.py'
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
```
