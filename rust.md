# Rust

> Archivo de referencia de la skill **product-craft**. Léelo cuando la tarea lo requiera (ver router en `SKILL.md`). Los principios universales, valores unificados y equivalencias están en `SKILL.md` (Parte 1).
> (Antes: Parte 5 de la super-skill.)

> **Alcance.** Rust aparece como (a) lenguaje de **apps de escritorio/WASM**
> con su propio toolkit de UI, (b) **backend/núcleo** detrás de una UI web o
> webview (Tauri) y (c) **servicios/CLI**. Las reglas de las Partes 1, 4 y 8
> aplican igual; aquí se traducen al ecosistema Rust.

## 5.1 Elegir el stack de UI

| Opción | Paradigma | Cuándo | Notas verificadas |
|---|---|---|---|
| **Tauri** (+ Svelte/React/Leptos…) | Backend Rust + UI web en *webview* | Quieres UI web pulida y accesibilidad madura; backend Rust | Arquitectura tipo Electron; la UI es JS o WASM → **aplica `web-python.md`** |
| **Leptos** | Web full-stack, *signals* de grano fino, sintaxis tipo HTML | Web SSR/CSR/WASM, también dentro de Tauri | Reactividad por signals |
| **Dioxus** | Virtual DOM + macro `rsx!`; renderers web, desktop, móvil, LiveView | Una base de código multi-objetivo | *Dioxus Native* (render WGPU sin webview) es **experimental** |
| **egui / eframe** | **Modo inmediato** | Herramientas, paneles internos, prototipos rápidos | Buen soporte de **AccessKit**; la UI se redibuja cada frame |
| **iced** | **Elm/MVU** retenido (wgpu + tiny-skia) | Apps nativas con estado muy aislado | Usado a escala (COSMIC); **la rama principal aún no soporta accesibilidad** según análisis de Linebender |
| **Slint** | DSL `.slint` + lógica Rust | Embebido y escritorio ligeros, widgets estándar y temas claro/oscuro | Revisa la **licencia** (GPLv3 / royalty-free con atribución / comercial) |
| **GPUI, Xilem, Floem, Makepad…** | varios | Experimentación | Jóvenes/alfa: úsalas solo con riesgo asumido |

**Regla de decisión.** Si la **accesibilidad** (lectores de pantalla, IME/CJK)
y el pulido de componentes son críticos → **webview (Tauri) o web**. Si el
rendimiento nativo y el binario único mandan → egui/iced/Slint y **verifica
AccessKit/IME** antes de comprometerte. Texto/IME y árbol de accesibilidad son
la parte difícil de un toolkit propio.

## 5.2 Arquitectura

- **Workspace con núcleo agnóstico de UI.** Crates separados: `core` (dominio),
  `runner`/`services` (I/O, sync), `ui-*` (frontends). Así se puede cambiar de
  toolkit o tener dos frontends sin reescribir el dominio.
- **Nunca bloquees el hilo de UI.** Trabajo pesado/red/disco en tareas
  (`tokio`/hilos) que devuelven resultados por **canal**; la UI solo lee
  mensajes.
- **MVU/UDF.** Estado + `enum Message` + `update()` puro cuando el toolkit lo
  permita (iced, Leptos, Dioxus); en egui, un `struct App` con estado explícito.
- **Traits para abstraer servicios** (almacenamiento, red) e inyectarlos por
  constructor; facilita tests.

```rust
// Trabajo en segundo plano → UI (egui): no bloquea y fuerza redibujo
let (tx, rx) = std::sync::mpsc::channel();
let ctx = ui_ctx.clone();
std::thread::spawn(move || {
    let result = do_expensive_work();          // fuera del hilo de UI
    let _ = tx.send(result);
    ctx.request_repaint();                     // despierta la UI
});
// en update(): while let Ok(msg) = rx.try_recv() { self.apply(msg); }
```

## 5.3 UI en Rust

- **Tokens en un solo módulo** (`theme.rs`): colores por rol, escala de
  espacio (4/8/12/16/24/32/48), radios, tamaños de fuente. **Cero literales de
  color/espacio sueltos** en pantallas.
- Claro/oscuro y **escala de texto** configurables; contraste 4.5:1/3:1.
- Áreas interactivas **≥ 44×44 px lógicos** (ratón y táctil) o el mínimo de la
  plataforma de destino (`SKILL.md` §1.3).
- Layout con el motor del toolkit (flexbox/Taffy, `Layout` de Slint); evita
  tamaños absolutos; prueba a 100 %/150 %/200 % de escala del SO.
- Componentes pequeños y reutilizables; **un componente = una responsabilidad**;
  estilos encapsulados en el componente.

## 5.4 UX en Rust

Modela los cuatro estados como tipo, no como banderas sueltas:
```rust
enum Load<T> { Idle, Loading, Ready(T), Empty, Failed(UserError) }

struct UserError { message: String, can_retry: bool }   // lo que ve la persona
// El error técnico (thiserror) se registra con `tracing`; a la UI solo llega
// un mensaje humano: qué pasó, por qué y qué hacer. Nada de `{:?}` crudo.
```
- Botón de mutación **deshabilitado + progreso** mientras corre.
- **Deshacer** (toast/snackbar propio, `notifications.md`) antes que diálogo de confirmación.
- Microcopy humano (`SKILL.md` §1.2, punto 12). Errores de dominio → mensajes localizables.

