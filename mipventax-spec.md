# MIPVentaX — Especificación maestra de reescritura

**Producto:** MIPVentaX
**Núcleo:** Rust · **Desktop:** Tauri 2 · **Android:** Kotlin/Compose · **iOS:** SwiftUI
**Referencia de comportamiento:** repo actual (Kotlin/Room) — se conserva la lógica de negocio y los flujos, no el código.

> Documento de feedback para arena.ai. Cada fila con ID es **atómica**, **verificable** y **vinculante**.
> Léelo completo antes de codificar. Las filas marcadas `⚠ DECISIÓN` requieren confirmación del dueño.

---

## Tabla 0 — Protocolo de uso (USE)

| ID | Regla |
|---|---|
| USE-01 | Cada fila es atómica. No agrupar, no omitir, no reinterpretar. |
| USE-02 | El campo **"Prohibido"** es vinculante. Una solución que lo viole se rechaza aunque funcione. |
| USE-03 | El **"Criterio de aceptación"** es la única definición de "hecho". |
| USE-04 | Si una fila es `⚠ DECISIÓN`, detente y pregunta. No elijas por defecto. |
| USE-05 | Los IDs se citan en commits, PRs y tests (`// ARQ-03`, `test:SYN-04`). |
| USE-06 | El repo actual es **referencia de comportamiento**, no código a portar línea a línea. |
| USE-07 | Idioma de producto y de mensajes al usuario: **español (Cuba)**. Identificadores y comentarios técnicos también en español. |
| USE-08 | Toda decisión `⚠` debe quedar resuelta antes de empezar la fase FAS que la toca. |
| USE-09 | El feedback de cada iteración se devuelve en la **Tabla 18**. |

---

## Tabla 1 — Arquitectura y fronteras (ARQ)

| ID | Decisión | Especificación | Prohibido | Criterio de aceptación |
|---|---|---|---|---|
| ARQ-01 | Núcleo único | **Toda** regla de negocio, validación, cálculo monetario, persistencia, licencia, cifrado, respaldo, sync y multi-local vive en Rust. | Duplicar reglas en Kotlin/Swift/TS. | Grep en `android/`, `ios/`, `desktop/` no encuentra cálculos de negocio. |
| ARQ-02 | Fachada única | Rust expone **una sola API** `MIPVentaXCore` (UniFFI + comandos Tauri). Resto de crates `pub(crate)`. | Exponer `rusqlite`, `ed25519`, `chacha20` en la fachada. | La API pública solo usa tipos propios (`Cup`, `Cantidad`, `Venta`, `MIPVentaXError`). |
| ARQ-03 | Sin lógica en UI | UI solo pinta estado, envía intenciones, muestra errores tipados. | `if (stock > 0)` en Kotlin/Swift/TS para decidir negocio. | La UI no hace aritmética de dinero ni importa modelos de persistencia. |
| ARQ-04 | Persistencia única | **Una** base SQLite (SQLCipher) por dispositivo, gestionada por Rust, WAL + `foreign_keys=ON`. | Room/CoreData/SwiftData/IndexedDB para negocio. | Room y CoreData no aparecen en `build.gradle.kts`/`Package.swift`. |
| ARQ-05 | Offline-first | La app arranca, vende, cierra turno y respalda **sin red**. Red solo para licencia, sync y actualización. | Bloquear la app por falta de conexión. | Modo avión: venta + cierre + respaldo cifrado completos. |
| ARQ-06 | Dinero entero | `Cup` es `i64` en **centavos**. Redondeo half-up en un único punto. | `f64`/`Double`/`Float` para dinero. | Test de propiedad: `suma(detalles) == total` sobre 10⁶ ventas aleatorias. |
| ARQ-07 | Tiempo inyectable | `Clock` como trait. Producción `SystemClock`; tests `FixedClock`. Zona `America/Havana`. | `Instant::now()` fuera del adaptador. | Tests de expiración de licencia y turno con reloj fijo, sin `sleep`. |
| ARQ-08 | Errores tipados | `MIPVentaXError` enum con `code` estable, mensaje es-CU, variantes de negocio e infraestructura. | `panic!`, `unwrap()` en rutas de usuario, excepciones genéricas. | Cada variante tiene test que la provoca y mensaje verificado. |
| ARQ-09 | i18n es-CU | Catálogo `strings.es-CU.json` canónico; generador produce `.xml` (Android), `.strings` (iOS) y `.json` (Tauri). | Strings hardcodeados en UI. | Cambiar una cadena en el catálogo cambia las 3 plataformas. |
| ARQ-10 | Tokens de diseño | `tokens.json` canónico → generador produce `MIPVentaXTheme.kt`, `MIPVentaXTheme.swift`, `tokens.css`. | Colores definidos tres veces. | Un cambio en `tokens.json` regenera las 3 plataformas en CI. |
| ARQ-11 | Simetría de plataformas | Las 3 plataformas pueden ser **principal** o **secundaria**. La diferencia es de rol en runtime, no de binario. | Un binario "solo principal" o "solo secundaria". | El mismo APK/IPA/binario puede arrancar en cualquiera de los dos roles. |
| ARQ-12 | Rol en runtime | El rol (`Principal` / `Secundaria`) se decide en primer arranque o por vinculación y se persiste. | Rol hardcodeado por plataforma. | Cambiar rol requiere re-vinculación explícita, no reinstalación. |
| ARQ-13 | Modo de uso | `MonoUsuario` (sin sync) y `Multiusuario` (principal + secundarias) son modos del mismo producto. | Dos productos separados. | El modo se elige en onboarding y se puede migrar de mono a multi (ver USR-05). |
| ARQ-14 | Multi-local | `Local` es entidad de primer nivel. Toda venta, turno, producto, insumo y servicio pertenece a un local. | Datos globales sin local. | Un usuario con 2 locales ve datos filtrados por local activo; el owner ve consolidado. |
| ARQ-15 | Migraciones | Versionadas, deterministas, alineadas con el histórico actual (v5–v21). | `CREATE TABLE` ad-hoc en runtime. | `PRAGMA user_version` avanza solo por migración registrada. |
| ARQ-16 | ⚠ DECISIÓN | Framework del frontend Tauri: React / Svelte / Solid / Vue. | Elegir sin confirmación. | Dueño confirma. |
| ARQ-17 | ⚠ DECISIÓN | ¿El escritorio puede crear hotspot o solo unirse a WiFi? | Asumir sin confirmar. | Dueño confirma (afecta SYN-02). |

---

## Tabla 2 — Crates del núcleo Rust (RUST)

| ID | Crate | Responsabilidad | API pública mínima | Tests obligatorios |
|---|---|---|---|---|
| RUST-01 | `mipventax-core` | Tipos base: `Cup`, `Cantidad`, `Clock`, `AppResult`, `MIPVentaXError`, `Hex`, `LocalId`, `Rol`. Sin I/O. | `Cup::of_pesos`, `Cup::centavos`, `AppResult<T>`, `Rol::{Principal,Secundaria}` | Propiedades de dinero, overflow, redondeo, `Cantidad` decimal. |
| RUST-02 | `mipventax-domain` | Modelos + casos de uso (producto, insumo, servicio, elaboración, venta, turno, conteo, perfil, precios, ficha costo, estadísticas, top3, periodo, resumen, local, cliente fijo). | Structs inmutables, constructores validantes, `UseCase` traits. | Golden tests de cada caso de uso. |
| RUST-03 | `mipventax-data` | Repositorios SQLite, migraciones, transacciones, DAOs, filtro por `local_id`. | `ProductoRepo`, `VentaRepo`, `TurnoRepo`, `InsumoRepo`, `ServicioRepo`, `PrecioRepo`, `PerfilRepo`, `ConfigRepo`, `GestionRepo`, `LocalRepo`, `SyncRepo`. | `:memory:` + SQLCipher real; round-trip por entidad; migración 5→21; aislamiento por local. |
| RUST-04 | `mipventax-crypto` | AEAD (XChaCha20-Poly1305), KDF (Argon2id), Ed25519, hashing de dispositivo. | `Aead::seal/open`, `Kdf::derive`, `Signer::sign/verify`. | Vectores golden, tamper detection, KDF params. |
| RUST-05 | `mipventax-licencia` | **Solo verificación** de licencia: codec GL, `CodigoLicencia`, `LicenciaCorta`, `SolicitudCifrada`, `SubToken`, `TrustDirectory`, revocaciones, frescura. | `LicenseManager`, `LicenseValidator`, `LicenseState`, `TrustDirectory`. | Vectores golden, canonical AAD, revocación, frescura. **No firma licencias.** |
| RUST-06 | `mipventax-respaldo` | Formato `.mipventax`, cifrado, import/export, progreso por etapas, backup previo. | `exportar(bytes, clave)`, `importar(bytes, clave)`. | Round-trip, truncado, ajeno, contraseña mala, versión. |
| RUST-07 | `mipventax-sync` | Protocolo principal/secundaria, relay, canal cifrado, bandeja de comandos, huella, reintento, copia de base, descubrimiento LAN/hotspot. | `RelayPrincipal`, `RelaySync`, `ClienteSync`, `ServidorSync`, `BandejaComandos`, `EjecutorComandos`, `Descubrimiento`. | Idempotencia, dedupe, orden, reconexión, huella, copia de base, descubrimiento en hotspot/WiFi. |
| RUST-08 | `mipventax-multilocal` | Reglas de locales: activo, consolidado, permisos por local, cambio de local en runtime. | `LocalManager`, `LocalActivo`, `Consolidado`. | Owner ve consolidado; empleado ve solo su local asignado. |
| RUST-09 | `mipventax-ffi` | Fachada UniFFI (`MIPVentaXCore`) + DTOs estables. | `MIPVentaXCore::new(config)`, métodos `async` por módulo. | Genera bindings Kotlin y Swift sin warnings. |
| RUST-10 | `mipventax-tauri` | Comandos Tauri 2, gestión de estado, eventos al frontend. | `#[tauri::command]` por caso de uso. | `cargo test` + test E2E de un comando. |
| RUST-11 | `mipventax-cli` | Herramienta de desarrollo: seed, dump, vectores golden, simulación de sync. | Subcomandos `seed`, `dump`, `vectors`, `sync-sim`. | Excluida del bundler. |

