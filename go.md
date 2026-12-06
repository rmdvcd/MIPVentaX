# Go

> Archivo de referencia de la skill **product-craft**. Léelo cuando la tarea lo requiera (ver router en `SKILL.md`). Los principios universales, valores unificados y equivalencias están en `SKILL.md` (Parte 1).
> (Antes: Parte 6 de la super-skill.)

> **Alcance.** Go suele ser (a) **backend/servicio/CLI**, (b) **web
> renderizada en servidor** y (c) **escritorio** vía webview (Wails) o toolkit
> propio (Fyne, Gio). El ecosistema de **GUI nativa en Go es menos maduro**
> que el de Rust o web: la propia comunidad lo señala (CGO y dependencias de
> plataforma en Fyne; Gio más eficiente pero con más código). Para UI pulida y
> accesible, **prefiere web SSR o Wails**.

## 6.1 Elegir el stack

| Opción | Cuándo | Notas verificadas |
|---|---|---|
| **`net/http` + `html/template` o `templ` + HTMX + Alpine + Tailwind** | Aplicaciones web/admin/POS web | **Aplica `web-python.md` completa** (semántica, formularios, WCAG 2.2). Go 1.22+ permite rutas por método/patrón en `ServeMux` |
| **Wails** | Escritorio con UI web y backend Go | Go enlazado a JS; la UI es web → **`web-python.md`**; tiene documentación de notificaciones |
| **Fyne** | Escritorio/móvil con toolkit retenido en Go | Popular; requiere CGO/deps de plataforma; accesibilidad limitada → verifícala |
| **Gio** | UI inmediata, ligera y portátil | Menos widgets "de serie", más código; muy eficiente |
| Frameworks jóvenes (pre-1.0) | Experimentos | Úsalos solo asumiendo el riesgo de mantenimiento |

## 6.2 Arquitectura

```
cmd/<app>/main.go     # solo cablea dependencias
internal/domain/      # reglas de negocio, sin UI ni I/O
internal/store/       # SQL (sqlc) / repositorios
internal/service/     # casos de uso; interfaces pequeñas
internal/ui|web/      # handlers + plantillas, o widgets Fyne/Gio
```
- `internal/` (impuesto por el toolchain) para lo que no deba importarse fuera.
- **Interfaces pequeñas definidas en quien las consume**; evita ciclos de
  paquetes (`go vet`).
- **`context.Context` primer parámetro** en todo lo que haga I/O; **no lo
  guardes en structs**; pon **timeouts** en red/BD con `context.WithTimeout`.

## 6.3 UI y UX en Go

- **Web/Wails:** todo lo de `web-python.md` (HTML semántico, `label`, `aria-*`,
  HTMX con `hx-disabled-elt`/`hx-indicator`, foco, reduced-motion).
```go
// templ: botón con estado de envío accesible
templ SaveButton() {
	<button type="submit" hx-post="/guardar" hx-disabled-elt="this" hx-indicator="#spin">Guardar</button>
	<span id="spin" class="htmx-indicator" role="status">Guardando…</span>
}
```
- **Fyne/Gio:** tokens en un **tema propio** (en Fyne, implementa
  `fyne.Theme`); constantes de espacio y tamaños en un paquete; áreas táctiles
  ≥ 44 px; claro/oscuro; escala de texto.
- **Hilo de UI:** nunca bloquees el bucle de eventos; trabaja en goroutines y
  vuelve al hilo de UI con el mecanismo del toolkit (en Fyne ≥ 2.6, `fyne.Do`;
  **verifica** tu versión). Usa `context` para cancelar si la vista se cierra.
- **Cuatro estados** como tipo (`Loading/Ready/Empty/Failed`); errores técnicos
  a `slog`, mensajes humanos a la UI.
- **IX:** seguimiento del puntero, spring/decay al soltar, alternativas a
  gestos y reduced-motion como en `SKILL.md` (Parte 1); en toolkits inmediatos, pide
  redibujo mientras dure la animación.

