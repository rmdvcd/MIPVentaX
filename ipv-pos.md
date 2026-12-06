# IPV / POS (Punto de Venta e Inventario) multiplataforma

> Archivo de referencia de la skill **product-craft**. Léelo cuando la tarea lo requiera (ver router en `SKILL.md`). Los principios universales, valores unificados y equivalencias están en `SKILL.md` (Parte 1).
> (Antes: Parte 8 de la super-skill.)

> Un IPV **no es un CRUD**: es un sistema **transaccional, offline-capable y
> auditable**. **Regla de oro:** *el stock que ve el cajero debe ser el stock
> real, y la venta debe completarse aunque se caiga la red.*

## 8.1 Principios
1. **La venta nunca se bloquea por la red** (offline-first por defecto).
2. **El stock es un libro mayor, no un campo editable:** cada cambio es un
   *movimiento* trazable (venta, recepción, ajuste, transferencia).
3. **UI del cajero = velocidad y precisión**, no estética: botones grandes,
   alto contraste, teclado, feedback inmediato.
4. **Cada operación es idempotente y auditable** (un reintento no duplica ventas ni ajustes).
5. **Seguridad de pago = cumplimiento** (PCI DSS), no diferenciador.
6. **Dinero exacto:** enteros en unidades menores o decimal exacto; jamás `float`.

## 8.2 Módulos que todo IPV debe cubrir
| Módulo | Función mínima | Si falta |
|---|---|---|
| Catálogo | SKU, variantes, modificadores, unidades, códigos de barras (UPC/EAN) | ventas mal registradas, búsquedas lentas |
| Ventas / Checkout | carrito, **varios medios de pago**, devoluciones, descuentos centralizados | pérdida de ventas, cierres descuadrados |
| Inventario | recepción, ajustes con motivo, conteo cíclico, transferencias | stock fantasma, sobreventa |
| Compras / Proveedores | órdenes, recepción contra orden, costes | roturas evitables |
| Caja / Turnos | apertura con fondo, cierre con arqueo, informe Z | descuadres sin trazabilidad, fraude |
| Informes / KPIs | ventas por período, margen, top/bottom, exactitud de inventario | decisiones a ciegas |

## 8.3 Datos y sincronización (agnóstico a la plataforma)

**Modelo mínimo**
- `Item`: `id` (UUID), `sku`, `name`, `barcodes[]`, `unit_of_measure`, `variants[]`, `modifiers[]`.
- `StockMovement`: `id` (UUID), `item_id`, `location_id`, `quantity_delta`,
  `type` (sale | receipt | adjustment | transfer), `reason_code`, `created_at`,
  `device_id`, `operation_id`, `synced_at`. **Stock actual = suma de movimientos.**
- `Sale`: `id` (UUID), `line_items[]`, `payments[]`, `status`
  (completed | refunded | voided), `created_at`, `device_id`, `operation_id`.
- `Location`: tienda/almacén; **stock por ubicación desde el día 1**.

```sql
CREATE TABLE stock_movement (
  id            TEXT PRIMARY KEY,                 -- UUID
  operation_id  TEXT NOT NULL UNIQUE,             -- idempotencia
  item_id       TEXT NOT NULL REFERENCES item(id),
  location_id   TEXT NOT NULL REFERENCES location(id),
  quantity_delta INTEGER NOT NULL,                -- en la unidad mínima
  type          TEXT NOT NULL CHECK (type IN ('sale','receipt','adjustment','transfer')),
  reason_code   TEXT,                             -- obligatorio si type='adjustment'
  device_id     TEXT NOT NULL,
  created_at    TEXT NOT NULL,
  synced_at     TEXT
);
-- stock actual
SELECT item_id, location_id, SUM(quantity_delta) AS stock
FROM stock_movement GROUP BY item_id, location_id;
```

**Offline-first: cola local + push-pull**
1. BD local en el dispositivo (SQLite/Room, Core Data/SwiftData, IndexedDB,
   SQLite en Rust/Go). **Toda lectura de catálogo y stock va contra la réplica local.**
2. Cada venta/ajuste/recepción se escribe **primero en local** y se encola con
   un **UUID de idempotencia**.
3. **Push-pull:** al recuperar red, empuja la cola y recibe solo los cambios
   desde `last_sync_at` (journal de cambios).
4. **Resolución de conflictos (regla explícita):**
   - **Ventas y movimientos son eventos inmutables** que se *añaden*; no se
     sobrescriben, así que dos cajeros offline **no entran en conflicto**: sus
     movimientos se suman.
   - El servidor valida por `operation_id` (si existe, devuelve OK sin repetir).
   - Lo que sí requiere regla de negocio es el **stock negativo** (política
     configurable: permitir vender igualmente con aviso y marcar para
     conciliación, o bloquear) y los **ajustes** contradictorios (conteo vs
     movimiento): aplica "el conteo físico más reciente fija la línea base" o
     pide intervención manual si el delta es ambiguo.
- **Anti-patrón:** un único campo `quantity` sobrescrito desde el cliente.

**Dinero**
- Enteros en unidades menores (`Long`/`Int64`/`i64`) con *newtype*, o decimal
  exacto (`BigDecimal`/`Decimal`/`rust_decimal`/`shopspring/decimal`).
- Define **una** política de redondeo (por línea vs por ticket; modo según la
  normativa fiscal local) y **testéala**. Descuentos sin totales negativos.
  Multimoneda: guarda la moneda con el importe y su exponente.

