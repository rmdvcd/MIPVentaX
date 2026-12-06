# Unslop: limpieza de código generado por IA

> Archivo de referencia de la skill **product-craft**. Léelo cuando la tarea lo requiera (ver router en `SKILL.md`). Los principios universales, valores unificados y equivalencias están en `SKILL.md` (Parte 1).
> (Antes: Parte 9 de la super-skill.)

**Objetivo:** eliminar artefactos de bajo valor (comentarios redundantes, código
muerto, estilo inconsistente) **preservando comportamiento e intención**.

## 9.1 Flujo
1. **Triaje:** por archivo, detecta redundancia, código muerto e
   inconsistencias; identifica framework y sistema de estilos (Vue/Nuxt,
   Compose, SwiftUI, Django/Jinja, Tailwind, Rust, Go).
2. **Quita comentarios redundantes** (los que repiten el nombre/props/función);
   comentarios HTML en plantillas salvo que expliquen UX o negocio no obvio;
   TODOs sin información accionable ("TODO: add logic").
3. **Borra caminos no usados:** imports, variables, props, computed, watchers,
   helpers, ramas inalcanzables o *placeholders*; **bloques comentados** salvo
   petición expresa.
4. **Normaliza estilos** (ver 9.4) alineando con componentes vecinos.
5. **Valida:** el comportamiento y la UI no cambian salvo la limpieza; conserva
   los comentarios de **por qué**.

## 9.2 Lista de decisión
- ¿El comentario dice **por qué**? → **conservar.** ¿Solo parafrasea el código?
  → **quitar.**
- ¿Se referencia en algún sitio? Si no → **eliminar** (comprueba reflexión,
  DI, serialización, exports públicos y rutas por convención antes).
- ¿Quitarlo cambia comportamiento o expectativas de tests? → conservar o reevaluar.

## 9.3 Heurísticas de comentarios
- **Quitar:** "Handle click", "Render header", "Fetch user" cuando el código es explícito.
- **Conservar:** "Workaround para bug de foco en Safari", "Exigido por el
  contrato del backend", "No reordenar por timing de animación", referencias a
  tickets/issues que explican un workaround.
- **Acortar:** un párrafo → una línea con la restricción no obvia.

## 9.4 Normalización por tecnología
| Tecnología | Acciones |
|---|---|
| **Tailwind / Vue / Nuxt** | `w-10 h-10` → `size-10`; orden y agrupación de clases coherentes con el vecindario; no mezclar `p-*` con `px-*/py-*` en el mismo componente; tokens semánticos de Nuxt UI (`color`/`variant` props) en lugar de colores crudos (verifica con tu versión); quitar `defineProps/defineEmits/computed` y `ref/computed` sin usar |
| **CSS** | quitar clases no referenciadas; consolidar declaraciones duplicadas |
| **Kotlin/Compose** | imports sin usar; `Color(0xFF…)` → roles de `MaterialTheme`; `dp` literales → tokens; lambdas inestables → referencias; herramientas: `ktlint`, `detekt`, inspecciones del IDE |
| **Swift/SwiftUI** | `.font(.system(size:))` → estilos semánticos; vistas gigantes → subvistas; `ViewModel` innecesario con `@Observable`; herramientas: `SwiftLint`, `SwiftFormat`, `Periphery` (código no usado) |
| **Python/Django/Jinja** | imports sin usar, plantillas con comentarios triviales; `ruff` (F401/F841), `vulture` |
| **Rust** | `cargo clippy`, `cargo fmt`, `cargo machete`/`udeps` (deps sin usar), warnings de `unused` del compilador, `cargo fix`; `unwrap()` → `?`; quitar `clone()` innecesarios |
| **Go** | `gofmt`/`goimports`, `go vet`, `staticcheck` (incl. código no usado), `golangci-lint`, `go mod tidy`; errores ignorados con `_` → manejarlos |
| **TypeScript/JS** | imports/variables sin usar; helpers de un solo uso → inline |

## 9.5 Salida y límites
- **Diff limpio y centrado**: solo eliminación/normalización; **sin refactors ni
  renombrados ajenos**.
- Si algo **podría cambiar el comportamiento**, explica el riesgo y **no lo cambies**.
- **Guardarraíles:** conserva comentarios que codifican restricciones, contexto
  histórico o bugs conocidos; conserva referencias a tickets; no cambies flujo
  de datos, comportamiento en runtime ni salida de UI.
- Ejemplos de petición: "Quita comentarios inútiles y imports sin usar",
  "Limpia este `.vue`: comentarios de plantilla y clases Tailwind",
  "Normaliza los colores de botones de Nuxt UI", "Borra código muerto y
  placeholders pero conserva los workarounds".

---