## 6.4 Idioms y calidad

- **Formato y lint:** `gofmt` + `goimports` siempre; `go vet`, **`staticcheck`**
  y **`golangci-lint`** en CI (el build **falla** con errores de lint);
  `gosec` para seguridad; `go test -race ./...`.
- **Errores:** comprueba **inmediatamente**; nunca `_` para ignorarlos;
  **envuelve con `%w`** (`fmt.Errorf("leer config %s: %w", p, err)`); usa
  `errors.Is`/`errors.As`; errores centinela o tipos propios cuando el llamador
  deba inspeccionarlos; **no registres y devuelvas** el mismo error: regístralo
  **una vez**, donde se maneja (p. ej. en el handler superior).
- **Concurrencia:** nunca lances una goroutine sin saber **cómo termina**
  (contexto o `WaitGroup`); `errgroup` para el primer error de tareas
  paralelas; canales para comunicar, mutex para proteger estado; **sin
  variables globales mutables** (carreras de datos). Desde **Go 1.22** cada
  iteración de `for` tiene su propia variable (ya no hace falta pasar la variable
  del bucle como argumento); `sync.WaitGroup.Go` existe desde Go 1.25.
- **Logging:** `log/slog` estructurado (Go 1.21+).
- **Pruebas:** *table-driven*, subtests, `-race`, `testing/synctest` si
  procede; separa dominio puro para testear sin UI.
```go
func (s *Service) SyncSales(ctx context.Context) error {
	g, ctx := errgroup.WithContext(ctx)
	g.Go(func() error { return s.pushPending(ctx) })
	g.Go(func() error { return s.pullChanges(ctx) })
	if err := g.Wait(); err != nil {
		return fmt.Errorf("sincronizar ventas: %w", err)
	}
	return nil
}
```
**Pipeline de calidad:** `gofmt -l .` vacío · `go vet ./...` · `staticcheck ./...`
· `golangci-lint run` · `go test -race ./...` · `go mod tidy` (sin diff) ·
`govulncheck ./...`.

## 6.5 IPV en Go (resumen; reglas completas en `ipv-pos.md`)

- **Dinero:** `int64` en unidades menores, o **`shopspring/decimal`** para
  impuestos/porcentajes; **nunca `float64`**; en BD, enteros o `NUMERIC`
  (mapeado a string/decimal, no a float).
- **SQL tipado:** **`sqlc`** genera código Go desde SQL (ves la consulta
  exacta, fallos en compilación). SQLite: driver **puro Go**
  (`modernc.org/sqlite`, cross-compile sin CGO) o `mattn/go-sqlite3` (CGO);
  `PRAGMA journal_mode=WAL`, `foreign_keys=ON`, `busy_timeout`.
- **Venta = una transacción** (`BEGIN IMMEDIATE` en SQLite; `FOR UPDATE` en
  Postgres si hay servidor central) para evitar carreras de stock.
- **Idempotencia:** `UNIQUE(operation_id)` + `ON CONFLICT DO NOTHING`.
- **Sync:** goroutine con cola local, *backoff* exponencial, cancelable por
  `context`; la UI nunca espera a la red.

## 6.6 Checklist Go
- [ ] ¿Dominio en `internal/domain`, sin UI ni I/O?
- [ ] ¿`ctx` primero, timeouts en red/BD, ningún `ctx` en structs?
- [ ] ¿Errores envueltos con `%w`, sin `_`, registrados una sola vez?
- [ ] ¿Cada goroutine tiene condición de salida; `-race` limpio?
- [ ] ¿`gofmt/goimports`, `vet`, `staticcheck`, `golangci-lint` en CI?
- [ ] ¿UI web con `web-python.md`; UI nativa con tema propio y áreas táctiles?
- [ ] ¿Dinero en `int64`/`decimal`, `sqlc`, ventas transaccionales e idempotentes?

---
