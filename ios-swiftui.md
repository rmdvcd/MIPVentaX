# iOS: SwiftUI (HIG)

> Archivo de referencia de la skill **product-craft**. Léelo cuando la tarea lo requiera (ver router en `SKILL.md`). Los principios universales, valores unificados y equivalencias están en `SKILL.md` (Parte 1).
> (Antes: Parte 3 de la super-skill.)

## 3.1 UI

**Composición y propiedad de estado.** Vistas pequeñas y componibles.
| Escenario | Patrón |
|---|---|
| Estado local de UI propiedad de la vista | `@State` |
| El hijo muta un valor del padre | `@Binding` |
| Modelo de referencia propiedad de la raíz (iOS 17+) | `@State` con tipo `@Observable` |
| El hijo lee/muta un `@Observable` inyectado | propiedad almacenada explícita |
| Servicio/config compartida | `@Environment(Type.self)` |
| iOS 16 o anterior | `@StateObject` en raíz, `@ObservedObject` al inyectar |
- **Evita view models innecesarios**: con `@Observable` la vista consume el
  modelo; introduce capa de presentación solo si hay transformación o efectos
  complejos.
- Hojas modales: `.sheet(item:)` mejor que `.sheet(isPresented:)` cuando
  representan un modelo; la hoja gestiona sus acciones y llama a `dismiss()`.

**Modificadores.** Estilos y apariencia encapsulados en la propia vista; crea
`ViewModifier` para estilos reutilizables. **El orden altera el resultado**
(`.padding().background()` ≠ `.background().padding()`).

**Navegación.** `TabView` (3–5 secciones; en iPad/Mac `.sidebarAdaptable`,
iPadOS 18+); `NavigationStack` (no `NavigationView`, obsoleto). La toolbar con
ítems **elegidos deliberadamente**; acciones secundarias en menú "Más" (el
sistema añade desbordamiento en iPadOS/macOS; no lo añadas a mano).

**Layout adaptativo y toque.**
```swift
@Environment(\.horizontalSizeClass) private var sizeClass
private var columns: [GridItem] {
    sizeClass == .regular
        ? [GridItem(.flexible()), GridItem(.flexible()), GridItem(.flexible())]
        : [GridItem(.flexible())]
}
```
No uses `UIScreen.main.bounds`. **Escala 4 pt:** 4·8·12·16·20·24·32·40·48
(tokens `xxSmall…xxxLarge`). **Área táctil ≥ 44×44 pt:** si el icono es menor,
amplía con `.contentShape(Rectangle())` y padding, no agrandes el icono.

**Theming.** Colores semánticos del sistema (`.primary`, `.secondary`,
`.background`, `.tint`) o Asset Catalog con variantes Light/Dark; **estilos de
fuente del sistema** (`.largeTitle … .caption`) para Dynamic Type; evita
`.font(.system(size:))` salvo necesidad (acota con `.dynamicTypeSize`). Imágenes
decorativas: `Image(decorative:)`/`.accessibilityHidden(true)`.

**Previews.** `#Preview` por vista pública, datos dummy y variantes de tamaño.

## 3.2 UX (principios HIG)

1. **Claridad antes que densidad**; acción primaria evidente.
2. **Feedback claro** en toda acción (visible, audible o háptico).
3. **Minimiza la modalidad**: modales solo si es crítico captar atención, hay
   una tarea que completar/abandonar o guardar es esencial.
4. **Prefiere "Undo" sobre diálogos de confirmación.**
5. **Consistencia de plataforma**: `TabView`, `NavigationStack`,
   `ContentUnavailableView`, alerts del sistema.

- Título significativo en cada destino; el botón de retroceso lo da el sistema.
  Acciones globales en la toolbar; no dupliques la acción principal.
- **Cuatro estados** con un `enum`/`Loadable`, no `if let` solo del éxito:
| Estado | SwiftUI |
|---|---|
| Cargando | `ProgressView("Cargando…")` o `.redacted(reason: .placeholder)` |
| Vacío | `ContentUnavailableView` + icono SF + causa + **acción** |
| Error | `ContentUnavailableView` con advertencia, causa legible y **reintento** (no `error.localizedDescription` crudo) |
| Éxito parcial | muestra lo cargado + aviso no bloqueante |
- **Botón de mutación:** se **deshabilita** mientras corre y muestra
  `ProgressView` inline (evita dobles toques).
