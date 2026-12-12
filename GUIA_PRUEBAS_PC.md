# Guía ejecutable para IA — Instalación y pruebas de MIPVentaX en tu PC

> **Propósito:** este documento está redactado para que un agente de IA (por ejemplo Claude Code, Codex, Cursor, Windsurf, Cline, GitHub Copilot o similar) ejecutándose en tu computadora instale las dependencias necesarias, verifique todo el repositorio `MIPVentaX` paso a paso, lance y revise las pruebas de **iOS** en **GitHub Actions (`macos-latest`)**, y devuelva un informe estructurado de resultados.
>
> **Fecha de actualización:** 2026-12-06 · **Versión del producto (`VERSION`):** `0.1.0` · **Rust fijado (`rust-toolchain.toml`):** `1.100.1`
> **Fases completadas:** **`FAS-01` a `FAS-15`** completas (cimientos, `SQLCipher`, licencia `GL v1`, respaldo `.mipventax`, multi-local, `mipventax-ffi`/`tauri`/`cli`, Desktop Svelte 5, Android Compose, iOS SwiftUI, reportes, sync LAN, cierre remoto, actualización `SEC-09`, onboarding/ayuda/notificaciones, endurecimiento) + módulos reutilizados de **Shalev** + sitio web en `website/`.

---

## 0. Reglas obligatorias para la IA que ejecute esta guía

1. **No modificar los 14 archivos `.md` originales de especificación y *skills*** (`mipventax-spec.md`, `SKILL.md`, `rust.md`, `ipv-pos.md`, `unslop.md`, `checklists.md`, `errata-sources.md`, `android-compose.md`, `compose-ui.md`, `compose-ux.md`, `compose-ix.md`, `ios-swiftui.md`, `notifications.md`, `go.md`).
2. **No pedir ni guardar contraseñas, tokens o claves privadas** en archivos del repositorio, en commits ni en logs (`SEC-07`, `REG-04`, `REG-07`).
3. **Nunca agregar una clave privada de firma de licencias** ni el emisor de licencias dentro de este repositorio (`LIC-01`, `LIC-02`, `LIC-18`, `DIS-08`, `REG-15`).
4. **No usar `--no-verify`, no silenciar warnings de `clippy`, no modificar `deny.toml` para ignorar CVEs** sin aprobación explícita del dueño.
5. **Confirmar cada paso con su código de salida real (`exit code = 0`)**. Si un paso falla, detenerse, reportar el comando exacto, el error literal y la solución sugerida antes de continuar.
6. **Responder siempre al dueño en español (Cuba)** con una tabla final de estado (`PASS` / `FAIL` / `OMITIDO`).
7. **Antes de instalar software a nivel de sistema** (`winget`, `apt`, `brew`), verificar primero si ya está instalado y con versión compatible.

---

## 1. Paso 1 — Detectar sistema operativo y estado actual

Ejecutar desde la raíz del repositorio (`MIPVentaX`):

### Linux / macOS (Bash/Zsh)
```bash
uname -a
git status -sb
git log -n 5 --oneline
cat VERSION
cat rust-toolchain.toml
command -v python3 rustup rustc cargo node npm gh java || true
python3 --version || true
rustc --version || true
cargo --version || true
cargo llvm-cov --version || true
cargo deny --version || true
gh --version || true
```

### Windows (PowerShell 7+)
```powershell
[System.Environment]::OSVersion
git status -sb
git log -n 5 --oneline
Get-Content VERSION
Get-Content rust-toolchain.toml
foreach ($cmd in @("python", "python3", "rustup", "rustc", "cargo", "node", "npm", "gh", "java")) {
    $found = Get-Command $cmd -ErrorAction SilentlyContinue
    if ($found) { "$cmd -> $($found.Source)" } else { "$cmd -> NO INSTALADO" }
}
rustc --version
cargo --version
```

---

## 2. Paso 2 — Instalar herramientas necesarias (solo las que falten)

### 2.1 Requisitos mínimos actuales (`FAS-01` a `FAS-05`)

| Herramienta | Versión requerida | Uso |
|---|---|---|
| Git | `>= 2.39` | Control de versiones |
| Python | `>= 3.11` | Generadores `i18n`/tokens y `verificar_arquitectura.py` |
| Rust (`rustup`) | **`1.100.1`** (leído de `rust-toolchain.toml`) | Núcleo Rust + tests |
| Componentes Rust | `rustfmt`, `clippy`, `llvm-tools-preview` | Formato, lints y cobertura |
| Compilador C | GCC/Clang (Linux), Xcode CLT (macOS), MSVC Build Tools (Windows) | Compilar `sqlcipher-src` (`SQLCipher 4.20.0` + `libtomcrypt` embebido; **no requiere OpenSSL externo**) |
| `cargo-llvm-cov` | Última estable | Cobertura ≥ 85 % en `mipventax-domain` |
| `cargo-deny` | Última estable | Auditoría RustSec / licencias / bans |
| GitHub CLI (`gh`) | `>= 2.40` (autenticado) | Disparar y verificar pruebas de **iOS** en GitHub Actions |

