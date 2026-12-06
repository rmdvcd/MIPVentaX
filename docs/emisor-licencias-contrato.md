# Contrato del emisor privado de licencias (`LIC-01`, `LIC-02`, `LIC-18`, `DIS-08`, `REG-07`)

> **Separación estricta:** por decisión `LIC-18` (2026-12-06, `docs/decisiones.md`), el generador de licencias es una **aplicación privada Android (Kotlin)** que vive en un repositorio **aparte**, exclusiva del teléfono personal del dueño. **Nunca** se incluye en el código fuente, *workspace* Rust ni *bundlers* de `MIPVentaX`.

## 1. Primitiva criptográfica

- Algoritmo: **Ed25519** (RFC 8032), firma determinista de 64 bytes.
- La clave privada (semilla de 32 bytes) se resguarda únicamente en Android Keystore / respaldo cifrado fuera de línea del dueño.
- Solo la **clave pública de 32 bytes** (en hexadecimal minúsculas) se incluye en `crates/mipventax-licencia/src/directorio-bootstrap.json` antes de publicar *release*.

## 2. Formato de AAD canónico firmado (`LIC-05`)

Orden fijo de bytes (`big-endian`):

| Orden | Campo | Codificación |
|---|---|---|
| 1 | Dominio | ASCII `MIPVENTAX-LIC-V1` + byte `0x00` |
| 2 | `version` | `u16` BE (`0x0001`) |
| 3 | `lic_id` | `u16` BE longitud + UTF-8 (1..=64 bytes) |
| 4 | `emisor_id` | `u16` BE longitud + UTF-8 (1..=64 bytes) |
| 5 | `tipo` | `u16` BE longitud + UTF-8: `MENSUAL`, `TRIMESTRAL`, `ANUAL` o `PERPETUA` |
| 6 | `device_id` | `u16` BE (`64`) + 64 ASCII hex minúsculas (`SHA-256` con dominio `MIPVENTAX-DEVICE-ID-V1`) |
| 7 | `emitida_en` | `i64` BE milisegundos Unix UTC |
| 8 | `vence_en` | `0x00` si `PERPETUA`; `0x01` + `i64` BE milisegundos Unix UTC si temporal |
| 9 | `titular` | `u16` BE longitud + UTF-8 (0..=160 bytes) |
| 10 | `reemplaza_lic_id` | `0x00` si `null`; `0x01` + `u16` BE longitud + UTF-8 si transferencia (`LIC-14`) |

## 3. Formatos de entrega soportados por la app (`LIC-06`, `LIC-15`)

- **Completo (`GL1`)**: `GL1.<Base64url_sin_relleno(payload_json)>.<Base64url_sin_relleno(firma_64B)>`
- **Corto SMS (`GLS1`)**: `GLS1-XXXX-XXXX-...` donde el cuerpo es `Base32` RFC 4648 sin relleno de `[len_payload_u16_be || payload_json || firma_64B]`.
- **Enlace profundo**: `mipventax://lic?c=GL1....` o `https://mipventax.cu/lic?c=GL1....`
- **Lista de revocaciones (`GLV1`)**: `GLV1.<Base64url(payload_rev_json)>.<Base64url(firma_64B)>` con dominio `MIPVENTAX-REV-V1` y `secuencia: u64` monótona creciente.

## 4. Verificación cruzada

Antes de emitir la primera licencia de producción, la app emisora privada debe reproducir byte por byte los vectores `aad_hex` y `firma_ed25519_hex` de `tests/golden/licencia.json` (verificados en Rust e independientemente con OpenSSL 3).

## 5. Modelo de secundarias (`LIC-17` / `USR-09`)

- La licencia del **principal** cubre a todas sus secundarias sin límite artificial.
- Las secundarias no activan códigos `GL1`; reciben un `SubToken` (`GLT1....`) firmado por el dispositivo principal durante la vinculación.
