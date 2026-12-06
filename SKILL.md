---
name: product-craft
description: >-
  Super-skill de ingeniería de producto multiplataforma: UI (apariencia y
  composición), UX (flujos, estados, accesibilidad) e IX (gestos, física,
  feedback) para Android (Kotlin/Jetpack Compose + Material 3), iOS (SwiftUI +
  HIG), Web Python (Django/Flask/FastAPI + HTMX + Alpine.js + Tailwind), Rust
  (Tauri, egui, iced, Slint, Dioxus, Leptos) y Go (Wails, Fyne, Gio,
  templ + HTMX). Incluye sistema de diseño (design-system.md), notificaciones
  tipo toast/snackbar/Dynamic Island, diseño e implementación de IPV/POS
  (punto de venta e inventario offline-first, PCI DSS), idioms y tooling de
  Rust y Go, y "unslop" (limpieza de código generado por IA). Úsala SIEMPRE que
  el usuario pida crear, mejorar, revisar, depurar o limpiar una interfaz, un
  componente, un flujo, animaciones, gestos, notificaciones, un sistema de
  diseño, un TPV/IPV/inventario o código en Kotlin, Swift, Python web, Rust o
  Go, aunque no mencione "UI", "UX" ni "skill".
---

# Product Craft — Super-skill UI · UX · IX · IPV · Rust · Go

Skill que fusiona 13 guías (Compose UI/UX/IX, SwiftUI UI/UX/IX, WebUI
UI/UX/IX, IPV/POS, unslop, sistema de diseño y notificaciones) y añade módulos
de **Rust** y **Go**. Usa **divulgación progresiva**: este archivo contiene el
router y los fundamentos universales (Parte 1, **léelos siempre**); el detalle
de cada plataforma/dominio vive en `references/` y **solo se carga cuando la
tarea lo requiere**.

> **Convenciones del documento.** "Regla" = obligatorio salvo justificación.
> "Valor de partida" = ajustable al proyecto. Los fragmentos de código son
> **esqueletos**: verifica versiones de API/crates/librerías antes de usarlos.
> Las incidencias detectadas al fusionar los documentos originales están en
> `references/errata-sources.md`.

## 0. Cómo usar esta skill (router)

1. **Identifica plataforma(s) y dominio** con la tabla.
2. **Busca `design-system.md`** (o `DESIGN.md`) en la raíz del proyecto y
   `CLAUDE.md`/`AGENTS.md`. Si existe, **respétalo** (tokens, componentes,
   anti-patrones). Si no existe y se va a diseñar UI, propón crearlo (§1.5).
3. **Lee siempre la Parte 1** (este archivo) y **después abre el/los archivos
   de `references/`** que indique la tabla. Lee cada archivo elegido completo.
4. **Antes de entregar:** pasa la **checklist universal** (al final de este
   archivo) y la de plataforma (`references/checklists.md`). Si editaste código
   existente, aplica `references/unslop.md` sin cambiar comportamiento.

| Si el trabajo es… | Lee (además de este archivo) |
|---|---|
| Android / Kotlin / Compose | `references/android-compose.md` (+ `notifications.md` si hay feedback) |
| iOS / SwiftUI | `references/ios-swiftui.md` (+ `notifications.md`) |
| Web Python (Django, Flask, FastAPI, HTMX, Alpine, Tailwind) | `references/web-python.md` (+ `notifications.md`) |
| Rust (escritorio, WASM, backend, CLI) | `references/rust.md` (+ `web-python.md` si la UI es webview/Tauri) |
| Go (escritorio, web SSR, backend, CLI) | `references/go.md` (+ `web-python.md` si la UI es web/Wails) |
| Toasts, snackbars, notificaciones, "Dynamic Island" | `references/notifications.md` |
| Punto de venta, inventario, TPV, retail | `references/ipv-pos.md` + el módulo de la plataforma elegida |
| "Limpia", "quita comentarios inútiles", código con "slop" de IA | `references/unslop.md` |
| App multiplataforma | §1.4 de este archivo + `notifications.md` §7.4 + los módulos de cada plataforma |
| Revisión final / auditoría | checklist universal (abajo) + `references/checklists.md` |
| Dudas sobre fuentes o correcciones a las guías originales | `references/errata-sources.md` |

