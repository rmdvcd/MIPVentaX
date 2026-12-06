# Checklists por plataforma y dominio

> Archivo de referencia de la skill **product-craft**. Léelo cuando la tarea lo requiera (ver router en `SKILL.md`). Los principios universales, valores unificados y equivalencias están en `SKILL.md` (Parte 1).
> (Antes: Parte 10.2 de la super-skill. La checklist universal está en `SKILL.md`.)

## 10.2 Por plataforma (resumen)
**Compose:** `modifier` primero y al raíz · estado elevado · `MaterialTheme` roles · spacing tokens · Window Size Classes · `@Preview` · `Animatable`+`pointerInput`+`VelocityTracker` · alternativa accesible · `LocalHapticFeedback` solo en umbrales · `contentDescription` + `enableAccessibilityChecks`.
**SwiftUI:** propiedad de estado mínima · `TabView` 3–5 + `NavigationStack` · toolbar sin sobrecarga · `horizontalSizeClass` · 4 pt y 44×44 pt · colores/fuentes semánticos · `#Preview` · `.spring`/`.interactiveSpring` · `@GestureState` vs `@State` · `Button` para toques · `.sensoryFeedback` · `.accessibilityLabel/Value/Action`.
**Web Python:** landmarks y `lang` · encabezados secuenciales · `label for` + `aria-invalid/describedby` · 4 pt · 24/44 px · linter de a11y en CI · `prefers-reduced-motion` · foco con doble anillo · focus trap · `hx-disabled-elt` + `aria-busy` + `aria-live` · alternativa a arrastre (2.5.7) · disparadores HTMX semánticos · foco tras swap.
**Rust:** núcleo ≠ UI · hilo de UI libre · tokens en `theme.rs` · `Load<T>` · AccessKit/ARIA · `thiserror/anyhow` · sin `unwrap` · `fmt/clippy/test/machete/deny` · dinero `i64`+`Decimal`.
**Go:** dominio en `internal/` · `ctx` primero · errores `%w` · goroutines con salida · `gofmt/vet/staticcheck/golangci-lint -race` · UI web = `web-python.md` · dinero `int64`/`decimal` + `sqlc`.
**Notificaciones:** componente por plataforma · 1 acción con verbo · error/carga persistentes · pausa hover/foco · anuncio a lector · springs interrumpibles.
**IPV:** stock = movimientos · `operation_id` · cola offline · dinero exacto · split 2 paneles · PCI DSS (sin PAN).

---
