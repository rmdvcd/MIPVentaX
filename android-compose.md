# Android: Kotlin + Jetpack Compose (Material 3)

> Archivo de referencia de la skill **product-craft**. Léelo cuando la tarea lo requiera (ver router en `SKILL.md`). Los principios universales, valores unificados y equivalencias están en `SKILL.md` (Parte 1).
> (Antes: Parte 2 de la super-skill.)

## 2.1 UI

**Composición y state hoisting.** Composables **stateless** siempre que se
pueda; estado hacia abajo, eventos hacia arriba (UDF).

```kotlin
@Composable
fun MyComponent(
    value: String,                    // estado hacia abajo
    onValueChange: (String) -> Unit,  // eventos hacia arriba
    modifier: Modifier = Modifier     // primer parámetro opcional
) { /* UI sin estado interno */ }
```
- En pantallas, el `ViewModel` expone el estado y la pantalla lo recoge con
  `collectAsStateWithLifecycle()`, pasándolo a hijos sin estado.
- Estado puramente visual local (p. ej. acordeón): `rememberSaveable`.

**Modifiers.** Todo composable público acepta `modifier: Modifier = Modifier`
(primer opcional) y lo aplica al elemento raíz. El **orden importa**
(`padding().clickable()` ≠ `clickable().padding()`). El componente encapsula su
estilo interno; el llamador solo ajusta con `modifier`.

**Rendimiento.**
| API | Cuándo |
|---|---|
| `remember { }` | cachear cálculos costosos entre recomposiciones |
| `derivedStateOf { }` | estado derivado de otro que cambia mucho (scroll) cuando la UI solo reacciona a un umbral |
| Referencias a método (`viewModel::onEvent`) | evitar lambdas inestables |
- Evita crear objetos nuevos por composición en parámetros de hijos; usa tipos
  estables (`data class` con `val`, `ImmutableList`).

**Theming M3.** Roles de color, no hex dentro de features.
- Asigna colores a roles una vez en `MaterialTheme(colorScheme = …, typography = …, shapes = …)`.
- Prohibido `Color(0xFF…)` dentro de composables de feature; usa
  `MaterialTheme.colorScheme.primary/surface/onSurface…` y
  `MaterialTheme.typography`.
- Spacing con tokens únicos:
```kotlin
object AppSpacing { val xxs = 4.dp; val xs = 8.dp; val sm = 16.dp; val md = 24.dp; val lg = 32.dp; val xl = 48.dp }
```

**Layout adaptativo.** Usa `calculateWindowSizeClass()` o
`material3.adaptive`, no `BoxWithConstraints` manual.
| Clase | Ancho | Típico | Columnas |
|---|---|---|---|
| Compact | < 600 dp | móvil vertical | 4 |
| Medium | 600–839 dp | tablet vertical, plegable | 8 |
| Expanded | 840–1199 dp | tablet horizontal | 12 |
| Large | 1200–1599 dp | escritorio | 12 |
| Extra-large | ≥ 1600 dp | ultra-wide | 12 |

**Edge-to-edge e insets.** `enableEdgeToEdge()` en la Activity y aplica
`statusBarsPadding()`, `navigationBarsPadding()`, `imePadding()` o
`Scaffold(contentWindowInsets = …)`.

**Componentes.**
- `TopAppBar` (small) por defecto; `Medium/LargeTopAppBar` para títulos
  prominentes, con `scrollBehavior`. Máx. 2–3 iconos de acción; el resto en menú.
- **FAB:** preferir `ExtendedFloatingActionButton` con etiqueta; puede
  colapsar a icono al hacer scroll.
- `ModalBottomSheet` para contenido suplementario: **drag handle visible** y
  contenido scrollable.
- **Diálogos** solo para decisiones críticas; confirmación = `TextButton`,
  descarte a la izquierda.
- **Snackbars:** feedback breve no crítico con acción opcional ("Undo"); abajo,
  sobre la Navigation Bar y bajo el FAB.
- `FilterChip` para filtros; `AssistChip` para sugerencias; **no** chips como
  acción primaria (para eso `Button`/`FilledTonalButton`).

**Previews.** `@Preview` privada por composable público, con datos dummy y
variantes claro/oscuro. Componentes compartidos en `DesignSystem.kt`/`Components.kt`.

## 2.2 UX

- **Una sola Activity** + Navigation Compose; cada destino = composable de
  pantalla con su `ViewModel`.
- Pantalla raíz de sección con `TopAppBar` (título y, si procede, retroceso con
  `contentDescription = "Back"`). Acciones globales en la App Bar; la **acción
  principal creativa** en el FAB; **no dupliques** la misma acción.
- `NavigationBar` para 3–5 destinos de primer nivel; si hay más, agrupa en
  "Más" o replantea la arquitectura de información.
