# Registro de decisiones (`⚠ DECISIÓN` — Anexo B / Tabla 18)

Control de decisiones vinculantes según `USE-04`, `USE-08` y `REG-12`.

## Estado de las 10 decisiones

| ID | Fase que toca | Decisión | Estado | Resolución del dueño | Fecha |
|---|---|---|---|---|---|
| `DB-22` | FAS-02 | ¿Compatibilidad con migraciones v5–v21 o esquema limpio? | ✅ | **Esquema limpio desde v1** (se rompe explícitamente compatibilidad con v5–v21 y se definen vectores golden nuevos para codec GL/licencia, al no existir código Kotlin/Room en este checkout). | 2026-12-06 |
| `LIC-04` | FAS-03 | Catálogo final de tipos de licencia (`MENSUAL`, `TRIMESTRAL`, `ANUAL`, `PERPETUA` y duración `n` del `Trial`) | ⬜ | Pendiente | — |
| `LIC-17` | FAS-03 | ¿Licencia por dispositivo o cubre N secundarias? (consolidada con `USR-09`) | ⬜ | Pendiente | — |
| `LIC-18` | FAS-03 | ¿Generador externo de licencias en CLI, GUI o ambos? | ⬜ | Pendiente | — |
| `ARQ-16` | FAS-07 | Framework del frontend Tauri (`React` / `Svelte` / `Solid` / `Vue`) | ⬜ | Pendiente | — |
| `ARQ-17` | FAS-07 / FAS-11 | ¿El escritorio puede crear hotspot o solo unirse a WiFi? *(Nota: `SYN-02` ya afirma «En desktop, solo WiFi».)* | ⬜ | Pendiente | — |
| `DIS-03` | FAS-09 | Distribución iOS (`App Store` / `TestFlight` / `enterprise` / `side-load`) | ⬜ | Pendiente | — |
| `SYN-04` | FAS-11 | ¿Relay por datos móviles en MVP o fase 2? | ⬜ | Pendiente | — |
| `SYN-13` | FAS-11 | Política de conflictos de sync (`last-write-wins` / gana el principal / merge por dominio — `ipv-pos.md` recomienda eventos inmutables + idempotencia + regla explícita de stock negativo/conteo) | ⬜ | Pendiente | — |
| `USR-08` | FAS-11 | ¿Puede una secundaria abrir turno sin conexión al principal? | ⬜ | Pendiente | — |

## Observaciones menores detectadas en `mipventax-spec.md`

1. **`ARQ-17` vs `SYN-02`:** `ARQ-17` deja abierto si desktop puede crear hotspot, mientras `SYN-02` afirma «En desktop, solo WiFi». Confirmar antes de `FAS-07`/`FAS-11`.
2. **`USR-09` y `LIC-17`:** cubren la misma pregunta; consolidadas en `LIC-17`.
3. **`ARQ-11` en Tabla 18:** en `FAS-06` aparece rotulada como «Tauri como fachada delgada» y en `FAS-10` como «Simetría de plataformas (mismo binario, roles en runtime)» (definición original en Tabla 1).
4. **`UI-13` vs `SKILL.md` §1.3 / `errata-sources.md` #1:** `UI-13` exige `≥ 48 dp/pt`; en iOS HIG el mínimo oficial es `44×44 pt`. En `tokens.json` se fija `48 pt` para satisfacer `UI-13` y superar HIG simultáneamente.
5. **`DB-02`/`DB-03` vs `ipv-pos.md` §8.3:** se concilia manteniendo `MovimientoStock` (*libro mayor* append-only con `operacion_id` único) y `cantidad` como proyección transaccional actualizada atómicamente en `FAS-02`.
6. **`go.md`:** está presente en el repositorio como parte de la super-skill `product-craft`, pero no aplica a MIPVentaX (stack Rust + Tauri 2 + Kotlin/Compose + SwiftUI).
7. **Avisos RustSec auditados por `cargo-deny` en `FAS-01` (documentados en `deny.toml`, remediación programada al abrir `FAS-02` junto con la regeneración de `Cargo.lock`):**
   - `RUSTSEC-2026-0620` (`curve25519-dalek 4.1.3` vía `ed25519-dalek 2.2.0`, 2026-11-29): bug aritmético en el backend AVX-512. **Mitigado** en `FAS-01`: para `4.0.0–4.1.3`, RustSec confirma que el backend AVX-512 solo se activa con `rustc` *nightly* (y MIPVentaX fija `rustc 1.100.1` *stable* en `rust-toolchain.toml`). Actualizar a `ed25519-dalek 3.0.0` (`curve25519-dalek >= 5.1.0`) en `FAS-02`.
   - `RUSTSEC-2026-0543` (`chrono`) y `RUSTSEC-2026-0555` (`chrono-tz`, 2026-09-14): avisos informativos `unmaintained` (0 CVEs). Ambos crates están encapsulados únicamente en `crates/mipventax-core/src/reloj.rs` (sin fugas en la API pública, `ARQ-02`); migrar a `jiff 1.1.x` (con `tzdb` embebida para `America/Havana` offline) en `FAS-02`.