### Mapa de archivos
| Archivo | Contenido |
|---|---|
| `SKILL.md` (este) | Router · **Parte 1** fundamentos universales (UI/UX/IX, valores unificados, equivalencias, sistema de diseño, micro-UX) · checklist universal |
| `references/android-compose.md` | Kotlin + Jetpack Compose + M3 (UI · UX · IX) |
| `references/ios-swiftui.md` | SwiftUI + HIG (UI · UX · IX) |
| `references/web-python.md` | Django/Flask/FastAPI + HTMX + Alpine + Tailwind (UI · UX · IX) |
| `references/rust.md` | Rust: stack de UI, arquitectura, UI/UX/IX, idioms, tooling, IPV |
| `references/go.md` | Go: stack de UI, arquitectura, UI/UX/IX, idioms, tooling, IPV |
| `references/notifications.md` | Toast · snackbar · "isla", por plataforma |
| `references/ipv-pos.md` | IPV/POS offline-first, dinero, PCI DSS |
| `references/unslop.md` | Limpieza de código generado por IA (Kotlin, Swift, Python, Rust, Go, Tailwind…) |
| `references/checklists.md` | Checklists por plataforma y dominio |
| `references/errata-sources.md` | Errata, decisiones de fusión y fuentes |

---

# PARTE 1 — Fundamentos universales

## 1.1 Las tres capas

| Capa | Responde a | Ejemplos |
|---|---|---|
| **UI** | ¿Cómo se ve y se compone? | Componentes, tokens, theming, layout adaptativo, previews |
| **UX** | ¿Qué se muestra, en qué orden y con qué consecuencias? | Flujos, navegación, estados cargando/vacío/error, confirmación vs deshacer, microcopy, accesibilidad semántica |
| **IX** | ¿Cómo responde al toque/teclado/ratón? | Gestos, springs, momentum, feedback háptico, interrupciones, alternativas accesibles |

Una pantalla bien hecha resuelve las tres. Si solo te piden "que se vea bien",
revisa igualmente UX (estados) e IX (feedback, reduced-motion).

## 1.2 Principios universales (valen en cualquier plataforma)

1. **Una acción primaria evidente por pantalla.** Si hay más de 2–3 acciones de
   igual peso visual, la jerarquía está mal.
2. **Consistencia con la plataforma.** Usa los patrones canónicos (App Bar/
   Toolbar, Tab/Navigation Bar, sheets, snackbars, alerts). No inventes
   interacciones para algo que ya tiene patrón.
3. **Feedback inmediato.** Toda acción produce respuesta visible/háptica/
   sonora en **< 100 ms**; lo asíncrono necesita estado de carga explícito.
4. **Reversibilidad > confirmación.** Prefiere **Deshacer** (snackbar/toast/
   banner) a "¿Seguro?". Reserva diálogos para decisiones críticas o
   irreversibles; ahí, botones con verbos ("Eliminar archivo"), no "Sí/No".
5. **Cuatro estados siempre diseñados:** cargando, vacío, error, éxito parcial.
   Nunca solo el camino feliz.
6. **UI como función del estado (UDF).** Estado hacia abajo, eventos hacia
   arriba. Componentes sin estado cuando sea posible; el estado vive en el
   llamador/ViewModel/servidor.
7. **Optimistic UI con recuperación.** Refleja el resultado ya; si falla,
   revierte, explica y conserva la entrada del usuario.
8. **La entrada del usuario manda sobre cualquier animación.** Toda animación
   es interrumpible y conserva la velocidad al redirigirse.
9. **Física, no lineal.** Springs/decay en lo que el usuario toca; easing solo
   para anuncios del sistema.
10. **Todo gesto tiene alternativa** (botón, menú, teclado, acción de
    accesibilidad). Un usuario que no puede arrastrar debe completar la tarea.
