# Arquitectura del núcleo — MIPVentaX

Documento de fronteras técnicas correspondiente a `ARQ-01..ARQ-15` y `RUST-01..RUST-11`.

## Principio de frontera única (`ARQ-01`, `ARQ-02`, `ARQ-03`)

```text
  [Android Compose]    [iOS SwiftUI]    [Desktop Tauri 2]
         │                   │                  │
         └────── UniFFI ─────┘         #[tauri::command]
                     │                          │
                     ▼                          ▼
            [mipventax-ffi]             [mipventax-tauri]   (FAS-06)
                     └──────────┬───────────────┘
                                ▼
                     MIPVentaXCore (fachada única)
         ┌──────────────────────┼──────────────────────┐
         ▼                      ▼                      ▼
  mipventax-domain       mipventax-multilocal    mipventax-sync    (FAS-05/11)
  (modelos + UseCase)    mipventax-licencia      mipventax-respaldo (FAS-03/04)
         │                      │                      │
         └──────────┬───────────┴──────────┬───────────┘
                    ▼                      ▼
             mipventax-data         mipventax-crypto               (FAS-02 / FAS-01)
             (SQLCipher WAL)   (AEAD, KDF, Ed25519, Store)
                    └───────────┬──────────┘
                                ▼
                         mipventax-core                            (FAS-01)
          (Cup, Cantidad, Clock, MIPVentaXError, Hex, IDs, Rol)
```

## Estado actual (FAS-01 — Cimientos)

Crates activos en el workspace:

1. **`mipventax-core` (`RUST-01`)** — Sin I/O de disco ni red. Define `Cup` (`i64` en centavos CUP con redondeo *half-up* único), `Cantidad` (decimal exacto escala 3 en milésimas), `Clock` (`SystemClock` / `FixedClock` con zona `America/Havana`), `MIPVentaXError` + `AppResult<T>`, `Hex`, `LocalId`, `EntidadId`, `OperacionId`, `DispositivoId`, `Rol`, `ModoUso` y `EstadoCarga<T>`. Prohíbe aritmética de punto flotante (`clippy::float_arithmetic = "deny"`) y código `unsafe`.
2. **`mipventax-crypto` (`RUST-04`, `SEC-06`)** — Envuelve `chacha20poly1305` (XChaCha20-Poly1305), `argon2` (Argon2id con mínimos OWASP impuestos), `ed25519-dalek` (Ed25519 con verificación estricta `verify_strict`), `sha2` (SHA-256 con separación de dominio) y `SecureDataStore` (almacén clave-valor cifrado con AAD canónico vinculado a la clave). Ningún tipo de crate criptográfico externo aparece en su API pública (`ARQ-02`). Las claves implementan `ZeroizeOnDrop` y redactan `Debug` (`SEC-07`). **No contiene ninguna clave privada de licencia** (`LIC-02`, `REG-07`).
3. **`mipventax-domain` (`RUST-02`)** — Modelos inmutables con constructores validantes y trait `UseCase` para las entidades de `DB-01..DB-19`, incluyendo `MovimientoStock` append-only (`ipv-pos.md` §8.3), `RegistroLicenciaLocal` / `TipoLicencia` (`LIC-04`: `MENSUAL`, `TRIMESTRAL`, `ANUAL`, `PERPETUA`, `Trial` 15 días) y `EstadoTurno::PendienteConfirmacionCierre` (`USR-08`). Toda entidad de negocio porta `local_id: LocalId` obligatorio (`ARQ-14`, `REG-13`).
4. **`mipventax-data` (`RUST-03`, `ARQ-04`, `ARQ-15`, `DB-01..DB-22`, `SEC-01`, `SEC-08`)** — Persistencia única cifrada con `SQLCipher` `AES-256` (`rusqlite` `bundled-sqlcipher`, `journal_mode=WAL`, `foreign_keys=ON`, `busy_timeout=5000`), esquema `STRICT` limpio desde `v1` (`001_esquema_inicial.sql`), claves foráneas compuestas `(local_id, id)`, triggers *append-only* (`MVX_INMUTABLE:*`), motor de migraciones con verificación `SHA-256` y 14 repositorios aislados por `local_id` sin exponer `rusqlite`.
5. **`mipventax-licencia` (`RUST-05`, `LIC-01..17`, `SEC-03`, `REG-07`, `DIS-08`)** — **Solo verificación** `Ed25519` *offline*: AAD canónico versionado (`tests/golden/licencia.json`), Codec `GL` (`GL1`, `GLS1`, `GLR1`, `GLT1`, `GLV1`), `TrustDirectory` con revocaciones monótonas y frescura, `DeviceId` estable, `VerificadorPermisoSecundaria` (`SubToken`), `RedeemContract` opcional, puerta `Main`/`Bloqueo`, `Trial` de 15 días con marca de agua anti-retroceso, `LicenciaTransferida` y `ModoDesarrollo` exclusivo de *debug*. La firma vive fuera del repositorio (`docs/emisor-licencias-contrato.md`).
6. **`mipventax-respaldo` (`RUST-06`, `BKP-01..11`, `SEC-02`, `SEC-09`, `TST-04`)** — Formato `.mipventax` exclusivo (sin PDF): cabecera `MIPVENTAX` + `u16` versión + JSON claro, `Argon2id` con mínimos OWASP, cuerpo *chunked* `XChaCha20-Poly1305` autenticado con AAD canónico, contraseña obligatoria por defecto, progreso nombrado cancelable, importación atómica validada antes de tocar la BD, cobertura multi-local, bloqueo de exportación para secundarias y `RespaldoPrevio`.
7. **`mipventax-multilocal` (`RUST-08`, `ARQ-14`, `LOC-01..08`, `TST-14`)** — `LocalManager`, `LocalActivo` persistido en `ConfigRepo`, vista consolidada `"Todos los locales"` con sumas enteras exactas (`Consolidado`), `ContextoDispositivo` (`Principal` vs `Secundaria` atada a local), precios independientes por local y validación multi-local de comandos de sincronización.
8. **`mipventax-ffi` (`RUST-09`, `ARQ-02`, `ARQ-11`, `FFI-01..10`, `SEC-10`, `TST-05`)** — Fachada única `UniFFI` (`MIPVentaXCore`) y DTOs inmutables (`generate_immutable_records = true`) sin `f32`/`f64`, sin punteros crudos y con límite binario (`64 MiB`). Métodos `async` sobre `tokio::task::spawn_blocking` (Kotlin `suspend` / Swift `async throws`), errores `MipVentaXError` con `code` estable `MVX-*`, `close()` idempotente, `rol()` en runtime y aislamiento `catch_unwind` (`MVX-FFI-002`). Binario `uniffi-bindgen` opcional bajo *feature* `bindgen-cli`.
9. **`mipventax-tauri` (`RUST-10`, `ARQ-02`, `ARQ-11`, `FFI-08`)** — Fachada delgada de 41 comandos `#[tauri::command]`, `EstadoApp` y emisión de eventos (`mipventax://*`) enlazada directamente en el binario desktop sin *sidecar*. Cero acceso directo a `rusqlite` o `mipventax-data` (verificado por `tools/verificar_arquitectura.py`).
10. **`mipventax-cli` (`RUST-11`)** — Herramienta exclusiva de desarrollo (`seed`, `dump`, `vectors`, `sync-sim`), excluida del empaquetado de producción y sin impresión de claves (`SEC-07`).