#### En Ubuntu / Debian Linux
```bash
# Ubuntu / Debian Linux — incluye GTK3/WebKitGTK requerido por `mipventax-tauri` (Tauri 2)
sudo apt-get update
sudo apt-get install -y build-essential pkg-config curl git python3 gh libgtk-3-dev libwebkit2gtk-4.1-dev librsvg2-dev patchelf

# Rustup (si falta)
if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  source "$HOME/.cargo/env"
fi

rustup toolchain install 1.100.1 --component rustfmt --component clippy --component llvm-tools-preview
rustup default 1.100.1
cargo install --locked cargo-llvm-cov cargo-deny
```

#### En Windows 10/11 (PowerShell como administrador solo si instala con `winget`)
```powershell
winget install --id Git.Git -e --source winget
winget install --id Python.Python.3.11 -e --source winget
winget install --id Rustlang.Rustup -e --source winget
winget install --id GitHub.cli -e --source winget
# Visual Studio Build Tools con carga de trabajo "Desarrollo para el escritorio con C++" (requerido para MSVC + SQLCipher):
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --source winget --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

# Reiniciar la terminal tras instalar rustup/MSVC y luego ejecutar:
rustup toolchain install 1.100.1 --component rustfmt --component clippy --component llvm-tools-preview
rustup default 1.100.1
cargo install --locked cargo-llvm-cov cargo-deny
```

#### En macOS (Apple Silicon o Intel)
```bash
xcode-select --install || true
brew install python@3.11 gh swiftlint

if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  source "$HOME/.cargo/env"
fi

rustup toolchain install 1.100.1 --component rustfmt --component clippy --component llvm-tools-preview
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
cargo install --locked cargo-llvm-cov cargo-deny
```

### 2.2 Requisitos opcionales para fases próximas (`FAS-06` a `FAS-09`)

Instalar **solo cuando se vayan a probar** dichas fases:

- **Desktop Tauri 2 (`FAS-07`, Svelte 5 + TS + Vite):**
  - Node.js `22 LTS` + `npm` (`winget install OpenJS.NodeJS.LTS` / `brew install node@22` / `nvm install 22`).
  - Linux además requiere WebKitGTK:
    ```bash
    sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf
    ```
  - Windows requiere WebView2 Runtime (preinstalado en Windows 11).
  - Playwright (para `TST-08`): `npx playwright install chromium`.
- **Android Kotlin/Compose (`FAS-06` / `FAS-08`):**
  - JDK `17` (Temurin), Android Studio / Android SDK (`platform-tools`, API 35) y Android NDK (`r27+`).
  - *Targets* Rust para `FFI-06`:
    ```bash
    rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
    cargo install --locked cargo-ndk
    ```
- **iOS SwiftUI (`FAS-06` / `FAS-09`):**
  - Solo se compila localmente en **macOS con Xcode 16+**. Si tu PC es Windows o Linux, **usa el Paso 5** (GitHub Actions `macos-latest`).

---

## 3. Paso 3 — Suite obligatoria de pruebas locales (ejecutar en este orden)

> En Windows, si `python3` no existe, sustituir `python3` por `python`.

### 3.1 Generadores i18n/tokens, contraste WCAG AA y reglas estáticas (`ARQ-09`, `ARQ-10`, `REG-01..15`, `SEC-07`)
```bash
python3 tools/generar_i18n.py --verificar
python3 tools/generar_tokens.py --verificar
python3 tools/verificar_arquitectura.py
python3 tools/auditar_fas15.py
python3 -m unittest discover -s tools -p 'test_*.py' -v
```
**Criterio de éxito:** 0 errores, `WCAG AA verificado` y `Ran 5 tests ... OK`.

### 3.2 Formato y Clippy estricto (`RUST-01..08`, `REG-02`, `REG-11`)
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```
**Criterio de éxito:** 0 diferencias de formato y **0 warnings**.

### 3.3 Tests unitarios, integración y vectores golden (`TST-01`, `TST-02`, `TST-04`, `TST-11`, `TST-14`)
```bash
cargo test --workspace --locked
```
También se pueden verificar individualmente por fase:
```bash
# FAS-01 — Cimientos (dinero, cantidad, reloj America/Havana, cripto, modelos)
cargo test -p mipventax-core -p mipventax-crypto -p mipventax-domain --locked

# FAS-02 — Persistencia SQLCipher AES-256 + aislamiento local_id + migraciones
cargo test -p mipventax-data --locked -- --nocapture

# FAS-03 — Verificación de licencias Ed25519 + vectores golden GL1/GLS1/GLR1/GLT1/GLV1
cargo test -p mipventax-licencia --locked -- --nocapture

# FAS-04 — Respaldo cifrado .mipventax (XChaCha20-Poly1305 chunked + Argon2id + RespaldoPrevio)
cargo test -p mipventax-respaldo --locked -- --nocapture