## 8.4 UI/UX para cajeros
**Layout canónico: split de dos paneles** (Square, Toast, Lightspeed, TouchBistro):
| Panel | Contenido | Proporción |
|---|---|---|
| Izquierdo (orden) | líneas, cantidades, subtotal, acciones (Cobrar, Retener) | ~30 % |
| Derecho (menú) | categorías, grid de ítems, buscador | ~70 % |
En iPad apaisado (1194×834 pt) ≈ 358 px de orden y 836 px de menú; ítems del
grid de **100–160 px** cuadrados.

**Reglas de interacción**
- Todo **operable con teclado y con un solo toque**; sin gestos multidedo ni
  menús ocultos.
- **Feedback inmediato:** el ítem escaneado aparece en el carrito en < 100 ms.
- Botones **≥ 44 pt (iOS) / 48 dp (Android) / 44 px (web táctil)**; contraste
  4.5:1 texto y 3:1 UI.
- **Navegación lateral fija, nunca hamburguesa** en POS de tablet/escritorio.
- Búsqueda por código de barras contra la réplica local; atajos de teclado
  (F-keys/Enter) en escritorio/web; lector HID/cámara en móvil.

**Estados críticos visibles**
| Estado | Comportamiento |
|---|---|
| Sin conexión | indicador persistente "Modo offline"; las ventas se registran igual; **sin error bloqueante** |
| Sincronizando | indicador discreto; se sigue operando |
| Conflicto/stock insuficiente | aviso al añadir; permitir continuar con confirmación explícita ("Vender igualmente") |
| Error de pago | mensaje claro + **reintento**; **nunca perder el carrito** |

## 8.5 Implementación por plataforma
| Plataforma | Almacenamiento local | Sync / segundo plano | UI |
|---|---|---|---|
| Android | Room (SQLite) | WorkManager + cola idempotente | Compose (`android-compose.md`), `NavigationRail` en tablet |
| iOS | SwiftData/Core Data o SQLite (GRDB) | `BGTaskScheduler`/`URLSession` background | SwiftUI (`ios-swiftui.md`), `NavigationSplitView` |
| Web | IndexedDB (+ Service Worker) o servidor SSR con respaldo local | Background Sync / reintentos | `web-python.md`; HTMX para fragmentos |
| Desktop Rust | `rusqlite`/`sqlx` | worker `tokio` con *backoff* | `rust.md` |
| Desktop/servidor Go | `modernc.org/sqlite` + `sqlc` | goroutine + `context` | `go.md` |

## 8.6 Seguridad y cumplimiento (PCI DSS mínimo)
Si el IPV procesa tarjeta, entra en el alcance de **PCI DSS** (verifica la
versión vigente). Controles a auditar:
- **Inventario de terminales de pago** (serial, modelo, ubicación), conciliado semanalmente.
- **Inspección diaria anti-tamper** (skimmers, sellos rotos, tornillos, cables).
- **Cierre de lote diario**: un lote sin liquidar = ventas con tarjeta no cobradas.
- **Roles y accesos:** sin cuentas de exempleados ni logins compartidos; revisión semanal.
- **Nunca almacenar el PAN** (ni datos de tarjeta) en la BD local; solo el
  procesador/terminal certificado o SDK PCI lo maneja.

## 8.7 Anti-patrones → corrección
| Anti-patrón | Corrección |
|---|---|
| Campo `stock` mutable sobrescrito por el cliente | `StockMovement` y stock por agregación |
| Venta bloqueada sin red | cola local + sync diferido |
| Reintento de sync que duplica ventas | `operation_id` único validado en servidor |
| Dinero en `float`/`double` | enteros menores o decimal exacto |
| Grid sin búsqueda por código de barras | escaneo contra `barcodes[]` local |
| Cierre sin arqueo ni log de diferencias | turnos con fondo inicial, conteo ciego, over/short |
| Ajustes sin motivo | `reason_code` obligatorio (daño, merma, muestreo, corrección) |
| Navegación hamburguesa en tablet POS | barra lateral fija |

## 8.8 Flujo de venta offline-first
```text
1. Cajero escanea código de barras.
2. App busca en la réplica local de items → añade línea al carrito.
3. Cajero pulsa "Cobrar".
4. App escribe Sale + StockMovement en una transacción local (status="pending_sync").
5. App intenta push: con red → el servidor valida y confirma; sin red → queda en cola.
6. Al recuperar red, el sync worker empuja la cola con operation_id.
7. Servidor: si operation_id existe → OK sin repetir; si no → aplica.
8. Cliente marca "synced" y actualiza el stock desde el journal.
```

## 8.9 Checklist de auditoría IPV
**Integridad:** stock por movimientos · `operation_id` en cada operación · cola local
para vender offline · sync push-pull con regla de conflictos explícita · ajustes con
`reason_code` · dinero exacto con redondeo testeado.
**UI/UX cajero:** split 2 paneles · botones ≥ 44/48 · contraste AA · navegación lateral
fija · escaneo < 100 ms · estados offline/sync/conflicto visibles y no bloqueantes.
**PCI DSS:** inventario de terminales · inspección diaria · cierre de lote · accesos
semanales · **sin PAN** en BD local.
**Operación:** arqueo con conteo ciego · exactitud de inventario (sistema vs físico) ·
multi-ubicación · informes de más/menos vendidos.

---