## Reglas verificadas automáticamente (`tools/verificar_arquitectura.py`)

- `ARQ-01` / `ARQ-03` / `REG-01`: ausencia de aritmética monetaria y de `Room`/`CoreData`/`SwiftData`/`IndexedDB` en carpetas de UI (`android/`, `ios/`, `desktop/`).
- `ARQ-06` / `REG-02`: prohibición de `f32`/`f64` en `mipventax-core` y `mipventax-domain`.
- `ARQ-07`: prohibición de `Instant::now()`, `SystemTime::now()` y `Utc::now()` fuera de `crates/mipventax-core/src/reloj.rs`.
- `SEC-07` / `REG-04`: revisión de macros de log sin secretos (`password`, `contrasena`, `token`, `secret`, `private_key`, `clave`).
- `LIC-02` / `REG-07`: ausencia de bloques `PRIVATE KEY` o semillas de firma de licencias en el repositorio.
- `DIS-04` / `REG-10`: coincidencia entre `VERSION` y `Cargo.toml`.

## Crates planificados en fases siguientes

- `FAS-02`: `mipventax-data` (SQLCipher, WAL, FK, migraciones limpias desde v1 según resolución `DB-22`).
- `FAS-03`: `mipventax-licencia` (solo verificación; generador en repo aparte `mipventax-license-generator`).
- `FAS-04`: `mipventax-respaldo` (formato `.mipventax` chunked XChaCha20-Poly1305 + Argon2id).
- `FAS-05`: `mipventax-multilocal` (`LocalManager`, `LocalActivo`, `Consolidado`).
- `FAS-06`: `mipventax-ffi` (`MIPVentaXCore` vía UniFFI), `mipventax-tauri` y `mipventax-cli`.
- `FAS-11`: `mipventax-sync` (descubrimiento LAN/hotspot, QR, canal cifrado, bandeja idempotente).
