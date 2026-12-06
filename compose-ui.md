---
name: compose-ui
description: >-
  Guía de UI para aplicaciones Kotlin con Jetpack Compose y Material Design 3.
  Úsala al crear, refactorizar o revisar pantallas, componentes visuales,
  temas y layouts adaptativos. Cubre state hoisting, modifiers, rendimiento
  composable, theming MD3, previews y diseño responsivo.
---

# UI en Jetpack Compose: Componentes, Theming y Layout Adaptativo

Esta skill define las reglas de interfaz de usuario para proyectos Kotlin/Compose. Aplícala siempre que generes o modifiques código de UI. El objetivo es producir componentes **reutilizables, testeables, accesibles y visualmente consistentes** con Material Design 3.

## 1. Principios de composición y state hoisting

Los composables deben ser **stateless** siempre que sea posible. El estado se eleva al llamador y los eventos se emiten hacia arriba (Unidirectional Data Flow)[reference:1].

**Patrón de firma recomendado:**

```kotlin
@Composable
fun MyComponent(
    value: String,                    // estado hacia abajo
    onValueChange: (String) -> Unit,  // eventos hacia arriba
    modifier: Modifier = Modifier     // parámetro estándar, primero opcional
) {
    // UI sin estado interno
}
En pantallas, el ViewModel expone el estado y la pantalla lo recoge con collectAsStateWithLifecycle(); luego lo pasa a composables hijos sin estado.

Si un componente necesita estado puramente visual (ej. expansión de un acordeón), usa rememberSaveable y mantenlo local.

2. Modifiers: orden y convenciones
Todo composable público debe aceptar modifier: Modifier = Modifier como primer parámetro opcional y aplicarlo al elemento raíz del layout.

El orden importa: padding().clickable() es distinto de clickable().padding(). Aplica modifiers que afectan el layout (padding, size) después de los listeners de clic si quieres que el área de padding también sea clicable.

No encadenes modifiers en el llamador para estilos internos del componente; el componente debe encapsular su propio estilo y exponer solo modifier para ajustes externos.

3. Rendimiento composable
API	Cuándo usarla
remember { }	Caché de cálculos costosos entre recomposiciones
derivedStateOf { }	Estado derivado de otro estado que cambia con frecuencia (ej. scroll) cuando la UI solo reacciona a un umbral
Referencias a métodos (viewModel::onEvent)	Evitar lambdas inestables que disparen recomposiciones en hijos
Ejemplo de derivedStateOf:

kotlin
val showJumpButton by remember {
    derivedStateOf { listState.firstVisibleItemIndex > 0 }
}
Evita crear objetos nuevos en cada composición dentro de parámetros de componentes hijos. Usa tipos estables (data class con val inmutables, ImmutableList o kotlinx.collections.immutable) cuando sea viable.

4. Theming con Material Design 3
Material 3 no usa colores hexadecimales directamente en los componentes; usa roles de color. Asigna colores a roles una sola vez en el tema y deja que los componentes lean de MaterialTheme.colorScheme.

kotlin
MaterialTheme(
    colorScheme = lightColorScheme(
        primary = Color(0xFF6750A4),
        onPrimary = Color.White,
        surface = Color(0xFFFEF7FF),
        // ...
    ),
    typography = Typography(),
    shapes = Shapes()
) {
    AppContent()
}
Reglas:

Nunca uses Color(0xFF...) dentro de un composable de feature; usa MaterialTheme.colorScheme.primary, .surface, .onSurface, etc.

Usa MaterialTheme.typography para estilos de texto, no TextStyle hardcodeados.

Para spacing, define tokens una sola vez (ver sección 5) y no disperses valores dp literales por la UI.

5. Layout adaptativo y sistema de espaciado
5.1 Window size classes
Usa calculateWindowSizeClass() o las APIs de androidx.compose.material3.adaptive en lugar de comprobaciones manuales de ancho con BoxWithConstraints. Las clases de breakpoint de MD3 son:

Clase	Rango de ancho	Dispositivos típicos	Columnas
Compact	< 600 dp	Teléfono vertical	4
Medium	600–839 dp	Tablet vertical, plegable	8
Expanded	840–1199 dp	Tablet horizontal, desktop pequeño	12
Large	1200–1599 dp	Desktop	12
Extra-large	1600 dp+	Ultra-wide	12
5.2 Spacing tokens
Define una escala de 8 dp y reutilízala:

kotlin
object AppSpacing {
    val xxs = 4.dp
    val xs  = 8.dp
    val sm  = 16.dp
    val md  = 24.dp
    val lg  = 32.dp
    val xl  = 48.dp
}
Aplica estos tokens a márgenes de pantalla, gaps entre paneles, padding interno de tarjetas y separación entre componentes.

5.3 Edge-to-edge e insets
Si dibujas detrás de las barras del sistema, llama a enableEdgeToEdge() en la Activity y aplica los insets correspondientes (statusBarsPadding(), navigationBarsPadding(), imePadding()) o configura Scaffold(contentWindowInsets = ...).

6. Componentes y patrones visuales
TopAppBar: usa TopAppBar (small) para la mayoría de pantallas; MediumTopAppBar o LargeTopAppBar para títulos prominentes. Conecta scrollBehavior para que colapse/expanda con el scroll. Limita los iconos de acción a 2–3 y desborda el resto en un menú.

FAB: prefiere ExtendedFloatingActionButton con etiqueta para claridad; puedes colapsarlo a solo icono al hacer scroll.

Bottom sheets: usa ModalBottomSheet para contenido suplementario no crítico. Siempre incluye un drag handle visible y haz el contenido scrollable si puede exceder el área visible.

Diálogos: solo para decisiones críticas que requieren atención inmediata. El botón de confirmación es TextButton, no un botón relleno; el de descarte va a la izquierda.

Snackbars: feedback breve y no crítico, con acción opcional (ej. “Undo”). Aparecen en la parte inferior, por encima de la Navigation Bar y debajo del FAB.

7. Previews y organización de archivos
Crea una @Preview privada para cada composable público. Usa @Preview(showBackground = true) e incluye variantes Light/Dark cuando aplique. Pasa datos dummy estáticos al composable sin estado.

Organiza componentes compartidos en archivos como DesignSystem.kt o Components.kt si se usan en varias features.

8. Checklist de UI
□ ¿El composable acepta modifier: Modifier = Modifier como primer parámetro opcional y lo aplica al raíz?
□ ¿El estado está elevado y los eventos se emiten hacia arriba?
□ ¿Se usan roles de MaterialTheme.colorScheme y MaterialTheme.typography en lugar de valores hardcodeados?
□ ¿El spacing usa tokens de la escala definida?
□ ¿El layout usa Window Size Classes o APIs adaptativas en lugar de ramas manuales por ancho?
□ ¿Existe una @Preview para el composable?
□ ¿Los iconos de acción en la App Bar están limitados y con contentDescription?