11. **Accesibilidad semántica de serie:** etiqueta en todo control no textual,
    encabezados reales, agrupación lógica, anuncio del resultado, color nunca
    como único indicador, "reducir movimiento" respetado, Dynamic Type/zoom.
12. **Microcopy humano:** voz activa, verbos de acción ("Guardar cambios"), el
    error dice qué pasó, por qué y qué hacer. Nada de "Error 500", `nil`,
    `NullPointerException`, tokens CSRF.
13. **Tokens, no valores sueltos.** Colores, tipografía, espacio, radios y
    tiempos salen de un sistema (tema MD3, asset catalog, variables CSS,
    `design-system.md`).

## 1.3 Valores unificados de referencia

| Concepto | Android (Compose/M3) | iOS (HIG) | Web (WCAG 2.2) |
|---|---|---|---|
| **Área táctil mínima** | **48×48 dp** (Material) | **44×44 pt** (HIG) | **24×24 px** AA (2.5.8); **44×44 px** práctico táctil |
| **Escala de espacio** | 8 dp: 4·8·16·24·32·48 | 4 pt: 4·8·12·16·20·24·32·40·48 | 4/8 px: 4·8·12·16·24·32 |
| **Micro-interacción** | 100–200 ms | 100–200 ms | 100–200 ms (hover/focus/toggle) |
| **Entrada/salida de contenido** | 200–300 ms | 200–300 ms | 200–300 ms máx. |
| **Transición de pantalla** | 300–500 ms | 300–500 ms | < 300 ms recomendado |
| **Máximo en flujos frecuentes** | evitar > 500 ms | evitar > 500 ms | evitar > 300–500 ms |
| **Contraste** | 4.5:1 texto; 3:1 UI | 4.5:1 texto; 3:1 UI | 4.5:1 texto; 3:1 texto grande y UI |
| **Reducir movimiento** | respetar ajuste del sistema | `accessibilityReduceMotion` | `prefers-reduced-motion` |
| **Háptico** | `LocalHapticFeedback` en umbrales | `.sensoryFeedback` (iOS 17+) | `navigator.vibrate` solo si aporta; no esencial |
| **Respuesta total a una acción** | < 400 ms o feedback visible (umbral de Doherty) | igual | igual |

> **Nota:** el "48×48 pt en iOS 17+" que aparecía en una de las guías
> originales **no es una cifra de la HIG**; para iOS se usa **44×44 pt**.
> (Ver `references/errata-sources.md`.)

## 1.4 Equivalencias de conceptos entre plataformas

| Concepto | Compose | SwiftUI | Web (HTMX/Alpine/CSS) | Rust | Go |
|---|---|---|---|---|---|
| Estado local | `remember`/`rememberSaveable` | `@State` | Alpine `x-data` / DOM | estado de la app (`struct` + mensajes) | estado en servicio/struct |
| Modelo observable | `ViewModel` + `StateFlow` + `collectAsStateWithLifecycle()` | `@Observable` (iOS 17+) | fragmento HTML del servidor | MVU (iced), signals (Leptos/Dioxus) | servicio + canal/callback a la UI |
| Navegación 1.er nivel | `NavigationBar` (3–5) | `TabView` (3–5) | `<nav>` landmark | pestañas/side-bar del toolkit | idem toolkit/SSR |
| Navegación jerárquica | Navigation Compose | `NavigationStack` | enlaces/`hx-boost` | router del framework | router (`net/http`, chi) |
| Layout adaptativo | Window Size Classes | `horizontalSizeClass` | media/container queries | layout flexbox (Taffy/Slint) | layout del toolkit |
| Colores/tema | `MaterialTheme.colorScheme` | colores semánticos + Asset Catalog | variables CSS / `@theme` | tema del framework | tema (Fyne theme) / CSS |
| Texto escalable | `MaterialTheme.typography` | estilos del sistema (Dynamic Type) | `rem`, zoom 200 % | escala del toolkit | escala del toolkit |
| Seguir el dedo | `Animatable.snapTo` | `DragGesture.onChanged` | Pointer Events | eventos del toolkit | eventos del toolkit |
| Asentamiento físico | `animateTo`/`animateDecay` | `.spring`/`.interactiveSpring` | CSS/Motion; WAAPI | animación del toolkit | idem |
| Gesto compuesto | `pointerInput` | `.simultaneously/.sequenced/.exclusively` | Pointer Events | idem | idem |
| Háptico | `LocalHapticFeedback` | `.sensoryFeedback` | `vibrate()` (limitado) | plugin/OS | plugin/OS |
| Anuncio a lector | `semantics { liveRegion }` | `AccessibilityNotification.Announcement` | `aria-live` / `role=status` | AccessKit | webview ARIA / Fyne limitado |
| Reduced motion | ajuste del sistema | `accessibilityReduceMotion` | `prefers-reduced-motion` | consultar al SO/toolkit | idem |
| Snackbar/toast | `SnackbarHost` | overlay propio | toast propio | overlay propio | overlay propio |
| Vacío/error | componente inline + reintento | `ContentUnavailableView` | fragmento HTML + botón | widget propio | widget propio |
| Preview | `@Preview` | `#Preview` | storybook/plantilla | ejemplos/tests | tests/ejemplos |