## 5.5 IX en Rust

- **Modo inmediato (egui):** la UI se recalcula cada frame, así que el
  seguimiento del puntero es natural; para animar usa los ayudantes del
  contexto (p. ej. `animate_bool`/`animate_value_with_time`) y pide redibujo
  mientras dure; como el estado se reevalúa, las animaciones **son
  interrumpibles por diseño**.
- **MVU retenido (iced, Slint):** modela el valor animado en el estado y avanza
  con ticks/animaciones del toolkit; los *springs* y el *momentum* se calculan
  en `update` (guarda posición y velocidad) o con las animaciones del DSL.
- **Arrastre:** sigue al puntero en cada evento; al soltar, asienta con
  spring/decay usando la **velocidad medida**; umbral + retorno si se cancela.
- **Alternativas a gestos:** botones/atajos de teclado; foco visible; orden de
  tabulación lógico.
- **Reducir movimiento:** no hay API común entre toolkits → añade un **ajuste
  de la app** (y lee el del SO donde exista) que sustituya springs por cambio
  directo/fundido.
- **Accesibilidad:** AccessKit es el puente de Rust a los lectores de pantalla;
  expón rol, nombre y valor de cada control; **kittest** permite probar GUI
  usando AccessKit. En Tauri/web, usa ARIA (`web-python.md`).
- **Notificaciones:** del sistema con `notify-rust` o el plugin de
  notificaciones de Tauri (pide permiso); toasts in-app según `notifications.md`.

## 5.6 Idioms y calidad

- **Errores:** `Result<T, E>`; **`thiserror`** en librerías (tipos de error
  propios), **`anyhow`** en binarios (contexto); `?` para propagar; **sin
  `unwrap()`/`expect()` en producción** salvo invariantes demostrables;
  `panic!` solo para estados irrecuperables.
- **Propiedad:** prefiere **préstamos** a `clone()`; iteradores a bucles
  manuales; `Cow` cuando haya copia condicional; lifetimes solo cuando haga falta.
- **Async:** `tokio`; no mantengas un `Mutex` bloqueante a través de un
  `.await`; tareas con cancelación explícita; tipos `Send + Sync` cuando crucen
  hilos.
- **API:** implementa `Debug`, `Clone`, `PartialEq` donde proceda; nombres según
  RFC 430; documenta con `///`; campos privados y traits *sealed* para
  evolucionar sin romper; codifica invariantes en tipos (*newtypes*).
- **`unsafe`:** evítalo; `#![forbid(unsafe_code)]` salvo FFI justificado.
- **Logging:** `tracing` estructurado; no `println!` en librerías.

```toml
# Cargo.toml — lints (los grupos con prioridad negativa para poder afinar lints sueltos)
[lints.rust]
unsafe_code = "forbid"

[lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
unwrap_used = "warn"
expect_used = "warn"
```
```rust
#[derive(Debug, thiserror::Error)]
pub enum SaleError {
    #[error("producto no encontrado: {0}")]
    ItemNotFound(String),
    #[error("stock insuficiente para {sku}")]
    InsufficientStock { sku: String },
    #[error(transparent)]
    Db(#[from] rusqlite::Error),
}
```
**Pipeline de calidad (obligatorio en CI):** `cargo fmt --check` ·
`cargo clippy --all-targets -- -D warnings` · `cargo test` ·
`cargo machete` (o `cargo udeps`) para dependencias sin usar · `cargo deny
check` (licencias y vulnerabilidades) · opcional `cargo vet`/`cargo nextest`.
Pruebas: unitarias + integración; `proptest` (propiedades), `criterion`
(benchmarks), `tempfile`.

## 5.7 IPV en Rust (resumen; reglas completas en `ipv-pos.md`)

- **Dinero:** `i64` en **unidades menores** (centavos) con *newtype*
  `struct Money(i64)`; impuestos/porcentajes con **`rust_decimal`**; nunca
  `f32/f64` para dinero; define y **testea el redondeo**; descuentos que no
  dejen el total negativo.
- **Persistencia local:** SQLite con `rusqlite` o `sqlx`; `PRAGMA journal_mode=WAL`,
  `foreign_keys=ON`; migraciones versionadas; **una transacción por venta**.
- **Idempotencia:** `UNIQUE(operation_id)` y `INSERT … ON CONFLICT DO NOTHING`.
- **Sync:** worker `tokio` con cola local, reintentos con *backoff* y push-pull
  por `last_sync_at`; UI nunca espera a la red.
- Con Tauri: comandos `async` que no bloquean; la UI web sigue `web-python.md`.

## 5.8 Checklist Rust
- [ ] ¿Núcleo de dominio separado de la UI (crates distintos)?
- [ ] ¿Hilo de UI libre (trabajo por canales/tareas)?
- [ ] ¿Tokens de tema en un módulo, sin literales sueltos?
- [ ] ¿Estados `Load<T>` y mensajes de error humanos (`UserError`)?
- [ ] ¿AccessKit/ARIA, foco y teclado cubiertos; reduced-motion como ajuste?
- [ ] ¿`thiserror`/`anyhow`, sin `unwrap()` en producción, `unsafe` prohibido?
- [ ] ¿`fmt`, `clippy -D warnings`, `test`, `machete/udeps`, `deny` en CI?
- [ ] ¿Dinero en `i64` minor units + `Decimal`, operaciones idempotentes?

---