---

## Tabla 3 — FFI y bindings (FFI)

| ID | Requisito | Detalle | Criterio de aceptación |
|---|---|---|---|
| FFI-01 | UniFFI | `uniffi-rs` con proc-macro. Salida `mipventax.kt` y `MIPVentaX.swift`. | `cargo build` genera bindings; compilan sin warnings. |
| FFI-02 | Async nativo | Métodos `async` de UniFFI. Kotlin `suspend`, Swift `async throws`. | Llamadas a BD no bloquean el hilo de UI. |
| FFI-03 | Errores | `MIPVentaXError` → `MIPVentaXException` (Kotlin) / `MIPVentaXError: Error` (Swift) con `code` estable. | Test por código y mapeo verificado. |
| FFI-04 | DTOs estables | Tipos inmutables, sin referencias a Rust. | Cambiar un campo rompe compilación en las 3 plataformas. |
| FFI-05 | Ciclo de vida | `MIPVentaXCore` una vez por proceso; `close()` libera BD y cancelables. | Doble `close()` sin panic. |
| FFI-06 | Android ABI | `aarch64`, `armv7`, `x86_64` (emulador). Empaquetado en `jniLibs`. | `./gradlew assembleDebug` produce APK con 3 ABIs. |
| FFI-07 | iOS | `XCFramework` con `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `x86_64-apple-ios-sim`. | Xcode linkea sin símbolos faltantes. |
| FFI-08 | Desktop | Rust enlazado en el binario Tauri (mismo crate). | Un solo binario, sin sidecar. |
| FFI-09 | Seguridad FFI | Sin punteros crudos, sin `Vec<u8>` sin longitud, `catch_unwind` en la fachada. | Panic en Rust no tumba la app. |
| FFI-10 | Rol en FFI | `MIPVentaXCore::rol()` devuelve `Rol::{Principal,Secundaria}`; los use cases reciben el rol. | Cambiar rol cambia las operaciones disponibles, no el binario. |

---

## Tabla 4 — Modelo de datos (DB)

> **Toda** tabla de negocio incluye `local_id` obligatorio (FK a `local`) y `auditoria` append-only.

| ID | Entidad | Campos clave | Reglas | Índices |
|---|---|---|---|---|
| DB-01 | `local` | `id`, `nombre`, `direccion`, `activo`, `creado_en` | Mínimo 1 local activo. | `nombre` |
| DB-02 | `producto` | `id`, `local_id`, `categoria`, `nombre`, `precio_costo`, `precio_venta`, `cantidad`, `activo`, `creado_en` | Precio venta ≥ costo (advertir, no bloquear). Stock ≥ 0. | `(local_id, categoria, nombre)`, `(local_id, nombre)` |
| DB-03 | `insumo` | `id`, `local_id`, `nombre`, `unidad`, `costo`, `cantidad`, `activo` | `Cantidad` decimal escala 3. | `(local_id, nombre)` |
| DB-04 | `servicio` | `id`, `local_id`, `nombre`, `precio`, `activo` | — | `(local_id, nombre)` |
| DB-05 | `elaboracion` | `id`, `producto_id`, `insumo_id`, `cantidad` | FK a producto e insumo; receta única por par. | `(producto_id)` |
| DB-06 | `venta` | `id`, `local_id`, `turno_id`, `fecha`, `metodo_pago`, `total`, `transaccion_json`, `cliente_fijo_id`, `vendedor` | `total` = suma de detalles. Inmutable tras registrar (solo corrección auditada). | `(local_id, turno_id, fecha)`, `(local_id, fecha)` |
| DB-07 | `detalle_venta` | `venta_id`, `producto_id`, `nombre`, `categoria`, `cantidad`, `precio_base`, `precio_unitario`, `costo_unitario` | Snapshot de nombre/precio al momento. | `(venta_id)` |
| DB-08 | `turno` | `id`, `local_id`, `abierto_en`, `cerrado_en`, `abierto_por`, `cerrado_por`, `resumen_json`, `conteo_json` | Solo un turno abierto por local a la vez. | único parcial `(local_id) WHERE cerrado_en IS NULL` |
| DB-09 | `movimiento` | `id`, `local_id`, `turno_id`, `tipo`, `importe`, `motivo`, `creado_en` | Correcciones auditadas. | `(turno_id, tipo)` |
| DB-10 | `cliente_fijo` | `id`, `local_id`, `nombre`, `ci`, `telefono`, `activo` | CI 11 dígitos. | `(local_id, ci)` único |
| DB-11 | `perfil` | `id`, `nombre`, `apellidos`, `ci`, `telefono`, `nombre_negocio`, `logo_path`, `tarjeta_pago_id`, `telefono_pago_id`, `rol`, `modo_uso` | Fila única por dispositivo. | PK `id=1` |
| DB-12 | `tarjeta` / `telefono` | `id`, `numero`, `etiqueta`, `local_id` | — | `(local_id)` |
| DB-13 | `precio` | `id`, `producto_id`, `precio`, `vigente_desde` | Histórico; una vigente por producto. | `(producto_id, vigente_desde)` |
| DB-14 | `gestion_inventario` | `id`, `local_id`, `fecha`, `tipo`, `datos_json` | Append-only. | `(local_id, fecha)` |
| DB-15 | `ficha_costo` | `id`, `producto_id`, `costo_calculado`, `fecha` | Append-only. | `(producto_id, fecha)` |
| DB-16 | `sync_comando` | `id`, `huella`, `local_id`, `origen`, `payload`, `estado`, `intentos` | `huella` única; dedupe. | `huella` único, `(estado)` |
| DB-17 | `auditoria` | `id`, `entidad`, `entidad_id`, `local_id`, `accion`, `antes_json`, `despues_json`, `fecha`, `autor` | Append-only, no borrable desde UI. | `(entidad, entidad_id)` |
| DB-18 | `vinculacion` | `id`, `rol`, `dispositivo_id`, `clave_publica`, `creado_en`, `revocada_en` | Solo principal conoce a sus secundarias. | `(dispositivo_id)` único |
| DB-19 | `licencia_local` | `id`, `estado`, `tipo`, `vence`, `lic_id`, `huella_emisor`, `actualizado_en` | Append-only de estados. | `(actualizado_en)` |
| DB-20 | Cifrado | SQLCipher AES-256. Clave de 32 B desde Keystore/Keychain/DPAPI-Keyring. | Clave nunca en logs ni en disco plano. | — |
| DB-21 | WAL + FK | `journal_mode=WAL`, `foreign_keys=ON`, `busy_timeout=5000`. | — | — |
| DB-22 | Migraciones | Deterministas, idempotentes, test de ida y vuelta 5→21 + migraciones nuevas. | Prohibido `DROP` sin copia. | — |

---

## Tabla 5 — Modos de uso y roles (USR)

| ID | Concepto | Especificación | Prohibido | Criterio de aceptación |
|---|---|---|---|---|
| USR-01 | `MonoUsuario` | Un solo dispositivo, un solo usuario, sin sync. Todas las funciones disponibles. | Forzar sync en mono. | Onboarding permite elegir mono y la app funciona completa offline. |
| USR-02 | `Multiusuario` | Un dispositivo **principal** (dueño) + N **secundarias** (empleados). Datos fluyen secundaria → principal. | Secundaria como fuente de verdad. | La principal tiene la BD autoritativa; las secundarias envían comandos. |
| USR-03 | Rol `Principal` | Dueño del negocio. Ve consolidado multi-local, gestiona licencia, empleados, locales, precios, respaldo, actualización. | Principal sin acceso a licencia. | El dueño puede: crear locales, invitar empleados, ver consolidado, gestionar licencia. |
| USR-04 | Rol `Secundaria` | Empleado. Ve su(s) local(es) asignado(s). Puede vender, abrir/cerrar turno, gestionar stock de su local. **No** gestiona licencia ni locales ni empleados. | Secundaria editando licencia o creando locales. | La UI de secundaria no muestra esas pantallas; el FFI las rechaza. |
| USR-05 | Migración mono → multi | El dueño activa multi desde Ajustes; el dispositivo actual se convierte en principal; se pueden vincular secundarias. | Perder datos al migrar. | Test: mono con datos → multi → los datos siguen íntegros. |
| USR-06 | Asignación de local | Cada secundaria tiene un `local_id` asignado por el principal. | Secundaria viendo todos los locales. | Empleado solo ve su local; el owner ve selector de local + consolidado. |
| USR-07 | Revocación | El principal puede revocar una secundaria; la secundaria pierde acceso al siguiente sync. | Revocación silenciosa. | La secundaria muestra "acceso revocado" y bloquea operaciones. |
| USR-08 | ⚠ DECISIÓN | ¿Puede una secundaria abrir turno sin conexión al principal? | Asumir. | Dueño confirma (afecta SYN-08 y política de conflictos). |
| USR-09 | ⚠ DECISIÓN | ¿La licencia cubre N secundarias o es por dispositivo? (consolida con LIC-17) | Asumir. | Dueño confirma. |

---

## Tabla 6 — Multi-local (LOC)

| ID | Requisito | Detalle | Criterio de aceptación |
|---|---|---|---|
| LOC-01 | Entidad `Local` | Nombre, dirección, activo. Mínimo 1 activo. | Crear, editar, desactivar local desde el principal. |
| LOC-02 | Aislamiento | Toda consulta de negocio filtra por `local_id`. | Test: 2 locales con productos homónimos no se mezclan. |
| LOC-03 | Local activo | La UI tiene un `LocalActivo` persistido por dispositivo. | Cambiar de local en runtime recarga datos. |
| LOC-04 | Consolidado | El principal puede ver "Todos los locales" (suma de ventas, stock, turnos). | Test: consolidado = suma de locales. |
| LOC-05 | Secundaria por local | Cada secundaria está atada a un local. | Empleado no ve selector de local. |
| LOC-06 | Precios por local | Los precios y el catálogo pueden diferir por local. | Cambiar precio en local A no afecta local B. |
| LOC-07 | Turno por local | Un turno abierto por local, no global. | Abrir turno en A no bloquea turno en B. |
| LOC-08 | Sync multi-local | Los comandos llevan `local_id`; el principal aplica por local. | Test: secundarias de locales distintos convergen sin colisión. |

---

## Tabla 7 — Módulos funcionales (MOD)

| ID | Módulo | Flujos | Reglas de negocio (Rust) | Disponible en | Prioridad |
|---|---|---|---|---|---|
| MOD-01 | Inicio | Banner licencia, alertas, Top 3, resumen período, gráficos, abrir/cerrar turno, selector de local | `Estadisticas::serie`, `ResumenGeneral`, `Top3`, `Periodo` | Las 3 (principal); secundaria limitado a su local | P0 |
| MOD-02 | Venta | Productos, carrito, método pago (efectivo/transferencia), QR, captura SMS, datos cliente, confirmar | `CotizarVenta`, `RegistrarVenta`, `PlanificadorVenta`, `SesionVenta`, extracción nº transacción | Las 3 | P0 |
| MOD-03 | Turno/Caja | Apertura con fondo, cierre con conteo de billetes, inventario, arqueo, diferencias | `AbrirTurno`, `CerrarTurno`, `FondoSugerido`, `RegistrarMovimientoCaja`, `CierreConteo` | Las 3 | P0 |
| MOD-04 | Inventario | Lista, filtros, búsqueda, tarjetas, entradas/salidas, ajustes | `InventarioFiltro`, `Stock`, `GestionInventario` | Las 3 | P0 |
| MOD-05 | Insumos | CRUD, unidades, costo, recetas | `InsumoFormLogic`, `Recetas` | Las 3 | P1 |
| MOD-06 | Servicios | CRUD, precios | `ServicioFormLogic` | Las 3 | P1 |
| MOD-07 | Productos/Elaborados | CRUD, receta, costo calculado | `ProductoFormLogic`, `Elaboracion`, `CalculoCambio` | Las 3 | P0 |
| MOD-08 | Precios | Lista, cambio masivo, histórico, por local | `PreciosLogic` | Las 3 | P1 |
| MOD-09 | Registros | Ventas, turnos, movimientos, clientes fijos, modificar venta, filtros guardados | `RegistrosLogic`, `TurnoLogic`, `ModificarVenta`, `MovimientoAcciones` | Las 3 | P1 |
| MOD-10 | Perfil | Datos personales/negocio, logo, tarjetas/teléfonos de cobro | `PerfilLogic` | Las 3 | P1 |
| MOD-11 | Pago electrónico | Lista tarjetas/teléfonos, elegir, QR | `PagoElectronicoLogic`, `PagoQr` | Las 3 | P1 |
| MOD-12 | Licencia | Estado, solicitud, activación, transferencia, trial, recuperación | `LicenseManager`, `LicenseState`, `TrialViewModel` | **Solo principal** | P0 |
| MOD-13 | Respaldo | Exportar/importar `.mipventax`, contraseña, progreso | `mipventax-respaldo` | **Solo principal** | P0 |
| MOD-14 | Sincronización | Vincular secundaria (QR), relay, estado, reintento | `mipventax-sync` | **Solo principal** | P2 |
| MOD-15 | Onboarding | Recorridos por módulo, preferencias | `OnboardingLogic`, `RecorridoModulo` | Las 3 | P2 |
| MOD-16 | Ajustes | Pantallas, actualización, ayuda, soporte | `AjustesLogic`, `GestorActualizacion` | Las 3 (algunos ítems solo principal) | P1 |
| MOD-17 | Ayuda/Soporte | Manual contextual, ficha de contacto | `AyudaContenido` | Las 3 | P2 |
| MOD-18 | Notificaciones | Sync, turno, operaciones en curso | `NotificadorOperaciones`, `ReglasNotificacion` | Las 3 | P2 |
| MOD-19 | Actualización | Comprobar, descargar, instalar, reiniciar, bloqueo obligatorio | `GestorActualizacion`, `BloqueoActualizacion`, `RespaldoPrevio` | Las 3 | P1 |
| MOD-20 | Locales | CRUD, local activo, consolidado | `LocalManager` | **Solo principal** | P0 |
| MOD-21 | Empleados | Invitar, asignar local, revocar | `EmpleadoManager` | **Solo principal** | P1 |

---

## Tabla 8 — Licenciamiento (LIC) con generador separado

> **Decisión de arquitectura**: el **generador de licencias vive fuera del proyecto**, en una herramienta separada que solo el dueño ejecuta. La app **solo verifica**. La clave privada de firma **nunca** entra al proyecto.

| ID | Requisito | Detalle | Criterio de aceptación |
|---|---|---|---|
| LIC-01 | Generador separado | Repo/herramienta aparte `mipventax-license-generator` (CLI + GUI mínima). No se incluye en la app ni en el binario. | La app no contiene la clave privada de firma. |
| LIC-02 | Firma fuera | El generador firma con Ed25519; la app verifica con la clave pública en `TrustDirectory`. | Grep de `private key`/`seed` en `app/` = 0. |
| LIC-03 | Estados | `Trial(n)`, `TrialExpired`, `Active(tipo, vence, id)`, `Expired(tipo)`, `Perpetual(id)`, `Rejected`, `None`. | Cada estado tiene test de transición. |
| LIC-04 | Tipos | `MENSUAL`, `TRIMESTRAL`, `ANUAL`, `PERPETUA` (⚠ confirmar catálogo final). | Enum cerrado y versionado. |
| LIC-05 | AAD canónico | Orden de campos fijo, sin ambigüedad, vector golden reproducible. | Vector golden en Rust, Kotlin y Swift. |
| LIC-06 | Codec GL | `CodigoLicencia`, `LicenciaCorta`, `SolicitudCifrada`, `SubToken`, `ListaRevocaciones`. | Round-trip y tamper detection. |
| LIC-07 | Trust | `TrustDirectory` con `directorio-bootstrap.json`, revocaciones firmadas, frescura de solicitud. | Revocación invalida licencia en ≤ 1 verificación. |
| LIC-08 | Dispositivo | `DeviceId` estable por plataforma; binding en solicitud y activación. | Copiar licencia a otro dispositivo → `Rejected`. |
| LIC-09 | Secundaria | `SubToken` con permiso limitado; `VerificadorPermisoSecundaria`. | Secundaria sin token no opera. |
| LIC-10 | Redemption | `RedeemClient` / `RedeemContract` opcional (solo si hay red). | Sin red, activación por mensaje pegado funciona. |
| LIC-11 | Puerta | `RootViewModel`/`MIPVentaXRoot` decide `Bloqueo` vs `Main`; perpetua nunca bloquea; expiración en caliente → bloqueo sin reiniciar. | Test: perpetua → mensual vencida en vivo → bloqueo. |
| LIC-12 | Trial | Trial por dispositivo, contador visible, no reiniciable trivialmente. | Reinstalar no reinicia trial (o documentado si no se puede evitar). |
| LIC-13 | Cripto en Rust | Toda verificación en Rust; plataforma solo aporta `DeviceId` y almacén seguro. | Kotlin/Swift no importan librerías Ed25519. |
| LIC-14 | Transferencia | `LicenciaTransferida` con estado explícito y confirmación. | Flujo completo E2E. |
| LIC-15 | Sencillez usuario | Activación por: pegar mensaje, escanear QR, o abrir enlace. Sin pasos técnicos. | Un usuario no técnico activa en ≤ 3 pasos. |
| LIC-16 | Modo desarrollo | `ModoDesarrollo` solo en debug, nunca en release. | `BuildConfig.DEBUG` o equivalente en las 3 plataformas. |
| LIC-17 | ⚠ DECISIÓN | ¿La licencia cubre N secundarias o es por dispositivo? | Dueño confirma. |
| LIC-18 | ⚠ DECISIÓN | ¿El generador es CLI, GUI, o ambos? | Dueño confirma. |

---

## Tabla 9 — Seguridad y cifrado (SEC)

| ID | Activo | Protección | Dónde vive la clave | Criterio |
|---|---|---|---|---|
| SEC-01 | BD SQLite | SQLCipher AES-256 | Keystore/Keychain/DPAPI-Keyring | BD ilegible sin keystore. |
| SEC-02 | Respaldo `.mipventax` | XChaCha20-Poly1305 + Argon2id | Derivada de contraseña | Sin contraseña correcta → error tipado. |
| SEC-03 | Licencia | Ed25519 (verificación en app, firma en generador externo) | Pública en `TrustDirectory`; privada **fuera** del proyecto | Firma inválida → `Rejected`. |
| SEC-04 | Sync | Canal cifrado con clave de sesión derivada del emparejamiento | Efímera en memoria | Sniffer LAN no lee payload. |
| SEC-05 | Pantalla | `FLAG_SECURE` / iOS blur / Tauri prevent capture | — | Captura bloqueada o difuminada. |
| SEC-06 | DataStore | `SecureDataStore` con AEAD | Keystore/Keychain | Archivo plano ilegible. |
| SEC-07 | Logs | Cero secretos, cero PII en producción | — | Grep de `password`, `token`, `key` en logs = 0. |
| SEC-08 | Auditoría | Tabla `auditoria` append-only | — | Modificar venta deja rastro antes/después. |
| SEC-09 | Backup previo | Antes de actualizar, `RespaldoPrevio` automático | — | Actualización fallida restaura. |
| SEC-10 | Panic safety | `catch_unwind` en FFI | — | Panic en Rust no tumba la app. |
| SEC-11 | Revocación | Lista firmada de dispositivos revocados | — | Dispositivo revocado no opera. |

---

## Tabla 10 — Respaldo (BKP)

| ID | Paso | Formato / Regla | Criterio |
|---|---|---|---|
| BKP-01 | Cabecera | Magic `MIPVENTAX`, `u16 version`, JSON de cabecera en claro (KDF, nonce, fecha, versión app) | Parser rechaza magic/versión desconocida. |
| BKP-02 | Cifrado | Cuerpo chunked XChaCha20-Poly1305; AAD = cabecera canónica | Alterar cabecera → fallo de apertura. |
| BKP-03 | KDF | Argon2id con parámetros en cabecera, mínimos impuestos | Parámetros débiles rechazados al importar. |
| BKP-04 | Contraseña | **Obligatoria por defecto**; desactivar es explícito y advierte | `SIN_CONTRASENA` no existe por defecto. |
| BKP-05 | Progreso | Etapas nombradas (`1 de 3 …`) | UI muestra etapa; cancelable. |
| BKP-06 | Import | Reemplaza **todo** el estado; valida antes de tocar nada | Truncado/ajeno/contraseña mala no modifica BD. |
| BKP-07 | Resultado | `Respaldo guardado` / `Respaldo importado` con nombre de archivo | E2E: export → modificar → import → estado original. |
| BKP-08 | Backup previo | Automático antes de actualización | Restaura si la actualización falla. |
| BKP-09 | Sin PDF | Solo `.mipventax` | No hay opción "Documento PDF". |
| BKP-10 | Multi-local | El respaldo incluye todos los locales del principal. | Importar restaura todos los locales. |
| BKP-11 | Secundaria | La secundaria **no** exporta respaldo; solo el principal. | UI de secundaria sin botón "Exportar respaldo". |

---

## Tabla 11 — Sincronización principal/secundaria (SYN)

> Transporte soportado: **hotspot móvil**, **misma WiFi**, **datos móviles** (relay opcional). El descubrimiento y la elección de transporte son transparentes para el usuario.

| ID | Componente | Protocolo | Criterio |
|---|---|---|---|
| SYN-01 | Descubrimiento | `Descubrimiento` con mDNS + broadcast UDP. Detecta principal en hotspot o WiFi. | Secundaria encuentra principal en LAN/hotspot. |
| SYN-02 | Hotspot | El principal (móvil) puede crear hotspot; la secundaria se conecta. En desktop, solo WiFi. | Test: hotspot creado desde app → secundaria descubre y conecta. |
| SYN-03 | WiFi | Ambos en misma red; descubrimiento por mDNS. | Test: 2 dispositivos en misma WiFi se descubren. |
| SYN-04 | Datos móviles | Relay opcional cuando no hay LAN. ⚠ decisión de alcance. | Dueño confirma si se incluye relay. |
| SYN-05 | Emparejamiento | QR (`QrVinculacion`) con clave pública + token efímero. | Sin QR válido no hay sesión. |
| SYN-06 | Canal | `CanalCifrado` sobre TCP (`SocketRelay`) con frames length-prefixed. | Tamper → cierre de sesión. |
| SYN-07 | Comandos | `BandejaComandos` persistente, `HuellaComando` única, idempotencia. | Reenviar comando no duplica efecto. |
| SYN-08 | Ejecución | `EjecutorComandos` aplica en orden, con `RepositoriosSegunTipo`. | Estado converge en principal y secundaria. |
| SYN-09 | Reconexión | `ReintentoConexion` con backoff exponencial y jitter. | Corte de red → reconecta solo. |
| SYN-10 | Copia inicial | `CopiaBaseSync` cifrada para nueva secundaria. | Secundaria nueva arranca con estado completo. |
| SYN-11 | Cierre remoto | `CierreRemoto` si principal ordena bloqueo/revocación. | Secundaria se bloquea. |
| SYN-12 | Estado UI | `AvisoSync`, `OperacionesEnCurso`. | Usuario ve "sincronizando", "sin conexión", "al día". |
| SYN-13 | Conflictos | ⚠ DECISIÓN: ¿last-write-wins, gana el principal, o merge por dominio? | Dueño confirma (afecta USR-08). |
| SYN-14 | Multi-local | Comandos llevan `local_id`; el principal aplica por local. | Secundarias de locales distintos convergen sin colisión. |
| SYN-15 | Rol en runtime | La secundaria nunca escribe directo en su BD local sin pasar por la bandeja. | Test: operación offline en secundaria se encola y aplica al reconectar. |

---

## Tabla 12 — UI por plataforma (UI)

> Las 3 plataformas comparten jerarquía, textos y tokens. La diferencia es de **rol en runtime**, no de UI base.

| ID | Pantalla | Tauri (desktop) | Android (Compose) | iOS (SwiftUI) | Paridad |
|---|---|---|---|---|---|
| UI-01 | Inicio | Dashboard responsive | `InicioContent` | `InicioView` | Misma jerarquía y textos. |
| UI-02 | Venta | Carrito lateral | `VentaScreen` | `VentaView` | Misma máquina de estados. |
| UI-03 | Turno/Caja | Asistente modal | `CajaUi` | `CajaView` | Mismos pasos. |
| UI-04 | Inventario | Tabla + filtros | `InventarioScreen` | `InventarioView` | Mismos filtros guardados. |
| UI-05 | Licencia | Asistente | `LicenciaScreen` | `LicenciaView` | Mismos estados. **Solo principal.** |
| UI-06 | Respaldo | Asistente | `RespaldoScreen` | `RespaldoView` | Mismas etapas. **Solo principal.** |
| UI-07 | Ajustes | Menú | `AjustesScreen` | `AjustesView` | Mismos ítems; algunos solo principal. |
| UI-08 | Onboarding | Coach marks | `OnboardingScreen` | `OnboardingView` | Mismos recorridos + elección de modo/rol. |
| UI-09 | Ayuda | Manual | `AyudaScreen` | `AyudaView` | Mismo contenido. |
| UI-10 | Locales | Lista + consolidado | `LocalesScreen` | `LocalesView` | **Solo principal.** |
| UI-11 | Empleados | Lista + invitar/revocar | `EmpleadosScreen` | `EmpleadosView` | **Solo principal.** |
| UI-12 | Selector local | Dropdown cabecera | Dropdown | Dropdown | Solo principal; secundaria fija. |
| UI-13 | Accesibilidad | WCAG AA | ATF checks | XCTest a11y | Contraste, tamaño ≥ 48 dp/pt, fuente 2.0 sin recorte. |
| UI-14 | Tema | Claro/oscuro | `MIPVentaXTheme` | `MIPVentaXTheme` | Tokens idénticos. |
| UI-15 | Navegación | Rutas web | `MainScaffold` | `TabView`/`NavigationStack` | Misma profundidad. |
| UI-16 | Errores | Toasts/banners | `MIPVentaXStatusBanner` | Banner | Mismos textos. |
| UI-17 | Estado vacío | Ilustración + CTA | `MIPVentaXIlustraciones` | SF Symbols / assets | Consistente. |

---

## Tabla 13 — Distribución y actualización (DIS)

| ID | Plataforma | Empaquetado | Firma | Actualización | Criterio |
|---|---|---|---|---|---|
| DIS-01 | Desktop | Tauri bundler: `.msi`, `.dmg`, `.AppImage`/`.deb` | Firma por plataforma | Updater Tauri o `GestorActualizacion` | Instalación limpia en 3 SO. |
| DIS-02 | Android | APK + AAB | Keystore de release | `GestorActualizacion` + `InstaladorApk` + `BloqueoActualizacion` | Actualización obligatoria bloquea hasta instalar. |
| DIS-03 | iOS | `.ipa` | Apple Developer | App Store / TestFlight (⚠ decisión) | Dueño confirma. |
| DIS-04 | Versión | Semver + `versionCode` por plataforma | — | — | Un solo número de versión de producto. |
| DIS-05 | CI | GitHub Actions: `cargo test`, `cargo clippy`, `ktlint`, `swiftlint`, builds, tests instrumentados | — | — | PR rojo bloquea merge. |
| DIS-06 | Reproducibilidad | `Cargo.lock`, `gradle.lockfile`, `Package.resolved` versionados | — | — | Build bit-a-bit con mismo toolchain. |
| DIS-07 | Tamaño | Rust `--release` con LTO, `strip`, `panic=abort` (excepto fachada) | — | — | Binario desktop < 15 MB. |
| DIS-08 | Generador licencias | Repo aparte, no distribuido con la app | Firma con clave privada del dueño | Manual | El binario de la app no lo incluye. |

---

## Tabla 14 — Testing y calidad (TST)

| ID | Nivel | Herramienta | Alcance | Umbral |
|---|---|---|---|---|
| TST-01 | Unit Rust | `cargo test` | `core`, `domain`, `crypto`, `licencia`, `respaldo`, `multilocal` | Cobertura ≥ 85 % líneas en `domain`. |
| TST-02 | Integración Rust | `cargo test --test` | `data` con SQLCipher `:memory:` | Cada repo con round-trip + aislamiento por local. |
| TST-03 | Propiedades | `proptest` | Dinero, `Cantidad`, redondeo, sumas | 10⁶ casos por propiedad. |
| TST-04 | Golden | JSON en `tests/golden/` | Licencia, codec GL, respaldo | Byte-exacto. |
| TST-05 | FFI | UniFFI test + Kotlin/Swift | Fachada | Cada método invocable desde ambos. |
| TST-06 | UI Android | Compose test + ATF | Pantallas críticas | Mismos flujos que el repo actual. |
| TST-07 | UI iOS | XCTest + SwiftUI | Pantallas críticas | Paridad con Android. |
| TST-08 | UI Desktop | Playwright/WebDriver | Flujos críticos | Paridad con móvil. |
| TST-09 | Rendimiento | Test de Inicio portado | Inicio con 18 meses | Agregación < 250 ms; resumen < 3000 ms; gráficos < 3000 ms. |
| TST-10 | Seguridad | `cargo audit`, `cargo deny`, SAST | Dependencias | Cero vulnerabilidades altas. |
| TST-11 | Migración | Test de migración portado | 5→21 + nuevas | Ida y vuelta sin pérdida. |
| TST-12 | Accesibilidad | ATF / XCTest / axe | Componentes comunes | Cero violaciones. |
| TST-13 | Sync | Simulación `sync-sim` del CLI | Hotspot, WiFi, reconexión, conflictos | Convergencia verificada. |
| TST-14 | Multi-local | Integración Rust | Aislamiento y consolidado | Test con 3 locales. |
| TST-15 | Roles | Integración | Principal vs secundaria, revocación | Test de permisos por rol. |

---

## Tabla 15 — Fases de implementación (FAS)

| ID | Fase | Entregable | Definición de hecho | Depende de |
|---|---|---|---|---|
| FAS-01 | Cimientos | `mipventax-core`, `mipventax-crypto`, `mipventax-domain` (modelos) | Tests verdes, vectores golden | — |
| FAS-02 | Persistencia | `mipventax-data` + migraciones + SQLCipher + `local_id` | Round-trip de todas las entidades + aislamiento | FAS-01 |
| FAS-03 | Licencia | `mipventax-licencia` (verificación) + generador externo mínimo | Vectores golden, estados, revocación | FAS-01 |
| FAS-04 | Respaldo | `mipventax-respaldo` | Export/import E2E | FAS-02 |
| FAS-05 | Multi-local | `mipventax-multilocal` | Aislamiento y consolidado | FAS-02 |
| FAS-06 | Fachada | `mipventax-ffi` + bindings Kotlin/Swift + comandos Tauri | Compila en 3 plataformas | FAS-01..05 |
| FAS-07 | Desktop MVP | Tauri 2 + UI Inicio/Venta/Turno/Inventario/Locales | Flujo venta + cierre + respaldo + multi-local en desktop | FAS-06 |
| FAS-08 | Android MVP | Compose + mismos flujos | Paridad con desktop | FAS-06 |
| FAS-09 | iOS MVP | SwiftUI + mismos flujos | Paridad con desktop | FAS-06 |
| FAS-10 | Roles | `Rol` + modo mono/multi + onboarding de elección | Mono y multi funcionan en las 3 plataformas | FAS-07..09 |
| FAS-11 | Sync | `mipventax-sync` + UI vinculación + hotspot/WiFi | Principal/secundaria convergen | FAS-10 |
| FAS-12 | Empleados | Invitar, asignar local, revocar | Test de permisos y revocación | FAS-11 |
| FAS-13 | Actualización | `GestorActualizacion` por plataforma | Bloqueo obligatorio funciona | FAS-07..09 |
| FAS-14 | Onboarding/Ayuda | Recorridos + manual | Paridad 3 plataformas | FAS-07..09 |
| FAS-15 | Endurecimiento | Auditoría, rendimiento, accesibilidad | Umbrales TST verdes | FAS-07..14 |

---

## Tabla 16 — Reglas no negociables (REG)

| ID | Regla | Por qué | Cómo verificar |
|---|---|---|---|
| REG-01 | Cero lógica de negocio fuera de Rust | Evita divergencia | Revisión de PR + grep de aritmética de dinero. |
| REG-02 | Cero `f64` en dinero | Errores de redondeo | `cargo clippy` + lint custom. |
| REG-03 | Cero strings hardcodeados en UI | i18n y paridad | Lint de catálogo. |
| REG-04 | Cero secretos en logs | Seguridad | Grep en CI. |
| REG-05 | Respaldo cifrado por defecto | Protección | Test de UI: no hay "sin contraseña" por defecto. |
| REG-06 | Migraciones deterministas | No corromper BD | Test 5→21. |
| REG-07 | Licencia verificada en Rust; firma **fuera** del proyecto | No bypasseable + no filtrar clave | Grep de clave privada en repo = 0. |
| REG-08 | Offline-first | Contexto Cuba | Test modo avión. |
| REG-09 | Accesibilidad AA | Inclusión | ATF/XCTest/axe. |
| REG-10 | Un solo número de versión de producto | Soporte | `version` en 3 empaquetados coincide. |
| REG-11 | Sin `panic` en rutas de usuario | Estabilidad | `catch_unwind` + tests. |
| REG-12 | Toda decisión `⚠` confirmada por el dueño | No reinterpretar | Checklist de PR. |
| REG-13 | Multi-local en toda entidad de negocio | Aislamiento | Test de aislamiento por local. |
| REG-14 | Principal y secundaria comparten binario | Simetría | Un solo binario por plataforma. |
| REG-15 | Generador de licencias separado | Seguridad de clave | No incluido en bundler. |

---

## Tabla 17 — Riesgos y decisiones abiertas (RISK)

| ID | Riesgo / decisión | Impacto | Mitigación |
|---|---|---|---|
| RISK-01 | Framework del frontend Tauri sin decidir (ARQ-16) | Bloquea FAS-07 | Dueño confirma antes de FAS-07. |
| RISK-02 | Escritorio como hotspot (ARQ-17) | Afecta SYN-02 | Si no puede, desktop siempre por WiFi. |
| RISK-03 | Conflictos de sync sin política (SYN-13) | Divergencia de datos | Definir antes de FAS-11. |
| RISK-04 | Licencia por dispositivo vs por N secundarias (LIC-17) | Modelo de negocio | Definir antes de FAS-03. |
| RISK-05 | Distribución iOS (DIS-03) | Alcance | Definir antes de FAS-09. |
| RISK-06 | Migración mono → multi (USR-05) | Pérdida de datos | Test obligatorio en FAS-10. |
| RISK-07 | Secundaria offline (USR-08) | UX en Cuba | Definir antes de FAS-11. |
| RISK-08 | Relay por datos móviles (SYN-04) | Coste y complejidad | Definir si entra en MVP o fase 2. |

---

## Tabla 18 — Protocolo de cierre por iteración (FEEDBACK)

> Para cada iteración, arena.ai devuelve **una fila por requisito tocado**. El dueño marca el estado final.
> **Reglas del protocolo:**
> - No se cierra una fila sin evidencia verificable (commit, test, PR).
> - No se avanza de fase sin todas las filas de la fase en ✅.
> - Las preguntas al dueño se agrupan al final de cada iteración, no se responden solas.

**Leyenda de estados**

| Símbolo | Significado |
|---|---|
| ⬜ | Sin empezar |
| 🔄 | En progreso |
| 🟡 | Parcial (falta criterio o test) |
| ✅ | Hecho (con evidencia) |
| ❌ | Bloqueado (decisión o dependencia) |
| 🔁 | Cambiar (nueva especificación en "Desviación") |

**Columnas**

- **Evidencia**: commit, test o PR que demuestra el criterio de aceptación.
- **Desviación**: si `🔁`, anotar la nueva especificación.
- **Pregunta**: dudas para el dueño (agrupar al final de la fase).

---

### Decisiones previas (resolver antes de empezar)

| ID | Decisión pendiente | Estado | Resolución del dueño | Fecha |
|---|---|---|---|---|
| ARQ-16 | Framework del frontend Tauri (React / Svelte / Solid / Vue) | ⬜ | | |
| ARQ-17 | ¿Escritorio puede crear hotspot o solo unirse a WiFi? | ⬜ | | |
| LIC-04 | Catálogo final de tipos de licencia | ⬜ | | |
| LIC-17 | ¿Licencia por dispositivo o por N secundarias? | ⬜ | | |
| LIC-18 | ¿Generador de licencias CLI, GUI, o ambos? | ⬜ | | |
| SYN-04 | ¿Relay por datos móviles en MVP o fase 2? | ⬜ | | |
| SYN-13 | Política de conflictos de sync | ⬜ | | |
| USR-08 | ¿Secundaria puede abrir turno sin conexión al principal? | ⬜ | | |
| DIS-03 | Distribución iOS (App Store / TestFlight / enterprise / side-load) | ⬜ | | |
| DB-22 | ¿Se preserva compatibilidad con migraciones 5–21 o se rompe explícitamente? | ⬜ | | |

---

### Reglas continuas (verificar en cada fase)

| ID | Regla | Estado | Evidencia | Notas |
|---|---|---|---|---|
| USE-01 | Cada fila es atómica; no agrupar ni reinterpretar | ⬜ | | |
| USE-02 | El campo "Prohibido" es vinculante | ⬜ | | |
| USE-03 | El "Criterio de aceptación" define "hecho" | ⬜ | | |
| USE-04 | `⚠ DECISIÓN` = detente y pregunta | ⬜ | | |
| USE-05 | IDs citados en commits/PRs/tests | ⬜ | | |
| USE-06 | Repo actual = referencia de comportamiento, no código a portar | ⬜ | | |
| USE-07 | Producto y mensajes en español (Cuba) | ⬜ | | |
| USE-08 | Toda `⚠` resuelta antes de su fase | ⬜ | | |
| USE-09 | Feedback de iteración en esta tabla | ⬜ | | |
| REG-01 | Cero lógica de negocio fuera de Rust | ⬜ | | |
| REG-02 | Cero `f64` en dinero | ⬜ | | |
| REG-03 | Cero strings hardcodeados en UI | ⬜ | | |
| REG-04 | Cero secretos en logs | ⬜ | | |
| REG-05 | Respaldo cifrado por defecto | ⬜ | | |
| REG-06 | Migraciones deterministas | ⬜ | | |
| REG-07 | Licencia verificada en Rust; firma fuera del proyecto | ⬜ | | |
| REG-08 | Offline-first | ⬜ | | |
| REG-09 | Accesibilidad AA | ⬜ | | |
| REG-10 | Un solo número de versión de producto | ⬜ | | |
| REG-11 | Sin `panic` en rutas de usuario | ⬜ | | |
| REG-12 | Toda `⚠` confirmada antes de codificar | ⬜ | | |
| REG-13 | `local_id` en toda entidad de negocio | ⬜ | | |
| REG-14 | Principal y secundaria comparten binario | ⬜ | | |
| REG-15 | Generador de licencias separado del proyecto | ⬜ | | |

---

### FAS-01 — Cimientos (`mipventax-core`, `mipventax-crypto`, `mipventax-domain` modelos)

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| ARQ-01 | Núcleo único en Rust | ⬜ | | | |
| ARQ-02 | Fachada única `MIPVentaXCore` | ⬜ | | | |
| ARQ-03 | Sin lógica en UI | ⬜ | | | |
| ARQ-06 | Dinero entero (`Cup` = i64 centavos) | ⬜ | | | |
| ARQ-07 | `Clock` inyectable | ⬜ | | | |
| ARQ-08 | Errores tipados `MIPVentaXError` | ⬜ | | | |
| ARQ-09 | i18n es-CU con catálogo canónico | ⬜ | | | |
| ARQ-10 | Tokens de diseño canónicos → 3 plataformas | ⬜ | | | |
| RUST-01 | Crate `mipventax-core` (tipos base) | ⬜ | | | |
| RUST-02 | Crate `mipventax-domain` (modelos) | ⬜ | | | |
| RUST-04 | Crate `mipventax-crypto` (AEAD, KDF, Ed25519) | ⬜ | | | |
| TST-01 | Unit Rust en core/crypto/domain | ⬜ | | | |
| TST-03 | Proptest de dinero/cantidad/redondeo | ⬜ | | | |
| TST-04 | Golden vectors de dinero | ⬜ | | | |
| DIS-05 | CI GitHub Actions (`cargo test`, clippy, ktlint, swiftlint) | ⬜ | | | |
| DIS-06 | Reproducibilidad (`Cargo.lock`, `gradle.lockfile`, `Package.resolved`) | ⬜ | | | |
| SEC-06 | `SecureDataStore` con AEAD | ⬜ | | | |

---

### FAS-02 — Persistencia (`mipventax-data`, SQLCipher, `local_id`)

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| ARQ-04 | Persistencia única SQLCipher | ⬜ | | | |
| ARQ-15 | Migraciones versionadas | ⬜ | | | |
| RUST-03 | Crate `mipventax-data` | ⬜ | | | |
| DB-01 | Entidad `local` | ⬜ | | | |
| DB-02 | Entidad `producto` (con `local_id`) | ⬜ | | | |
| DB-03 | Entidad `insumo` | ⬜ | | | |
| DB-04 | Entidad `servicio` | ⬜ | | | |
| DB-05 | Entidad `elaboracion` | ⬜ | | | |
| DB-06 | Entidad `venta` | ⬜ | | | |
| DB-07 | Entidad `detalle_venta` | ⬜ | | | |
| DB-08 | Entidad `turno` (único abierto por local) | ⬜ | | | |
| DB-09 | Entidad `movimiento` | ⬜ | | | |
| DB-10 | Entidad `cliente_fijo` | ⬜ | | | |
| DB-11 | Entidad `perfil` (rol + modo_uso) | ⬜ | | | |
| DB-12 | Entidades `tarjeta` / `telefono` | ⬜ | | | |
| DB-13 | Entidad `precio` (histórico) | ⬜ | | | |
| DB-14 | Entidad `gestion_inventario` | ⬜ | | | |
| DB-15 | Entidad `ficha_costo` | ⬜ | | | |
| DB-16 | Entidad `sync_comando` (huella única) | ⬜ | | | |
| DB-17 | Entidad `auditoria` (append-only) | ⬜ | | | |
| DB-18 | Entidad `vinculacion` | ⬜ | | | |
| DB-19 | Entidad `licencia_local` | ⬜ | | | |
| DB-20 | SQLCipher AES-256 + clave en Keystore/Keychain/DPAPI | ⬜ | | | |
| DB-21 | WAL + `foreign_keys=ON` + `busy_timeout=5000` | ⬜ | | | |
| LOC-01 | Entidad `Local` (CRUD) | ⬜ | | | |
| LOC-02 | Aislamiento por `local_id` en consultas | ⬜ | | | |
| TST-02 | Integración Rust con SQLCipher `:memory:` | ⬜ | | | |
| TST-11 | Test de migración 5→21 + nuevas | ⬜ | | | |
| SEC-01 | BD cifrada con SQLCipher | ⬜ | | | |
| SEC-08 | Tabla `auditoria` append-only | ⬜ | | | |

---

### FAS-03 — Licencia (`mipventax-licencia` verificación + generador externo mínimo)

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| LIC-01 | Generador externo separado | ⬜ | | | |
| LIC-02 | Firma en generador; app solo verifica | ⬜ | | | |
| LIC-03 | Estados `Trial/TrialExpired/Active/Expired/Perpetual/Rejected/None` | ⬜ | | | |
| LIC-05 | AAD canónico con vector golden | ⬜ | | | |
| LIC-06 | Codec GL (`CodigoLicencia`, `LicenciaCorta`, etc.) | ⬜ | | | |
| LIC-07 | `TrustDirectory` + revocaciones + frescura | ⬜ | | | |
| LIC-08 | `DeviceId` estable por plataforma | ⬜ | | | |
| LIC-09 | `SubToken` de secundaria | ⬜ | | | |
| LIC-10 | `RedeemClient` opcional | ⬜ | | | |
| LIC-11 | Puerta `Bloqueo` vs `Main`; perpetua nunca bloquea | ⬜ | | | |
| LIC-12 | Trial por dispositivo con contador visible | ⬜ | | | |
| LIC-13 | Cripto en Rust; sin Ed25519 en Kotlin/Swift | ⬜ | | | |
| LIC-14 | Flujo `LicenciaTransferida` | ⬜ | | | |
| LIC-15 | Activación por pegar/QR/enlace (≤ 3 pasos) | ⬜ | | | |
| LIC-16 | `ModoDesarrollo` solo en debug | ⬜ | | | |
| RUST-05 | Crate `mipventax-licencia` | ⬜ | | | |
| SEC-03 | Verificación Ed25519 en app; privada fuera | ⬜ | | | |
| TST-04 | Golden vectors de licencia (byte-exacto) | ⬜ | | | |
| DIS-08 | Generador no incluido en bundler | ⬜ | | | |

---

### FAS-04 — Respaldo (`mipventax-respaldo`)

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| BKP-01 | Cabecera `MIPVENTAX` + versión + JSON claro | ⬜ | | | |
| BKP-02 | Cuerpo chunked XChaCha20-Poly1305 con AAD | ⬜ | | | |
| BKP-03 | Argon2id con parámetros validados | ⬜ | | | |
| BKP-04 | Contraseña obligatoria por defecto | ⬜ | | | |
| BKP-05 | Progreso por etapas nombradas | ⬜ | | | |
| BKP-06 | Import reemplaza todo; valida antes de tocar | ⬜ | | | |
| BKP-07 | Resultado con nombre de archivo | ⬜ | | | |
| BKP-08 | Backup previo automático antes de actualizar | ⬜ | | | |
| BKP-09 | Solo `.mipventax` (sin PDF) | ⬜ | | | |
| BKP-10 | Incluye todos los locales del principal | ⬜ | | | |
| BKP-11 | Secundaria no exporta respaldo | ⬜ | | | |
| RUST-06 | Crate `mipventax-respaldo` | ⬜ | | | |
| SEC-02 | Respaldo cifrado XChaCha20 + Argon2id | ⬜ | | | |
| TST-04 | Golden vectors de respaldo | ⬜ | | | |

---

### FAS-05 — Multi-local (`mipventax-multilocal`)

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| LOC-01 | Entidad `Local` (verificar CRUD completo) | ⬜ | | | |
| LOC-02 | Aislamiento por `local_id` (verificar) | ⬜ | | | |
| LOC-03 | `LocalActivo` persistido por dispositivo | ⬜ | | | |
| LOC-04 | Vista consolidada "Todos los locales" | ⬜ | | | |
| LOC-05 | Secundaria atada a un local | ⬜ | | | |
| LOC-06 | Catálogo y precios por local | ⬜ | | | |
| LOC-07 | Turno abierto por local | ⬜ | | | |
| LOC-08 | Sync multi-local (comandos con `local_id`) | ⬜ | | | |
| RUST-08 | Crate `mipventax-multilocal` | ⬜ | | | |
| ARQ-14 | `Local` entidad de primer nivel | ⬜ | | | |
| TST-14 | Integración multi-local (3 locales) | ⬜ | | | |

---

### FAS-06 — Fachada (`mipventax-ffi`, bindings, comandos Tauri)

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| ARQ-02 | Fachada única (verificar) | ⬜ | | | |
| ARQ-11 | Tauri como fachada delgada | ⬜ | | | |
| RUST-09 | Crate `mipventax-ffi` | ⬜ | | | |
| RUST-10 | Crate `mipventax-tauri` (comandos) | ⬜ | | | |
| RUST-11 | Crate `mipventax-cli` (dev) | ⬜ | | | |
| FFI-01 | UniFFI + bindings Kotlin/Swift | ⬜ | | | |
| FFI-02 | Async nativo (suspend / async throws) | ⬜ | | | |
| FFI-03 | `MIPVentaXError` → excepciones nativas con `code` | ⬜ | | | |
| FFI-04 | DTOs estables | ⬜ | | | |
| FFI-05 | Ciclo de vida `MIPVentaXCore` | ⬜ | | | |
| FFI-06 | Android ABIs (`aarch64`, `armv7`, `x86_64`) | ⬜ | | | |
| FFI-07 | XCFramework iOS | ⬜ | | | |
| FFI-08 | Desktop: Rust en binario Tauri | ⬜ | | | |
| FFI-09 | Seguridad FFI (`catch_unwind`, sin punteros crudos) | ⬜ | | | |
| FFI-10 | `rol()` en FFI | ⬜ | | | |
| TST-05 | Tests FFI (Kotlin + Swift) | ⬜ | | | |
| SEC-10 | Panic safety | ⬜ | | | |

---

### FAS-07 — Desktop MVP (Tauri 2)

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| ARQ-05 | Offline-first verificado en desktop | ⬜ | | | |
| MOD-01 | Inicio (dashboard) | ⬜ | | | |
| MOD-02 | Venta | ⬜ | | | |
| MOD-03 | Turno/Caja | ⬜ | | | |
| MOD-04 | Inventario | ⬜ | | | |
| MOD-05 | Insumos | ⬜ | | | |
| MOD-06 | Servicios | ⬜ | | | |
| MOD-07 | Productos/Elaborados | ⬜ | | | |
| MOD-08 | Precios | ⬜ | | | |
| MOD-09 | Registros | ⬜ | | | |
| MOD-10 | Perfil | ⬜ | | | |
| MOD-11 | Pago electrónico | ⬜ | | | |
| MOD-12 | Licencia (solo principal) | ⬜ | | | |
| MOD-13 | Respaldo (solo principal) | ⬜ | | | |
| MOD-16 | Ajustes (básico) | ⬜ | | | |
| UI-01 | Inicio — paridad visual | ⬜ | | | |
| UI-02 | Venta — paridad visual | ⬜ | | | |
| UI-03 | Turno/Caja — paridad visual | ⬜ | | | |
| UI-04 | Inventario — paridad visual | ⬜ | | | |
| UI-05 | Licencia — paridad visual | ⬜ | | | |
| UI-06 | Respaldo — paridad visual | ⬜ | | | |
| UI-07 | Ajustes — paridad visual | ⬜ | | | |
| UI-08 | Onboarding (básico) | ⬜ | | | |
| UI-09 | Ayuda — paridad visual | ⬜ | | | |
| UI-13 | Accesibilidad AA | ⬜ | | | |
| UI-14 | Tema claro/oscuro | ⬜ | | | |
| UI-15 | Navegación | ⬜ | | | |
| UI-16 | Errores (banners/toasts) | ⬜ | | | |
| UI-17 | Estado vacío | ⬜ | | | |
| TST-08 | UI Desktop (Playwright/WebDriver) | ⬜ | | | |
| DIS-01 | Empaquetado desktop (`.msi`/`.dmg`/`.AppImage`) | ⬜ | | | |
| DIS-07 | Binario desktop < 15 MB | ⬜ | | | |
| SEC-05 | Protección de pantalla (desktop) | ⬜ | | | |

---

### FAS-08 — Android MVP (Kotlin/Compose)

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| MOD-01 | Inicio | ⬜ | | | |
| MOD-02 | Venta | ⬜ | | | |
| MOD-03 | Turno/Caja | ⬜ | | | |
| MOD-04 | Inventario | ⬜ | | | |
| MOD-05 | Insumos | ⬜ | | | |
| MOD-06 | Servicios | ⬜ | | | |
| MOD-07 | Productos/Elaborados | ⬜ | | | |
| MOD-08 | Precios | ⬜ | | | |
| MOD-09 | Registros | ⬜ | | | |
| MOD-10 | Perfil | ⬜ | | | |
| MOD-11 | Pago electrónico | ⬜ | | | |
| MOD-12 | Licencia (solo principal) | ⬜ | | | |
| MOD-13 | Respaldo (solo principal) | ⬜ | | | |
| MOD-16 | Ajustes (básico) | ⬜ | | | |
| UI-01 | Inicio — paridad visual | ⬜ | | | |
| UI-02 | Venta — paridad visual | ⬜ | | | |
| UI-03 | Turno/Caja — paridad visual | ⬜ | | | |
| UI-04 | Inventario — paridad visual | ⬜ | | | |
| UI-05 | Licencia — paridad visual | ⬜ | | | |
| UI-06 | Respaldo — paridad visual | ⬜ | | | |
| UI-07 | Ajustes — paridad visual | ⬜ | | | |
| UI-08 | Onboarding (básico) | ⬜ | | | |
| UI-09 | Ayuda — paridad visual | ⬜ | | | |
| UI-13 | Accesibilidad AA (ATF) | ⬜ | | | |
| UI-14 | Tema claro/oscuro | ⬜ | | | |
| UI-15 | Navegación | ⬜ | | | |
| UI-16 | Errores (banners/toasts) | ⬜ | | | |
| UI-17 | Estado vacío | ⬜ | | | |
| TST-06 | UI Android (Compose test + ATF) | ⬜ | | | |
| TST-09 | Rendimiento (Inicio con 18 meses) | ⬜ | | | |
| DIS-02 | APK + AAB con Keystore de release | ⬜ | | | |
| SEC-05 | `FLAG_SECURE` | ⬜ | | | |

---

### FAS-09 — iOS MVP (SwiftUI)

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| MOD-01 | Inicio | ⬜ | | | |
| MOD-02 | Venta | ⬜ | | | |
| MOD-03 | Turno/Caja | ⬜ | | | |
| MOD-04 | Inventario | ⬜ | | | |
| MOD-05 | Insumos | ⬜ | | | |
| MOD-06 | Servicios | ⬜ | | | |
| MOD-07 | Productos/Elaborados | ⬜ | | | |
| MOD-08 | Precios | ⬜ | | | |
| MOD-09 | Registros | ⬜ | | | |
| MOD-10 | Perfil | ⬜ | | | |
| MOD-11 | Pago electrónico | ⬜ | | | |
| MOD-12 | Licencia (solo principal) | ⬜ | | | |
| MOD-13 | Respaldo (solo principal) | ⬜ | | | |
| MOD-16 | Ajustes (básico) | ⬜ | | | |
| UI-01 | Inicio — paridad visual | ⬜ | | | |
| UI-02 | Venta — paridad visual | ⬜ | | | |
| UI-03 | Turno/Caja — paridad visual | ⬜ | | | |
| UI-04 | Inventario — paridad visual | ⬜ | | | |
| UI-05 | Licencia — paridad visual | ⬜ | | | |
| UI-06 | Respaldo — paridad visual | ⬜ | | | |
| UI-07 | Ajustes — paridad visual | ⬜ | | | |
| UI-08 | Onboarding (básico) | ⬜ | | | |
| UI-09 | Ayuda — paridad visual | ⬜ | | | |
| UI-13 | Accesibilidad AA (XCTest a11y) | ⬜ | | | |
| UI-14 | Tema claro/oscuro | ⬜ | | | |
| UI-15 | Navegación | ⬜ | | | |
| UI-16 | Errores (banners/toasts) | ⬜ | | | |
| UI-17 | Estado vacío | ⬜ | | | |
| TST-07 | UI iOS (XCTest + SwiftUI) | ⬜ | | | |
| DIS-03 | `.ipa` firmado (⚠ decisión pendiente) | ⬜ | | | |
| SEC-05 | iOS screenshot blur | ⬜ | | | |

---

### FAS-10 — Roles, modo mono/multi, onboarding de elección

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| ARQ-11 | Simetría de plataformas (mismo binario, roles en runtime) | ⬜ | | | |
| ARQ-12 | Rol persistido; cambio requiere re-vinculación | ⬜ | | | |
| ARQ-13 | Modo `MonoUsuario` y `Multiusuario` | ⬜ | | | |
| USR-01 | `MonoUsuario` completo offline | ⬜ | | | |
| USR-02 | `Multiusuario` (principal + secundarias) | ⬜ | | | |
| USR-03 | Rol `Principal` con permisos completos | ⬜ | | | |
| USR-04 | Rol `Secundaria` con permisos limitados | ⬜ | | | |
| USR-05 | Migración mono → multi con datos íntegros | ⬜ | | | |
| USR-06 | Asignación de local a secundaria | ⬜ | | | |
| USR-07 | Revocación de secundaria | ⬜ | | | |
| MOD-20 | Locales (UI, todas las plataformas) | ⬜ | | | |
| UI-08 | Onboarding con elección de modo y rol | ⬜ | | | |
| UI-10 | Pantalla de Locales (solo principal) | ⬜ | | | |
| UI-11 | Pantalla de Empleados (solo principal) | ⬜ | | | |
| UI-12 | Selector de local activo (solo principal) | ⬜ | | | |
| TST-15 | Permisos por rol (principal vs secundaria) | ⬜ | | | |

---

### FAS-11 — Sincronización (hotspot, WiFi, relay opcional)

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| SYN-01 | Descubrimiento LAN/hotspot | ⬜ | | | |
| SYN-02 | Hotspot desde principal (móvil) | ⬜ | | | |
| SYN-03 | Misma WiFi con mDNS | ⬜ | | | |
| SYN-05 | Emparejamiento por QR | ⬜ | | | |
| SYN-06 | Canal cifrado TCP con frames | ⬜ | | | |
| SYN-07 | `BandejaComandos` con huella única (idempotencia) | ⬜ | | | |
| SYN-08 | `EjecutorComandos` en orden | ⬜ | | | |
| SYN-09 | `ReintentoConexion` con backoff y jitter | ⬜ | | | |
| SYN-10 | `CopiaBaseSync` inicial cifrada | ⬜ | | | |
| SYN-11 | `CierreRemoto` por orden del principal | ⬜ | | | |
| SYN-12 | Estado UI (`AvisoSync`, `OperacionesEnCurso`) | ⬜ | | | |
| SYN-14 | Sync multi-local por `local_id` | ⬜ | | | |
| SYN-15 | Secundaria encola operaciones offline | ⬜ | | | |
| RUST-07 | Crate `mipventax-sync` | ⬜ | | | |
| MOD-14 | UI de vinculación + estado sync | ⬜ | | | |
| SEC-04 | Canal cifrado con clave de sesión | ⬜ | | | |
| TST-13 | Simulación sync (hotspot, WiFi, reconexión) | ⬜ | | | |

---

### FAS-12 — Empleados (invitar, asignar, revocar)

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| USR-03 | Permisos de principal (verificar) | ⬜ | | | |
| USR-04 | Permisos de secundaria (verificar) | ⬜ | | | |
| USR-06 | Asignación de local (verificar) | ⬜ | | | |
| USR-07 | Revocación (verificar) | ⬜ | | | |
| MOD-21 | Empleados (UI completa, todas las plataformas) | ⬜ | | | |
| SEC-11 | Revocación efectiva al siguiente sync | ⬜ | | | |

---

### FAS-13 — Actualización (`GestorActualizacion`)

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| MOD-19 | Actualización (comprobar, descargar, instalar, reiniciar) | ⬜ | | | |
| SEC-09 | `RespaldoPrevio` automático antes de actualizar | ⬜ | | | |
| — | Actualización obligatoria bloquea hasta instalar | ⬜ | | | |
| — | `ReinicioTrasActualizar` funcional | ⬜ | | | |
| — | Bloqueo obligatorio verificado en las 3 plataformas | ⬜ | | | |

---

### FAS-14 — Onboarding, Ayuda, Notificaciones

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| MOD-15 | Onboarding (recorridos por módulo) | ⬜ | | | |
| MOD-17 | Ayuda/Soporte (manual contextual + ficha) | ⬜ | | | |
| MOD-18 | Notificaciones (sync, turno, operaciones) | ⬜ | | | |
| UI-08 | Onboarding completo con paridad 3 plataformas | ⬜ | | | |
| UI-09 | Ayuda con paridad 3 plataformas | ⬜ | | | |

---

### FAS-15 — Endurecimiento

| ID | Requisito | Estado | Evidencia | Desviación | Pregunta |
|---|---|---|---|---|---|
| TST-10 | `cargo audit` + `cargo deny` + SAST (cero vulnerabilidades altas) | ⬜ | | | |
| TST-12 | Accesibilidad AA (ATF / XCTest / axe) cero violaciones | ⬜ | | | |
| TST-09 | Rendimiento final (agregación < 250 ms, resumen < 3000 ms, gráficos < 3000 ms) | ⬜ | | | |
| SEC-07 | Grep de secretos en logs = 0 | ⬜ | | | |
| DIS-04 | Un solo número de versión de producto en las 3 plataformas | ⬜ | | | |
| — | Auditoría de REG-01 a REG-15 (todas ✅) | ⬜ | | | |
| — | Auditoría de SEC-01 a SEC-11 (todas ✅) | ⬜ | | | |
| — | Auditoría de todos los flujos E2E (venta, turno, respaldo, sync, licencia) | ⬜ | | | |

---

### Resumen de conteo por fase

| Fase | Filas | Categorías cubiertas |
|---|---|---|
| FAS-01 | 17 | ARQ, RUST, TST, DIS, SEC |
| FAS-02 | 30 | ARQ, RUST, DB, LOC, TST, SEC |
| FAS-03 | 19 | LIC, RUST, SEC, TST, DIS |
| FAS-04 | 14 | BKP, RUST, SEC, TST |
| FAS-05 | 11 | LOC, RUST, ARQ, TST |
| FAS-06 | 17 | ARQ, RUST, FFI, TST, SEC |
| FAS-07 | 33 | ARQ, MOD, UI, TST, DIS, SEC |
| FAS-08 | 32 | MOD, UI, TST, DIS, SEC |
| FAS-09 | 32 | MOD, UI, TST, DIS, SEC |
| FAS-10 | 16 | ARQ, USR, MOD, UI, TST |
| FAS-11 | 17 | SYN, RUST, MOD, SEC, TST |
| FAS-12 | 6 | USR, MOD, SEC |
| FAS-13 | 5 | MOD, SEC |
| FAS-14 | 5 | MOD, UI |
| FAS-15 | 8 | TST, SEC, DIS |
| **Total** | **282** | |

> Las 24 filas de "Reglas continuas" y las 10 de "Decisiones previas" se cuentan aparte.

---

## Anexo A — Mapa de equivalencia con el proyecto actual

| Actual (Kotlin) | Nuevo (Rust) | Notas |
|---|---|---|
| `core/money/Money.kt` | `mipventax-core::Cup` | Entero en centavos. |
| `core/result/AppResult.kt` | `mipventax-core::AppResult` | — |
| `core/time/Time.kt` | `mipventax-core::Clock` | Trait inyectable. |
| `domain/model/*` | `mipventax-domain::model::*` | Añadir `local_id` a todos. |
| `domain/usecase/*` | `mipventax-domain::usecase::*` | Mismos nombres. |
| `domain/service/*` | `mipventax-domain::service::*` | Estadísticas, planificador, etc. |
| `data/db/*` | `mipventax-data::db::*` | SQLCipher, WAL, FK. |
| `data/repository/*` | `mipventax-data::repo::*` | Filtro por `local_id`. |
| `data/respaldo/*` | `mipventax-respaldo` | Formato `.mipventax`. |
| `data/security/*` | `mipventax-crypto` | AEAD, KDF, Keystore. |
| `data/sync/*` | `mipventax-sync` | Hotspot/WiFi/relay. |
| `licencia/*` | `mipventax-licencia` (verificación) | Firma en generador externo. |
| `app/*/ViewModel` | Fachada FFI + UI delgada | Sin lógica. |
| `designsystem/*` | `tokens.json` + generadores | Paridad 3 plataformas. |

---

## Anexo B — Decisiones pendientes del dueño (checklist)

Antes de arrancar FAS, el dueño debe resolver:

- [ ] **ARQ-16**: Framework del frontend Tauri (React / Svelte / Solid / Vue).
- [ ] **ARQ-17**: ¿Escritorio puede crear hotspot o solo unirse a WiFi?
- [ ] **LIC-04**: Catálogo final de tipos de licencia.
- [ ] **LIC-17**: ¿Licencia por dispositivo o por N secundarias?
- [ ] **LIC-18**: ¿Generador CLI, GUI, o ambos?
- [ ] **SYN-04**: ¿Relay por datos móviles en MVP o fase 2?
- [ ] **SYN-13**: Política de conflictos (LWW / gana principal / merge).
- [ ] **USR-08**: ¿Secundaria puede abrir turno offline?
- [ ] **DIS-03**: Distribución iOS (App Store / TestFlight / enterprise).
- [ ] **DB-22**: ¿Se preserva compatibilidad con migraciones 5–21 o se rompe explícitamente?

---

## Anexo C — Principios de diseño de MIPVentaX (recordatorio)

1. **Offline primero**: todo funciona sin red; la red es opcional.
2. **Un solo binario por plataforma**: principal y secundaria son roles, no apps distintas.
3. **Multi-local desde el día uno**: no es un parche posterior.
4. **Licencia sencilla para el usuario**: pegar, escanear o abrir enlace. La complejidad criptográfica es invisible.
5. **Generador de licencias fuera del proyecto**: la clave privada nunca viaja con la app.
6. **UI delgada, núcleo grueso**: Rust decide, la UI pinta.
7. **Accesibilidad y español cubano**: no son extras, son requisitos.
8. **Cada fila con evidencia**: sin test o commit, no está hecho.

---

## Cómo usar este documento con arena.ai

1. **Adjunta este `.md` completo** en el primer mensaje. Pide que lo lea entero antes de responder.
2. **Primera tarea**: que implemente **solo FAS-01** y devuelva la Tabla 18 con las 17 filas de FAS-01 rellenas (Estado / Evidencia / Desviación / Pregunta).
3. **Cada iteración**: revisa, marca `✅`/`🟡`/`❌`/`🔁` y decide si se avanza de fase.
4. **No permitas saltos de fase**. Si intenta tocar UI antes de que el núcleo Rust pase los golden vectors de licencia, respaldo y multi-local, rechaza la iteración.
5. **Resuelve las 10 decisiones** del Anexo B antes de que arena.ai llegue a la fase que las toca (FAS-02 para DB-22, FAS-03 para LIC-04/17/18, FAS-07 para ARQ-16/17, FAS-09 para DIS-03, FAS-11 para SYN-04/13/USR-08).
6. **Agrupa preguntas al final de cada fase**, no las respondas una por una.

---

**Fin del documento.**