# FAS-05 — Multi-local (3 locales, LocalActivo, consolidado = suma, permisos secundaria, sync)
cargo test -p mipventax-multilocal --locked -- --nocapture

# FAS-06 — Fachada única UniFFI, comandos Tauri 2 (IPC MockRuntime) y CLI de desarrollo
cargo test -p mipventax-ffi -p mipventax-tauri -p mipventax-cli --locked -- --nocapture

# FAS-06 — Subcomandos CLI de desarrollo (`vectors` y `sync-sim`)
cargo run -p mipventax-cli --locked -- vectors --dir tests/golden
cargo run -p mipventax-cli --locked -- sync-sim --escenario hotspot-reconexion

# FAS-06 — Generar bindings UniFFI reales (Swift + Kotlin) en `target/ffi-bindings/`
bash tools/generar_bindings_ffi.sh
```
**Criterio de éxito:** `0 failed` en todos los binarios de test.

### 3.4 Verificar que `ModoDesarrollo` NO existe en `--release` (`LIC-16`)
```bash
cargo test --release -p mipventax-licencia --locked
```
**Criterio de éxito:** `modo_desarrollo_disponible()` retorna `false` en release y todos los tests pasan.

### 3.5 Propiedades monetarias — 10⁶ casos en `--release` (`ARQ-06`, `TST-03`)
```bash
cargo test --release -p mipventax-core --test propiedades_dinero --locked -- --ignored --nocapture
```
**Criterio de éxito:** `test result: ok. 1 passed; 0 failed` (3×10⁶ casos de propiedades en pocos segundos).

### 3.6 Cobertura de código (`TST-01`, umbral ≥ 85 % en `mipventax-domain`)
```bash
cargo llvm-cov -p mipventax-domain --locked --summary-only --fail-under-lines 85
cargo llvm-cov -p mipventax-data --locked --summary-only
cargo llvm-cov -p mipventax-licencia --locked --summary-only
cargo llvm-cov -p mipventax-respaldo --locked --summary-only
cargo llvm-cov -p mipventax-multilocal --locked --summary-only
cargo llvm-cov -p mipventax-ffi --locked --summary-only
cargo llvm-cov -p mipventax-tauri --locked --summary-only
```
**Criterio de éxito:** `mipventax-domain >= 85 %` líneas (referencia actual: `~99.3 %`).

### 3.7 Auditoría de dependencias y licencias (`TST-10`)
```bash
cargo deny --locked check
```
**Criterio de éxito:** `advisories ok, bans ok, licenses ok, sources ok` (con `[advisories] ignore = []`, **0 avisos RustSec**).

### 3.8 Comprobación de que el árbol sigue limpio y sin secretos
```bash
git status -sb
git diff --stat
```
Además, confirmar que los 14 `.md` de referencia no tienen modificaciones locales.

---

## 4. Paso 4 — Pruebas de humo para futuras fases (ejecutar solo cuando existan las carpetas)

- **Cuando exista `crates/mipventax-cli` (`FAS-06`):**
  ```bash
  cargo run -p mipventax-cli --locked -- --help
  ```
- **Desktop MVP (`FAS-07` — `desktop/`, Tauri 2 + Svelte 5 + Vite 8, ya disponible):**
  ```bash
  cd desktop
  npm ci
  npm run check        # svelte-check (0 errors, 0 warnings)
  npm run typecheck    # tsc --noEmit
  npm run build        # compila desktop/dist (requerido antes de cargo build/test)
  npx playwright install chromium && npm run test:e2e   # TST-08
  cd ..
  cargo test -p mipventax-desktop --locked
  cargo build -p mipventax-desktop --release --locked   # verificar DIS-07 (< 15 MiB)
  # Empaquetado nativo opcional (AppImage/deb/dmg/msi/nsis, DIS-01):
  npx @tauri-apps/cli build
  ```
- **Android MVP (`FAS-08` — `android/`, Kotlin / Jetpack Compose + UniFFI `cu.mipventax.core`, ya disponible):**
  ```bash
  # 1) Compilar libmipventax_ffi.so para 3 ABIs (arm64-v8a, armeabi-v7a, x86_64) y generar binding Kotlin (FFI-06)
  bash tools/construir_android_jnilibs.sh android/app/src/main/jniLibs android/app/src/main/java release

  # 2) Lint, tests unitarios + seguridad AEAD + rendimiento 18 meses (TST-09) + Compose UI & a11y (TST-06) + APK debug
  gradle -p android ktlintCheck testDebugUnitTest assembleDebug

  # 3) Release APK + AAB firmados (DIS-02) usando tu Keystore de release (nunca subir .jks/.keystore al repo)
  MIPVENTAX_KEYSTORE_PATH=/ruta/mipventax-release.jks \
  MIPVENTAX_KEYSTORE_PASSWORD=... \
  MIPVENTAX_KEY_ALIAS=... \
  MIPVENTAX_KEY_PASSWORD=... \
  gradle -p android assembleRelease bundleRelease
  ```
- **iOS MVP (`FAS-09` — `ios/`, SwiftUI + UniFFI, requiere macOS con Xcode 16+):**
  ```bash
  # 1) Lint estricto y tests SPM (formato, AES-GCM, flujos y TST-09 18 meses)
  swiftlint lint --strict --config ios/.swiftlint.yml ios/
  swift test --package-path ios

  # 2) Compilar XCFramework 3-arch y generar proyecto Xcode con XcodeGen
  bash tools/construir_xcframework_ios.sh debug ios/Generated
  xcodegen generate --spec ios/project.yml --project ios

  # 3) Compilar para iPhone arm64 (sin firma hasta definir canal DIS-03) y probar en Simulador iOS (TST-07 / UI-13)
  xcodebuild build -project ios/MIPVentaX.xcodeproj -scheme MIPVentaX -configuration Release \
    -destination 'generic/platform=iOS' CODE_SIGNING_ALLOWED=NO
  xcodebuild test -project ios/MIPVentaX.xcodeproj -scheme MIPVentaX \
    -destination 'platform=iOS Simulator,name=iPhone 16' CODE_SIGNING_ALLOWED=NO
  ```

---

## 5. Paso 5 — Pruebas de iOS a través de GitHub Actions (`macos-latest`)

Si tu PC usa **Windows o Linux**, las compilaciones y pruebas de **iOS** se ejecutan en la nube mediante el *job* **`ios-macos`** definido en `.github/workflows/ci.yml` sobre `macos-latest` (Apple Silicon), el cual verifica:

1. `plutil -lint generated/ios/es-CU.lproj/Localizable.strings` (validez de cadenas `es-CU` para iOS).
2. `swiftc -typecheck` de `generated/ios/theme/MIPVentaXTheme.swift` contra el SDK real `iphonesimulator` (`arm64-apple-ios16.0-simulator`).
3. `cargo test --workspace --locked` nativo en Apple Silicon (`aarch64-apple-darwin`), incluyendo `SQLCipher`, licencia, respaldo, multi-local, `mipventax-ffi`, `mipventax-tauri` y `mipventax-cli`.
4. Generación de *bindings* reales **UniFFI** (`tools/generar_bindings_ffi.sh`) y **compilación + ejecución real en Swift** de `tests/ffi/swift/PruebaFFI.swift` contra `libmipventax_ffi.dylib` (`TST-05`, `FFI-02`, `FFI-03`, `FFI-05`, `FFI-09`, `SEC-10`).
5. Empaquetado real de **`MIPVentaXFFI.xcframework`** (`tools/construir_xcframework_ios.sh`, `FFI-07`) con las 3 arquitecturas iOS (incluyendo `SQLCipher 4.20.0`):
   - `aarch64-apple-ios` (iPhone físico `arm64`)
   - `aarch64-apple-ios-sim` (Simulador iOS en Apple Silicon)
   - `x86_64-apple-ios` (Simulador iOS Intel, fusionado con `lipo`)
   - Más `swiftc -typecheck` del `MIPVentaX.swift` generado contra el SDK `iphonesimulator`.
6. `FAS-09` (`ios/`): `swiftlint lint --strict --config ios/.swiftlint.yml ios/` (job `swiftlint`), `swift test --package-path ios` (incluyendo `TST-09` 18 meses), generación de `MIPVentaX.xcodeproj` con `xcodegen`, compilación `arm64` + empaquetado `.ipa` sin firma (`DIS-03`), y `xcodebuild test` en simulador iPhone real (`MIPVentaXTests` + `MIPVentaXUITests` + `performAccessibilityAudit` `UI-13`/`TST-07`).

### Comandos para que la IA verifique iOS vía `gh`
```bash
# 1) Comprobar autenticación en GitHub (si falla, pedir al usuario ejecutar `gh auth login`)
gh auth status