## 1.5 Sistema de diseño y pulido visual

### Cómo trabajar con `design-system.md`
- Archivo Markdown en la raíz (junto a `CLAUDE.md`): **tokens exactos + razonamiento**
  (qué usar y por qué). `CLAUDE.md` dice cómo se programa; `design-system.md`,
  cómo se ve. Referéncialo: *"Antes de crear o modificar UI, léelo y úsalo
  estrictamente."*
- **Si falta:** pide 2–3 referencias del rubro (buscar el rubro en inglés en
  Dribbble/Behance/Mobbin/Awwwards), extrae paleta (hex), tipografías y
  tamaños, espacios, bordes y estilo de botones/tarjetas, **mezcla** varias y
  guárdalo. El humano elige el gusto; la IA aplica las reglas.
- **Evita la deriva:** si cambia el diseño real, actualiza el archivo. Añade
  lint/revisión; nada comprueba solo que el código lo cumple.
- Plantilla mínima de tokens:

```yaml
colors: { bg: "#0C1424", surface: "#121C30", text: "rgb(255 255 255 / .87)", accent: "#4DB8FF" }
typography: { scale: { h1: 56, h2: 36, h3: 24, body: 16, small: 13 }, numerals: tabular }
spacing: [4, 8, 12, 16, 24, 32, 48, 80]
radius: { sm: 8, md: 12, lg: 24, pill: 999 }
motion: { press: 0ms, ui: 200-300ms, spring: { bounce: 0.1, duration: 0.4 } }
a11y: { contrast-text: 4.5, contrast-ui: 3, min-target: "plataforma (§1.3)" }
```

### Reglas de pulido visual (valores de partida)
1. **Un protagonista por pantalla** (lo que el usuario vino a ver: más grande y
   pesado); el resto se subordina con tamaño, peso, color y espacio. *Test:*
   entrecierra los ojos; si lo primero que ves no es lo importante, reordena.
2. **Un solo acento**; el color de estado (verde/rojo/azul/ámbar) solo en el
   icono. Texto neutro, nunca negro/blanco puro.
3. **Un borde izquierdo común** (alinea a la izquierda; no centres texto de
   varias líneas) y **proximidad**: menos espacio dentro de un grupo que entre
   grupos. Centrar solo líneas cortas aisladas.
4. **Espaciado solo con la escala**; ≤ 3 tamaños de gap por componente.
5. **Radios concéntricos:** radio interno = radio externo − padding.
6. **Barras de cristal:** `backdrop-filter`/material translúcido con blur ~30
   px; las etiquetas deben seguir legibles.
7. **Tipografía grande, tracking apretado** (≈ −0.03 a −0.06 em en tamaños
   grandes); **dígitos tabulares** en precios, totales, relojes y tablas.