- **Confirmación:** acciones menores → toast/snackbar con "Undo"; `.alert` solo
  para lo que no puede posponerse (botón `destructive` si lo es, cancelación a
  la izquierda); acciones de una sola vez → cambio de estado visible/éxito, no
  alert vacío.
- **Accesibilidad:** `.accessibilityLabel` en todo interactivo no textual
  (`Label(...).labelStyle(.iconOnly)`); `.accessibilityValue` para valores
  dinámicos (etiqueta estable `"Cart"` + valor `"3 items"`);
  `.accessibilityElement(children: .combine)` para unidades lógicas;
  `.accessibilityHint` solo si la acción no es evidente; **Dynamic Type** sin
  `.frame(height:)` fijos en textos; prueba con tamaños de accesibilidad.
- **Microcopy:** voz activa; "¿Descartar borrador?" no "Confirmación"; errores
  sin "Error 500"/`nil`/`URLSession error`.

## 3.3 IX

**Principios.** La entrada manda sobre la animación; la vista sigue al dedo
(`value.translation` en `.onChanged`); asentamiento físico (`.spring`,
`.interactiveSpring`); estado de cancelación; feedback multimodal (visual,
háptico en el pico del impacto, semántico para VoiceOver).

**Patrón canónico: gesto + spring.**
```swift
struct DraggableCard: View {
    @State private var offset: CGSize = .zero
    @State private var isDragging = false

    var body: some View {
        CardView()
            .offset(offset)
            .gesture(
                DragGesture()
                    .onChanged { value in
                        offset = value.translation
                        isDragging = true
                    }
                    .onEnded { value in
                        let threshold: CGFloat = 150
                        let velocity = value.predictedEndTranslation
                        if abs(value.translation.width) > threshold || abs(velocity.width) > 500 {
                            withAnimation(.spring(duration: 0.3, bounce: 0.0)) {
                                offset = CGSize(width: velocity.width > 0 ? 500 : -500,
                                                height: value.translation.height)
                            }
                        } else {
                            withAnimation(.spring(duration: 0.5, bounce: 0.2)) { offset = .zero }
                        }
                        isDragging = false
                    }
            )
            .animation(.interactiveSpring, value: isDragging)
    }
}
```
Durante el gesto, `.interactiveSpring` (seguimiento suave y redirigible); al
soltar, `.spring` heredando la velocidad. **No** `linear`/`easeInOut` en gestos.

**`@GestureState` vs `@State`.** `@GestureState` para valores transitorios que
se resetean solos (`.updating($dragOffset)`); **no sirve** si necesitas
animación de retorno al soltar (usa `@State` + `onEnded`).

**Composición de gestos.** `.simultaneously(with:)` (arrastrar y rotar),
`.sequenced(before:)` (long press → drag), `.exclusively(before:)`. Para toques
simples usa **`Button`**, no `TapGesture` (rol, feedback y accesibilidad).

**Animaciones sin gesto.** `.animation(_:value:)`/`withAnimation`; **no**
`.animation(_:)` sin `value`. Listas: `.animation(.default, value: items)` con
`Identifiable`. Contenido secundario: `.opacity` o `.blurReplace` (el documento
original indicaba iOS 18+; verifica la versión mínima). Duraciones: micro
100–200 ms, pantalla 300–500 ms.

**Háptico.** `.sensoryFeedback(.selection, trigger: isFavorite)` (iOS 17+)
solo en eventos significativos y en el pico perceptual del impacto.

**Accesibilidad.** Todo gesto personalizado tiene alternativa (botón, menú,
`.accessibilityAction`); long-press/doble toque → acciones de accesibilidad;
sliders/steppers propios con `.accessibilityAdjustableAction`:
```swift
.accessibilityAdjustableAction { direction in
    switch direction {
    case .increment: value = min(value + 1, maxValue)
    case .decrement: value = max(value - 1, minValue)
    @unknown default: break
    }
}
```

---