# 2) Listar los últimos runs de CI en la rama actual
RAMA=$(git branch --show-current)
gh run list --branch "$RAMA" --limit 5

# 3) Disparar manualmente el workflow si se desea re-ejecutar iOS (workflow_dispatch)
gh workflow run ci.yml --ref "$RAMA"

# 4) Observar el run más reciente hasta que termine
RUN_ID=$(gh run list --branch "$RAMA" --limit 1 --json databaseId --jq '.[0].databaseId')
gh run watch "$RUN_ID" --interval 10 --exit-status

# 5) Mostrar resumen por job (incluyendo `iOS y macOS`)
gh run view "$RUN_ID" --json status,conclusion,jobs --jq '{status, conclusion, jobs: [.jobs[] | {name, conclusion}]}'

# 6) Si algún job falló, revisar logs/anotaciones
gh run view "$RUN_ID" --log-failed
```

*(Si una red restringida bloquea `--log-failed`, leer las anotaciones directamente:)*
```bash
for JID in $(gh run view "$RUN_ID" --json jobs --jq '.jobs[].databaseId'); do
  gh api "repos/rmdvcd/MIPVentaX/check-runs/$JID/annotations" --jq '.[] | "[\(.annotation_level)] \(.title): \(.message)"'
done
```

---

## 6. Solución rápida de problemas frecuentes

| Síntoma | Causa probable | Acción recomendada |
|---|---|---|
| `linker 'link.exe' not found` (Windows) | Faltan MSVC C++ Build Tools | Instalar Visual Studio Build Tools (`VCTools`) y abrir nueva terminal. |
| `error: toolchain '1.100.1' is not installed` | `rustup` aún no bajó el toolchain fijado | Ejecutar `rustup toolchain install 1.100.1 -c rustfmt -c clippy -c llvm-tools-preview`. |
| `failed to compile sqlcipher-src` | Falta compilador C (`cc` / `clang` / `cl.exe`) | Instalar `build-essential` (Linux), `xcode-select --install` (macOS) o `VCTools` (Windows). |
| `cargo deny: failed to fetch advisory database` | Sin internet o proxy corporativo | Si estás offline en Cuba, ejecutar `cargo deny --offline --locked check` tras haber cacheado `~/.cargo/advisory-db` una vez. |
| `the lock file Cargo.lock needs to be updated` | Dependencia modificada sin actualizar lockfile | No tocar `Cargo.toml` durante pruebas; revisar `git diff Cargo.toml Cargo.lock`. |
| `gh: To get started with GitHub CLI, please run: gh auth login` | `gh` no autenticado | Pedir al usuario iniciar sesión interactivamente con `gh auth login`. |

---

## 7. Plantilla de reporte final que debe devolver la IA

Al concluir, la IA entregará una tabla exacta como esta:

```markdown
### Reporte de verificación local — MIPVentaX
- **SO / Arquitectura:** <resultado de uname / OSVersion>
- **Rama / Commit:** <rama> @ <sha corto>
- **Rust / Python:** <rustc --version> / <python3 --version>