8. **Un set de iconos**, un tamaño base, trazo igual al peso del texto;
   iconos asimétricos (play, flecha) con **ajuste óptico**, no centrado
   matemático; las acciones **morfean** (play↔pausa), no se intercambian.
9. **Crece, no aparezcas:** los elementos nuevos nacen de su origen con spring
   (píldora → tarjeta; menú lateral que **empuja** la página).
10. **Modo oscuro:** sin `#000`; fondo con matiz (p. ej. `#0C1424`/`#121212`);
    texto ~87 %; acento desaturado; **elevación = superficie más clara**, no
    sombra negra (usa halo/*glow*); fotos atenuadas; contraste contra la
    superficie real.
11. **Datos en grupos y visualizados:** tarjetas por contexto (hora/semana),
    barras de rango en lugar de listas de texto, datos clave en fila (label
    pequeño arriba + valor).
12. **Acciones con jerarquía:** un primario sólido + secundario suave; dos
    botones del mismo peso compiten.

### Formularios y componentes (micro-UX)
- **Label visible y persistente encima del campo; el placeholder es solo un
  ejemplo de formato** (`ej. jane@acme.com`), nunca el label (desaparece al
  escribir, suele fallar contraste y WCAG 3.3.2).
- **Selección:** 2–5 opciones → **radios visibles**; selección múltiple →
  **chips** seleccionables; **dropdown solo para listas largas** (con
  búsqueda). Pregunta como etiqueta ("¿Qué tamaño tiene tu equipo?") y barra
  de progreso en flujos largos.
- **Confirmación destructiva:** título = acción + objeto ("¿Eliminar
  archivo?"); cuerpo = consecuencia concreta ("Se eliminará *brief.pdf* de
  forma permanente"); botones **Cancelar** (secundario) / **Eliminar archivo**
  (peligro); × y Esc; foco inicial en la opción segura.
- **Ley de Parkinson / menos pulsaciones:** autocompleta y usa valores por
  defecto (p. ej. código postal → dirección).
- **Carruseles:** deja **asomar la siguiente tarjeta** (~30 %) para comunicar
  "hay más". **Modales:** atenúa el fondo (~70 %) y un único foco.
- **Avisos importantes:** estilo de contenido, no de anuncio (banner
  blindness). **Opciones:** ≤ ~6 visibles por decisión; el resto tras "ver más".
- **Dígitos tabulares** donde una cifra cambie o se alinee en columnas
  (`font-variant-numeric: tabular-nums` en web; equivalentes en cada toolkit).

### Leyes de UX útiles
Doherty (< 400 ms), Fitts (objetivos grandes y cercanos), Hick (menos
opciones), Jakob (no reinventes patrones), Miller (agrupa en bloques),
Tesler (la complejidad la absorbe el sistema), Postel (liberal al aceptar,
estricto al emitir), cierre/figura-fondo/conectividad uniforme (Gestalt),
estética-usabilidad (lo bonito parece más usable, pero no lo sustituye).

---

## Checklist universal (antes de entregar cualquier UI)

- [ ] Una acción primaria clara; ≤ 2 secundarias de peso comparable.
- [ ] Patrones canónicos de la plataforma (no inventados).
- [ ] Tokens (color/tipografía/espacio/radio/tiempos) y `design-system.md` respetados; cero valores sueltos.
- [ ] Cuatro estados diseñados (cargando, vacío, error, éxito parcial).
- [ ] Feedback < 100 ms; botón de mutación deshabilitado + progreso.
- [ ] Reversibilidad: Undo antes que "¿Seguro?"; confirmaciones con verbos y consecuencia.
- [ ] Microcopy humano (voz activa, error = qué/por qué/qué hacer).
- [ ] Accesibilidad: etiquetas, encabezados, foco visible, contraste, color no único, zoom/Dynamic Type, reduced-motion.
- [ ] Todo gesto con alternativa; todo `animation` interrumpible.
- [ ] Probado en claro/oscuro y con lector de pantalla de la plataforma.

> Checklists por plataforma/dominio: `references/checklists.md`.
