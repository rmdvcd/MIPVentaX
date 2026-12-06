---
name: compose-ix
description: >-
  Guía de interacción (IX) para aplicaciones Kotlin/Compose. Úsala al
  implementar gestos, animaciones reactivas, sincronización de eventos
  táctiles con estado animado y feedback físico. Cubre Animatable,
  pointerInput, VelocityTracker, swipe-to-dismiss, interrupciones y
  accesibilidad en la interacción.
---

# IX en Jetpack Compose: Gestos, Animación y Feedback de Interacción

Esta skill define cómo debe comportarse la UI ante la entrada del usuario en Kotlin/Compose. Mientras `compose-ui` define la apariencia y `compose-ux` define el flujo, **`compose-ix` define la física, el timing y la respuesta directa al toque**.

## 1. Principios de interacción en Compose

1. **La interacción del usuario tiene prioridad absoluta sobre cualquier animación en curso.** Cuando comienza un evento táctil, la animación debe detenerse o redirigirse de inmediato.
2. **La UI debe seguir al dedo.** Durante un gesto de arrastre, el elemento se mueve con el puntero en tiempo real; no esperes a que el gesto termine para actualizar la posición.
3. **La animación de asentamiento debe ser física, no lineal.** Usa `Animatable` con `animateTo` o `animateDecay` para que el elemento se detenga de forma natural según la velocidad del gesto.
4. **Todo gesto debe tener un estado de cancelación.** Si el usuario suelta antes de cruzar el umbral, el elemento vuelve a su posición original con una animación de retorno[reference:36].
5. **El feedback debe ser multimodal cuando aporte claridad:** visual (movimiento, cambio de color), háptico (vibración sutil en umbrales) y semántico (anuncio para lectores de pantalla tras una acción completada).

## 2. Herramientas fundamentales de IX en Compose

### 2.1 `Animatable` para gestos

`Animatable` es la API de más bajo nivel para valores que deben ser controlados tanto por animación como por entrada táctil. Características clave:

- `snapTo(value)` actualiza el valor instantáneamente durante un drag, sin animación.
- `stop()` interrumpe cualquier animación en curso cuando llega un nuevo toque.
- `animateTo(target)` anima al valor objetivo manteniendo la velocidad si la animación previa fue interrumpida por un toque.

**Importación correcta:**