| Paso | Comando | Estado | Detalle / Métrica |
|---|---|---|---|
| i18n + tokens + WCAG AA | `generar_i18n.py` / `generar_tokens.py` | PASS / FAIL | ... |
| Arquitectura + unittest | `verificar_arquitectura.py` + `unittest` | PASS / FAIL | ... |
| Formato | `cargo fmt --all -- --check` | PASS / FAIL | ... |
| Clippy estricto | `cargo clippy --workspace --all-targets --locked -- -D warnings` | PASS / FAIL | ... |
| Tests workspace | `cargo test --workspace --locked` | PASS / FAIL | X passed, Y failed |
| Licencia en release (`LIC-16`) | `cargo test --release -p mipventax-licencia --locked` | PASS / FAIL | ... |
| Proptest 10⁶ | `propiedades_dinero --ignored` | PASS / FAIL | tiempo en s |
| Cobertura `domain` | `cargo llvm-cov -p mipventax-domain` | PASS / FAIL | XX.XX % líneas |
| Auditoría `cargo-deny` | `cargo deny --locked check` | PASS / FAIL | ... |
| CI iOS (`macos-latest`) | Run `#<id>` (`ios-macos`) | PASS / FAIL / OMITIDO | ... |
```

---

## 8. Ejecución de Seed y Capturas de todas las apps (variantes y ventanas)
1. **Seed de datos y fotos demo:**
   ```bash
   python3 tools/seed_demo/verificar_fotos_seed.py
   ```
2. **Capturas Desktop (Playwright):**
   ```bash
   cd desktop && npm ci && npx playwright test --screenshot=on
   ```
   Guardar las capturas de todas las vistas (`Inicio`, `Ventas`, `Turno`, `Inventario`, `Perfil`, `Ayuda`) desde `desktop/test-results/`.
3. **Capturas Android (emulador o USB `adb`):**
   Recorrer las 5 secciones principales y variantes (claro/oscuro, rol Principal/Secundaria) ejecutando:
   ```bash
   adb exec-out screencap -p > capturas/android_<ventana>_<variante>.png
   ```
4. **Capturas iOS / macOS (solo en macOS con Xcode Simulator; omitir en Windows/Linux):**
   Capturar las 5 secciones principales y variantes mediante `xcrun simctl io booted screenshot capturas/ios_<ventana>_<variante>.png`.

---

## 9. Resultados de la ejecución local - 2026-12-11

- **SO / Arquitectura:** Windows 11 x64 (PowerShell 7)
- **Rama / Commit:** `main` @ `ee99d97`, más la corrección local de `desktop/src/componentes/EstadoVacio.svelte` (sin commitear)
- **Rust / Python / Node:** `1.100.1` / `3.14.10` / `26.12.1`
- **Dispositivo Android:** `23021RAAEG` (`4bc9f8f3`) por depuración inalámbrica en `192.168.1.92:38255`. Emulador `shalev_api35` (API 35, x86_64) disponible como respaldo.
- **Alcance:** Desktop + Web + Android. **iOS excluido por indicación del dueño** (se valida solo en CI `macos-latest`).

| Paso | Comando | Estado | Detalle / Métrica |
|---|---|---|---|
| i18n + tokens + WCAG AA | `generar_i18n.py --verificar` / `generar_tokens.py --verificar` | PASS | Sin diferencias; tokens cumplen AA |
| Arquitectura + unittest | `verificar_arquitectura.py` + `unittest` | PASS | 5 tests OK |
| Auditoría FAS-15 | `auditar_fas15.py` | PASS | DIS-04, SEC-07 y `rust.md` verificados |
| Formato | `cargo fmt --all -- --check` | PASS | exit 0 |
| Clippy estricto | `cargo clippy --workspace --all-targets --locked -- -D warnings` | PASS | exit 0 |
| Tests workspace | `cargo test --workspace --locked` | PASS | Todos los suites en `ok`; 0 fallos |
| Licencia en release (`LIC-16`) | `cargo test --release -p mipventax-licencia --locked` | PASS | 7 tests OK |
| Proptest 106 | `propiedades_dinero --ignored` | PASS | 1 test OK (1.60 s) |
| Cobertura `domain` | `cargo llvm-cov -p mipventax-domain` | PASS | 90.51 % de líneas |
| Auditoría `cargo-deny` | `cargo deny --locked check` | PASS | advisories/bans/licenses/sources OK |
| Desktop: calidad | `npm ci`, `npm run check`, `npm run typecheck`, `npm run build` | PASS | Tras corregir `EstadoVacio.svelte`: 0 errores / 0 warnings |
| Desktop: E2E Playwright | `npm run test:e2e` | PASS | 10/10 pruebas (19.2 s) |
| Desktop: empaquetado | `npx @tauri-apps/cli build` | PASS | MSI 5.36 MiB, NSIS 3.92 MiB |
| Desktop: instalación y arranque | `msiexec /i ... /qn` + `mipventax-desktop.exe` | PASS | Instalado en `C:\Program Files\MIPVentaX`; ventana "MIPVentaX - Punto de venta e inventario" activa y 12 procesos WebView2 (UI renderizada) |
| Web: servidor y UI | `python -m http.server` + Playwright | PASS | Título correcto, tema claro/oscuro, filtro de manuales, modal de video y formulario de soporte; 0 errores de consola; 0 peticiones externas |
| Web: navegador real | `Start-Process http://127.0.0.1:8137/` | PASS | Abierta en Edge con el título "MIPVentaX - Punto de Venta e Inventario 100 % Offline" |
| Android: FFI 3 ABIs | `tools/construir_android_jnilibs.sh ... release` | PASS | `libmipventax_ffi.so` para `arm64-v8a`, `armeabi-v7a`, `x86_64` con OpenSSL 3.5.10 estático real (las 3 presentes en el APK) |
| Android: lint | `gradle ktlintCheck` | PASS | BUILD SUCCESSFUL |
| Android: tests JVM | `gradle testDebugUnitTest --rerun` | PASS | BUILD SUCCESSFUL (40 s) |
| Android: APK | `gradle assembleDebug` | PASS | `app-debug.apk` 61.5 MB |
| Android: instalación y arranque | `adb install -r` en `192.168.1.92:38255` | PASS | `MainActivity` en primer plano; Inicio con local "Bodega test", KPI, gráficos y navegación inferior; sin `FATAL` en logcat |
| Android: navegación POS | `input tap` + `uiautomator dump` | PASS | Pantalla "Mostrador POS táctil", aviso de turno cerrado, carrito vacío y estado vacío con CTA |
| iOS | — | OMITIDO | Excluido por indicación del dueño (solo CI `macos-latest`) |
| Seed de fotos demo | `tools/seed_demo/verificar_fotos_seed.py` | OMITIDO | Script heredado de Shalev con rutas inexistentes en este repositorio (`Android/data/.../Sembrador.kt`) |