- **Estados:**
| Estado | Qué mostrar |
|---|---|
| Cargando | progreso (lineal/circular) y, si se puede, skeleton; no bloquees toda la UI por una sección |
| Vacío | por qué no hay contenido + acción para resolverlo ("Añadir primer elemento") |
| Error | lenguaje humano, causa probable, **reintento**; sin stack traces ni HTTP crudo; error recuperable = componente **inline**, no diálogo |
| Éxito parcial | muestra lo cargado + aviso no bloqueante de lo fallido |
- **Reversibilidad:** Snackbar con "Undo" o diálogo de confirmación. **Optimistic
  UI** con reversión si el servidor rechaza.
- **Chips y sheets:** el sheet no es para decisiones críticas (eso es diálogo).
- **Accesibilidad semántica:** `contentDescription` en todo elemento
  interactivo no textual (si hay `Text` visible al lado, `null` en el icono para
  no duplicar); `contentDescription = null` en decorativas;
  `Modifier.semantics(mergeDescendants = true)` en tarjetas/filas clicables;
  `Modifier.semantics { heading() }` en títulos de sección; pruebas con
  `enableAccessibilityChecks()` (`ui-test-junit4-accessibility`) y **TalkBack**.
- **Microcopy:** voz activa, "Guardar cambios" no "Aceptar"; títulos de diálogo
  que describen la decisión ("¿Descartar borrador?").

## 2.3 IX

**Principios.** La interacción del usuario tiene prioridad absoluta (detén o
redirige la animación al primer toque); la UI **sigue al dedo** (`snapTo`
durante el drag); el asentamiento es **físico** (`animateTo`/`animateDecay`
con la velocidad de `VelocityTracker`); todo gesto tiene **cancelación**
(vuelve al origen si no cruza el umbral); feedback multimodal cuando aporte
(visual, háptico en umbrales, semántico para lectores).

**Herramientas.**
- `Animatable` (`androidx.compose.animation.core.Animatable`, **no**
  `androidx.compose.animation.Animatable`): `snapTo`, `stop()`, `animateTo`.
- `Modifier.pointerInput(Unit)` + `awaitPointerEventScope` (`awaitFirstDown`,
  `horizontalDrag`).
- `VelocityTracker`: acumula posiciones y da la velocidad al soltar.

**Patrón canónico: swipe-to-dismiss con control total** (basado en el patrón de
la documentación oficial; ajusta imports/versiones):
```kotlin
fun Modifier.swipeToDismiss(onDismissed: () -> Unit): Modifier = composed {
    val offsetX = remember { Animatable(0f) }
    pointerInput(Unit) {
        val decay = splineBasedDecay<Float>(this)
        coroutineScope {
            while (true) {
                val velocityTracker = VelocityTracker()
                offsetX.stop()                                   // 1. un toque nuevo detiene la animación
                val pointerId = awaitPointerEventScope { awaitFirstDown().id }
                awaitPointerEventScope {
                    horizontalDrag(pointerId) { change ->        // 2. seguir al dedo
                        launch { offsetX.snapTo(offsetX.value + change.positionChange().x) }
                        velocityTracker.addPosition(change.uptimeMillis, change.position)
                        change.consume()
                    }
                }
                val velocity = velocityTracker.calculateVelocity().x
                val target = decay.calculateTargetValue(offsetX.value, velocity)
                offsetX.updateBounds(-size.width.toFloat(), size.width.toFloat())
                launch {                                         // 3. umbral/velocidad
                    if (kotlin.math.abs(target) <= size.width) {
                        offsetX.animateTo(0f, initialVelocity = velocity)   // retorno elástico
                    } else {
                        offsetX.animateDecay(velocity, decay); onDismissed()
                    }
                }
            }
        }
    }.offset { IntOffset(offsetX.value.roundToInt(), 0) }
}
```
No uses el `SwipeToDismiss` clásico si necesitas control del umbral o del retorno.

**Animaciones sin gesto.**
- `animate*AsState` para transiciones de estado simples (se cancelan/reinician solas).
- `AnimatedVisibility` para contenido secundario (`fadeIn + expandVertically`).
- Listas: `Modifier.animateItem()` (Compose Foundation reciente; el antiguo
  `animateItemPlacement()` está deprecado — verifica tu versión).
- Duraciones: micro 100–200 ms; pantalla 300–500 ms; evita > 500 ms en flujos
  frecuentes.

**Háptico.** `LocalHapticFeedback.current.performHapticFeedback(HapticFeedbackType.LongPress)`
solo en confirmaciones de umbral (cruzar el punto de descarte, completar un
long-press, llegar al inicio de la lista). No en cada toque.

**Accesibilidad en la interacción.** Alternativa explícita al gesto (botón
"Eliminar" o acción de menú); anuncia el resultado con
`semantics { liveRegion = LiveRegionMode.Polite }`; no dependas solo de color o
movimiento; prueba con TalkBack.

---
