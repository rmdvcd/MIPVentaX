# Registro de decisiones (`⚠ DECISIÓN` — Anexo B / Tabla 18)

Control de decisiones vinculantes según `USE-04`, `USE-08` y `REG-12`. **Las 10 decisiones previas cuentan con resolución del dueño** (con matices técnicos documentados en la sección de notas para `ARQ-16`, `ARQ-17` y `DIS-03`).

## Estado de las 10 decisiones

| ID | Fase que toca | Decisión | Estado | Resolución del dueño | Fecha |
|---|---|---|---|---|---|
| `DB-22` | FAS-02 | ¿Compatibilidad con migraciones v5–v21 o esquema limpio? | ✅ | **Esquema limpio desde v1** (se rompe explícitamente compatibilidad con v5–v21 y se definen vectores golden nuevos para codec GL/licencia, al no existir código Kotlin/Room en este checkout). | 2026-12-06 |
| `LIC-04` | FAS-03 | Catálogo final de tipos de licencia (`MENSUAL`, `TRIMESTRAL`, `ANUAL`, `PERPETUA` y duración `n` del `Trial`) | ✅ | **`MENSUAL`, `TRIMESTRAL`, `ANUAL`, `PERPETUA`**, con duración del **`Trial` = 15 días**. | 2026-12-06 |
| `LIC-17` | FAS-03 | ¿Licencia por dispositivo o cubre N secundarias? (consolidada con `USR-09`) | ✅ | **La licencia del Principal cubre todas las secundarias** (sin límite fijo); la app puede usarse **sin licencia propia en modo `Secundaria`** vinculada a un Principal licenciado. | 2026-12-06 |
| `LIC-18` | FAS-03 | ¿Generador externo de licencias en CLI, GUI o ambos? | ✅ | **App Android en Kotlin privada**, de uso exclusivo del dueño en su móvil, **estrictamente separada** del repositorio/bundler cliente (`REG-07`, `REG-15`). | 2026-12-06 |
| `ARQ-16` | FAS-07 | Framework del frontend Tauri (`React` / `Svelte` / `Solid` / `Vue`) | ✅ | Delegado al más conveniente en compatibilidad, rendimiento y fluidez/personalización de UI → **propuesta adoptada: `Svelte 5` + TypeScript + Vite** *(ver nota #8; reversible antes de `FAS-07` si se prefiere `React 19`)*. | 2026-12-06 |
| `ARQ-17` | FAS-07 / FAS-11 | ¿El escritorio puede crear hotspot o solo unirse a WiFi? | ✅ 🔁 | **Ambos** (crear hotspot y unirse a WiFi). **Desviación `🔁` sobre `SYN-02`** (que indicaba «En desktop, solo WiFi»); sujeto a capacidades de cada SO *(ver nota #1)*. | 2026-12-06 |
| `DIS-03` | FAS-09 | Distribución iOS (`App Store` / `TestFlight` / `enterprise` / `side-load`) | 🟡 | **Mediante un sitio web propio** que se implementará después para promocionar y distribuir las apps. *(Ver nota #9 sobre las restricciones de firma de Apple para `.ipa` fuera de la UE: requiere definir mecanismo de firma/enlace en `FAS-09`.)* | 2026-12-06 |
| `SYN-04` | FAS-11 | ¿Relay por datos móviles en MVP o fase 2? | ✅ | **Sí**, incluido en el MVP (`FAS-11`+, extremo a extremo cifrado sobre el mismo protocolo de comandos firmados). | 2026-12-06 |
| `SYN-13` | FAS-11 | Política de conflictos de sync | ✅ | **El usuario de la app Principal determina** (resolución asistida / autoridad del Principal); **de lo contrario, *last-write-wins* (`LWW`)**. Los registros contables (`Venta`, `MovimientoStock`, `MovimientoCaja`, `RegistroAuditoria`) siguen siendo *append-only* con `operacion_id` único para no perder eventos; el conflicto aplica a campos mutables (catálogo, precios, datos de perfil/cliente). | 2026-12-06 |
| `USR-08` | FAS-11 | ¿Puede una secundaria abrir turno sin conexión al principal? | ✅ | **Sí**, puede abrir turno offline, **pero necesita confirmación del Principal para cerrar turno** (requiere estado intermedio de cierre pendiente en `Turno` y flujo de aprobación en `FAS-02`/`FAS-11`). | 2026-12-06 |

## Observaciones y restricciones técnicas

1. **`ARQ-17` vs `SYN-02` (resuelta con desviación `🔁`):** El dueño confirmó **ambos** (hotspot + WiFi en escritorio), sustituyendo la frase «En desktop, solo WiFi» de `SYN-02`. Restricciones de SO a cubrir en `FAS-11`:
   - **Windows 10/11:** hotspot programático vía API WinRT (`NetworkOperatorTetheringManager` / `WiFiDirect`).
   - **Linux:** hotspot programático vía NetworkManager (`nmcli` / D-Bus, requiere permisos de red/Polkit).
   - **macOS:** Apple no expone API pública sin privilegios para activar *Compartir Internet* (hotspot WiFi) desde la app; se guiará al usuario con flujo asistido hacia Ajustes del Sistema y se aceptará conexión WiFi/LAN existente.
2. **`USR-09` y `LIC-17`:** consolidadas en `LIC-17` (licencia del Principal cubre todas las secundarias; detalle operativo a precisar en `FAS-03`/`FAS-11`: ventana de gracia offline para una secundaria ya vinculada cuando pierde contacto temporal con el Principal).
3. **`ARQ-11` en Tabla 18:** en `FAS-06` aparece rotulada como «Tauri como fachada delgada» y en `FAS-10` como «Simetría de plataformas (mismo binario, roles en runtime)» (definición original en Tabla 1).
4. **`UI-13` vs `SKILL.md` §1.3 / `errata-sources.md` #1:** `UI-13` exige `≥ 48 dp/pt`; en iOS HIG el mínimo oficial es `44×44 pt`. En `tokens.json` se fija `48 pt` para satisfacer `UI-13` y superar HIG simultáneamente.
5. **`DB-02`/`DB-03` vs `ipv-pos.md` §8.3:** se concilia manteniendo `MovimientoStock` (*libro mayor* append-only con `operacion_id` único) y `cantidad` como proyección transaccional actualizada atómicamente en `FAS-02`.
6. **`go.md`:** está presente en el repositorio como parte de la super-skill `product-craft`, pero no aplica a MIPVentaX (stack Rust + Tauri 2 + Kotlin/Compose + SwiftUI).
7. **Avisos RustSec auditados por `cargo-deny` — RESUELTOS en `FAS-02` (`deny.toml` con `ignore = []`):**
   - `RUSTSEC-2026-0620` (`curve25519-dalek 4.1.3` vía `ed25519-dalek 2.2.0`): cerrado al actualizar a `ed25519-dalek 3.0.0` (`curve25519-dalek >= 5.1.0`).
   - `RUSTSEC-2026-0543` (`chrono`) y `RUSTSEC-2026-0555` (`chrono-tz`): cerrados al migrar `crates/mipventax-core/src/reloj.rs` a `jiff 1.1.0` (`tzdb-bundle-always` para `America/Havana` offline).
   - `RUSTSEC-2026-0459` / `RUSTSEC-2026-0502` (`CVE-2026-119375` en SQLite/SQLCipher): prevenido desde el inicio al fijar `rusqlite 0.43.0` (`libsqlite3-sys 0.40.0` / `sqlcipher-src 420.0.0+sqlcipher-4.20.0-sqlite-3.54.1-libtomcrypt-1.18.2`, con excepción de licencia en `deny.toml` acotada exclusivamente a `sqlcipher-src` para `blessing` de SQLite y `WTFPL`/dominio público de LibTomCrypt).
8. **`ARQ-16` — Justificación de `Svelte 5` + TypeScript + Vite:** En Tauri 2 la UI es una capa fina sobre WebView nativo (`WebView2` / `WebKitGTK` / `WKWebView`) sin lógica de negocio (`ARQ-03`). `Svelte 5` compila reactividad fina sin *Virtual DOM*, produce el *bundle* más pequeño y menor consumo de RAM/CPU en PCs modestas, consume directamente las variables CSS generadas en `generated/desktop/theme/tokens.css` y ofrece transiciones fluidas y control total del diseño. *(Alternativa si se prioriza ecosistema más amplio: `React 19` + TypeScript + Vite.)*
9. **`DIS-03` — Restricción real de Apple para distribución web en iOS:**
   - **Android** (`.apk` firmado) y **Desktop** (`.msi`/`.exe`, `.AppImage`/`.deb`, `.dmg`) sí pueden descargarse e instalarse directamente desde el sitio web propio.
   - **iOS (fuera de la UE)** no permite instalar un `.ipa` arbitrario directo desde una web por política de Apple. Desde el sitio web se deberá ofrecer uno de estos mecanismos de firma/instalación al llegar a `FAS-09`:
     1. Enlace a **App Store** o **TestFlight** (cuenta Apple Developer, recomendado para usuarios finales).
     2. **Ad Hoc** (máximo 100 dispositivos/UDIDs registrados por año).
     3. **Apple Developer Enterprise** (solo distribución interna de una organización).
     4. **Side-load asistido** (AltStore / Sideloadly; sin cuenta de pago exige refirmar cada 7 días).
10. **`SYN-04` (Relay por datos móviles):** El relay solo transportará sobres cifrados de extremo a extremo (E2EE) sin poder leer datos ni emitir licencias; requerirá definir hospedaje/URL del servicio liviano de relay al entrar en `FAS-11`.
11. **`FAS-06` (`FFI-01`, `FFI-09`, `TST-10`) — Licencia `MPL-2.0` y `unsafe_code` en `mipventax-ffi`:**
    - `uniffi 0.33.0` (`mozilla/uniffi-rs`) se distribuye bajo licencia `MPL-2.0` (copyleft débil a nivel de archivo, compatible con software propietario sin modificar sus fuentes). Se habilita `"MPL-2.0"` en `deny.toml` manteniendo `[advisories] ignore = []`.
    - `tokio 1.54.1` resuelve `RUSTSEC-2026-0384` y `RUSTSEC-2026-0386`.
    - Conforme a `rust.md` §5.6 (`#![forbid(unsafe_code)] salvo FFI justificado`), únicamente `crates/mipventax-ffi/Cargo.toml` configura `unsafe_code = "allow"` para la expansión de proc-macros `uniffi::setup_scaffolding!()` / `#[uniffi::export]`; `tools/verificar_arquitectura.py` (`[FFI-09]`) prohíbe cualquier bloque `unsafe` escrito a mano dentro de `crates/mipventax-{ffi,tauri,cli}/src/`. Todos los demás crates mantienen `#![forbid(unsafe_code)]`.