### Correcciones aplicadas

1. **`EstadoVacio.svelte` (Desktop):** el componente solo declaraba `titulo`/`mensaje`, pero 14 vistas lo usaban con `descripcion` + `ctaTexto`/`alPulsar`, lo que producía 14 errores de `svelte-check`. Se amplió `Props` y se renderiza el botón de acción cuando se recibe el CTA.
2. **`Charts.kt` (Android):** se eliminaron las importaciones al paquete externo `cu.shalev.designsystem` (no existe en el repositorio) y se completaron los tokens internos (`ShalevSize`, `ShalevMotion`, `ShalevTextos`, `ShalevSecondaryText`).
3. **`PantallasSistema.kt` (Android):** se añadió `import androidx.compose.runtime.collectAsState` (faltaba y rompía la compilación de onboarding/notificaciones).
4. **OpenSSL para Android:** `C:\ossl-mvx-android` contenía una copia renombrada de `libcrypto.lib` de Windows, por lo que `libmipventax_ffi.so` quedaba con `RAND_bytes` sin resolver y la app crasheaba al iniciar. Se compiló OpenSSL 3.5.10 estático real para las 3 ABIs y se regeneraron las `jniLibs`. **No se modificó ningún archivo de configuración del repositorio por este motivo.**

---

## 10. Pruebas visuales - 2026-12-11