```kotlin
import androidx.compose.animation.core.Animatable
// NO: androidx.compose.animation.Animatable
2.2 pointerInput y awaitPointerEventScope
Usa Modifier.pointerInput(Unit) { ... } para acceder a eventos de puntero de bajo nivel. awaitPointerEventScope es una función suspendida que permite esperar eventos (awaitFirstDown, horizontalDrag, etc.) dentro de un bucle de corrutina.

Estructura base para un gesto de arrastre:

kotlin
val offsetX = remember { Animatable(0f) }

Modifier.pointerInput(Unit) {
    coroutineScope {
        while (true) {
            // 1. Detener animación en curso al recibir toque
            val pointerId = awaitPointerEventScope { awaitFirstDown().id }
            offsetX.stop()

            // 2. Preparar tracker de velocidad
            val velocityTracker = VelocityTracker()

            // 3. Seguir el dedo
            awaitPointerEventScope {
                horizontalDrag(pointerId) { change ->
                    launch {
                        offsetX.snapTo(offsetX.value + change.positionChange().x)
                    }
                    velocityTracker.addPosition(change.uptimeMillis, change.position)
                }
            }

            // 4. Al soltar: decidir si vuelve o se descarta según umbral/velocidad
            val velocity = velocityTracker.calculateVelocity().x
            // lógica de umbral + animateTo / animateDecay
        }
    }
}
Este patrón es la base de swipeToDismiss y de cualquier gesto de arrastre con asentamiento físico.

2.3 VelocityTracker
Registra la posición del puntero a lo largo del tiempo y calcula la velocidad al soltar. La velocidad resultante se pasa directamente a animateDecay para una animación de “fling” natural.

kotlin
val velocityTracker = VelocityTracker()
// ... durante horizontalDrag:
velocityTracker.addPosition(change.uptimeMillis, change.position)
// ... al soltar:
val velocity = velocityTracker.calculateVelocity().x
3. Patrón canónico: Swipe-to-dismiss
El gesto de deslizar para descartar debe cumplir:

Seguimiento en tiempo real: el elemento se desplaza horizontalmente con el dedo mediante snapTo.

Umbral de descarte: si el desplazamiento supera un porcentaje del ancho (o la velocidad supera un umbral), se anima fuera de pantalla y se invoca onDismissed.

Retorno elástico: si no se cruza el umbral, animateTo(0f) devuelve el elemento a su posición con una animación de resorte o animateDecay según la velocidad residual.

Interrupción limpia: un nuevo toque durante el retorno detiene la animación y permite volver a arrastrar.

No uses el SwipeToDismiss clásico si necesitas control total del umbral o de la animación de retorno; implementa el modifier con Animatable + pointerInput como se muestra arriba.

4. Animaciones reactivas sin gestos
No toda animación es de gesto, pero toda animación debe respetar el principio de no bloquear la interacción:

Usa animate*AsState para transiciones de estado simples (color, tamaño, alpha). Son declarativas y se cancelan/reinician automáticamente cuando el estado cambia.

Usa AnimatedVisibility para aparición/desaparición de contenido secundario (ej. un panel de filtros). Prefiere fadeIn + expandVertically sobre animaciones puramente decorativas.

Para listas, usa animateItemPlacement() (o el equivalente actual de LazyItemScope) para que los ítems se reubiquen suavemente cuando cambie el orden o se elimine un elemento.

Regla de duración: las micro-interacciones (ripple, cambio de estado de botón) deben durar entre 100 y 200 ms; las transiciones de pantalla completa, entre 300 y 500 ms. Evita animaciones de más de 500 ms en flujos frecuentes.

5. Feedback físico y háptico
Compose no incluye una API de hápticos de alto nivel universal, pero puedes usar LocalHapticFeedback:

kotlin
val haptic = LocalHapticFeedback.current
// En el punto de confirmación del gesto:
haptic.performHapticFeedback(HapticFeedbackType.LongPress)
Reserva los hápticos para confirmaciones de umbral (ej. al cruzar el punto de descarte, al completar un long-press, al llegar al inicio de una lista). No los uses en cada toque; pierden significado.

6. Accesibilidad en la interacción
Los gestos personalizados deben tener una alternativa accesible. Si implementas swipe-to-dismiss, proporciona también una acción explícita (botón “Eliminar”) en el menú contextual o en la UI del ítem. Un usuario que no puede realizar el gesto debe poder completar la misma tarea.

Anuncia el resultado de la acción. Tras un swipe-to-dismiss exitoso, usa semantics { liveRegion = LiveRegionMode.Polite } en un texto de confirmación para que el lector de pantalla anuncie el cambio.

No dependas solo del color o el movimiento para comunicar el resultado de una interacción. Combínalo con un cambio de texto, un icono o un snackbar.

Prueba los gestos con TalkBack activado para verificar que los elementos siguen siendo enfocables y que las acciones de gesto tienen equivalentes semánticos.

7. Checklist de IX
□ ¿La animación se detiene o redirige al recibir un nuevo toque?
□ ¿La UI sigue al dedo en tiempo real durante el arrastre (snapTo)?
□ ¿El asentamiento usa animateTo o animateDecay con la velocidad calculada por VelocityTracker?
□ ¿Existe un estado de retorno si no se cruza el umbral del gesto?
□ ¿El gesto personalizado tiene una alternativa accesible (botón o acción de menú)?
□ ¿Se usa LocalHapticFeedback solo en puntos de confirmación relevantes?
□ ¿Las animaciones de micro-interacción respetan la duración recomendada (100–500 ms)?
□ ¿El resultado de la interacción se anuncia o se refleja en un cambio de UI más allá del movimiento?
text

---