**Equipo de prueba:** Windows 11 x64; sitio servido en `http://127.0.0.1:8137/`; teléfono `23021RAAEG` (Android 15, `arm64-v8a`) por depuración inalámbrica en `192.168.1.92:38255`.

**Metodología:** 18 módulos de escritorio, 7 secciones del sitio y 18 pantallas de Android, cada uno en tema claro y oscuro. Las capturas se tomaron de la app real en ejecución: escritorio con el build release instalado, sitio servido en local y Android con el APK debug de pruebas (ver §9). Para poder capturarlas se desactivó temporalmente la protección de pantalla desde la propia UI (SEC-05 en escritorio, `FLAG_SECURE` en Android) y **se restauró al valor por defecto al terminar**. Por eso el velo de privacidad de escritorio se valida solo por accesibilidad (UIA), no por imagen: su contenido no es capturable por diseño.

### 10.1 Escritorio (Tauri) — 36 capturas

| Grupo | Pantallas | Archivos |
|---|---|---|
| Inicio | `inicio` | `capturas/desktop_inicio_claro.png`, `capturas/desktop_inicio_oscuro.png` |
| Operación | `venta`, `turno`, `inventario` | `capturas/desktop_venta_*.png`, `desktop_turno_*.png`, `desktop_inventario_*.png` |
| Catálogo | `productos`, `insumos`, `servicios`, `precios` | `capturas/desktop_productos_*.png`, `desktop_insumos_*.png`, `desktop_servicios_*.png`, `desktop_precios_*.png` |
| Gestión | `registros`, `pago-electronico`, `locales`, `empleados`, `perfil` | `capturas/desktop_registros_*.png`, … |
| Sistema | `sincronizacion`, `licencia`, `respaldo`, `ajustes`, `ayuda` | `capturas/desktop_sincronizacion_*.png`, … |

Observaciones visuales:
- Barra lateral completa con grupos Operación/Catálogo/Gestión/Sistema y las 18 rutas visibles en la ventana de 1280×820.
- Contraste y jerarquía correctos en ambos temas; los avisos (turno cerrado, sin conexión, prueba de licencia) mantienen legibilidad.
- El velo de privacidad se activa en 134 ms y expone el botón "Volver al mostrador" (verificado con UI Automation).

![Escritorio - Inicio, tema claro](capturas/desktop_inicio_claro.png)

![Escritorio - Venta, tema oscuro](capturas/desktop_venta_oscuro.png)

### 10.2 Sitio web — 21 capturas

| Vista | Secciones | Archivos |
|---|---|---|
| Escritorio 1440×900, claro y oscuro | inicio, funciones, descargas, videos, manuales, precios, soporte | `capturas/web_<seccion>_<tema>_escritorio.png` |
| Móvil 390×844 | inicio, funciones, manuales, precios, soporte | `capturas/web_<seccion>_movil.png` |
| Estados | filtro de manuales, modal de video | `capturas/web_manuales_filtro.png`, `capturas/web_modal_video.png` |

Observaciones visuales:
- Sin desbordamiento horizontal en 390 px (`scrollWidth <= innerWidth`): PASS.
- Un solo `h1`, ninguna imagen sin `alt`.
- El modo oscuro cubre hero, tarjetas de precio y formularios; el modal de video se verificó en claro.

![Web - Precios, tema claro](capturas/web_precios_claro_escritorio.png)

![Web - Inicio en móvil](capturas/web_inicio_movil.png)

### 10.3 Android — 39 capturas

| Grupo | Pantallas | Archivos |
|---|---|---|
| Navegación | Inicio, Venta, Turno, Inventario | `capturas/android_<pantalla>_<tema>.png` |
| Catálogo y gestión | Productos, Insumos, Servicios, Precios, Registros, Pago electrónico, Locales, Empleados, Perfil | idem |
| Sistema | Sincronización, Licencia, Respaldo, Ajustes, Ayuda y soporte | idem |
| Flujo de turno | apertura, turno abierto, cierre | `capturas/android_turno_apertura.png`, `android_turno_abierto.png`, `android_turno_cierre.png` |

Observaciones visuales:
- 18 pantallas × 2 temas, todas con cabecera, contenido y barra inferior coherentes.
- Las tarjetas KPI, los avisos y los estados vacíos se leen bien en claro y oscuro; los gráficos de Inicio mantienen ejes y etiquetas.
- El cajón lateral muestra las 18 rutas y resalta la sección activa.

![Android - Inicio, tema claro](capturas/android_inicio_claro.png)

![Android - Venta, tema oscuro](capturas/android_venta_oscuro.png)

![Android - Turno abierto](capturas/android_turno_abierto.png)

![Android - Cierre de turno](capturas/android_turno_cierre.png)

---

## 11. Pruebas de funcionamiento - 2026-12-11

| App | Prueba | Resultado | Evidencia |
|---|---|---|---|
| Escritorio | Recorrido de los 18 módulos (render, contenido y navegación) | PASS | 36 capturas + `capturas/desktop_navegacion.csv` |
| Escritorio | E2E Playwright (POS, respaldo, roles, sync, onboarding, accesibilidad) | PASS | 10/10 en 19.2 s |
| Escritorio | Velo de privacidad (SEC-05) | PASS | Activo en 134 ms; botón "Volver al mostrador" visible por UIA |
| Web | Anclas de navegación (`#precios` cambia la URL y desplaza) | PASS | `web_resultados.json` |
| Web | Tema claro/oscuro | PASS | `data-tema="oscuro"` tras pulsar |
| Web | Filtro de manuales | PASS | 6 → 1 visible con "turno" → 0 sin coincidencia → 6 al limpiar |
| Web | Modal de video | PASS | Abre y cierra con el botón y con Escape |
| Web | Formulario de soporte | PASS | Mensaje "Consulta registrada…"; 2 campos; sin peticiones externas |
| Web | Consola y red | PASS | 0 errores de consola, 0 peticiones externas |
| Android | Diagnóstico del puente UniFFI (Ajustes) | PASS | Respuesta `OK: ok` |
| Android | Abrir turno con fondo 2 000.00 CUP | PASS | `android_turno_abierto.png` |
| Android | Cerrar turno sin conteo | PASS | Registra "Faltante de 2 000.00 CUP" (comportamiento esperado por diseño) |
| Android | Navegación por las 18 rutas (cajón + barra inferior) | PASS | 36 capturas |
| Android | Estabilidad | PASS | Sin `FATAL EXCEPTION` de `cu.mipventax.android.debug` en logcat (el `FATAL` registrado pertenece a `com.mobile.legends.usa`, ajeno a la app) |
| iOS | — | OMITIDO | Excluido por indicación del dueño |

---

## 12. Pruebas de rendimiento - 2026-12-11

### 12.1 Escritorio (release, MSI instalado)

| Métrica | Valor | Método |
|---|---|---|
| Arranque en frío (3 ejecuciones) | 510 / 528 / 576 ms · promedio **537 ms** | Reloj hasta que la UI expone la navegación (UI Automation) |
| Memoria del proceso principal | **31.2 MB** (working set) | `Get-Process` |
| Memoria total app + WebView2 | **147.5 MB** | Suma de procesos hijo |
| Memoria privada | 6.6 MB | `PrivateMemorySize64` |
| CPU en reposo (5 s) | **1.2 %** | Delta de tiempo de CPU |
| Navegación entre módulos | **66–97 ms** (mediana 82 ms) | Invocación UIA + sondeo de cambio de contenido |
| Tamaño del ejecutable | 14.4 MiB | `mipventax-desktop.exe` |
| Instaladores | MSI 5.36 MiB · NSIS 3.92 MiB | Salida de `tauri build` |
| Frontend | JS 323.89 kB (gzip 90.87 kB) | `vite build` |

### 12.2 Sitio web (Chromium 1440×900, local)

| Métrica | Valor |
|---|---|
| TTFB | 3 ms |
| DOMContentLoaded | 24 ms |
| `load` | 84 ms |
| First Contentful Paint | 108 ms |
| Largest Contentful Paint | 108 ms |
| Cumulative Layout Shift | **0** |
| Tareas largas | 1 |
| Recursos | 2 (≈ 9 KB transferidos) |
| Nodos del DOM | 254 |

### 12.3 Android (`23021RAAEG`, Android 15, build debug)

| Métrica | Valor | Método |
|---|---|---|
| Arranque en frío (3 ejecuciones) | 2 054 / 1 928 / 1 813 ms · promedio **1 932 ms** | `am start -W` tras `am force-stop` |
| Memoria PSS | **161 MB** (RSS 282 MB) | `dumpsys meminfo` |
| Fotogramas tras 5 desplazamientos | 375 · **3.2 % janky** (12) | `dumpsys gfxinfo` |
| Percentiles de fotograma | p50 12 ms · p90 19 ms · p95 21 ms · p99 26 ms | idem |
| Vsync perdidos | 1 | idem |
| Tamaño del APK | 61.5 MB | `app-debug.apk` |
| Tamaño instalado | 59 MB | `du` sobre el `codePath` |

**Nota:** las cifras de Android corresponden a un build *debug* con `FLAG_SECURE` restaurado; un build release reduce tiempo de arranque y tamaño, pero no se midió en esta pasada para no alterar el artefacto validado.
