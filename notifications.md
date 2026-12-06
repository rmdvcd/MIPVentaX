# Notificaciones in-app (toast · snackbar · "isla")

> Archivo de referencia de la skill **product-craft**. Léelo cuando la tarea lo requiera (ver router en `SKILL.md`). Los principios universales, valores unificados y equivalencias están en `SKILL.md` (Parte 1).
> (Antes: Parte 7 de la super-skill.)

Origen: demostración de **Cloudlet** (toasts React estilo Dynamic Island,
`@cloudlet/toast`) + buenas prácticas de sistemas de diseño y WCAG. **La demo
es web; los principios son universales, la implementación cambia por
plataforma.**

## 7.1 Principios de diseño (universales)
1. **Un solo objeto que muta:** píldora → tarjeta (misma forma que crece), con
   origen y destino; no aparece de golpe.
2. **Springs interrumpibles** (sin rebote por defecto; `bounce` 0–0.2) y
   respuesta al toque en 0 ms.
3. **Reposo mínimo, detalle bajo demanda** (descripción, acciones y formularios
   solo al abrir).
4. **Pila = una píldora + insignia contadora + paginador "1 de N"**; ráfagas
   agrupadas ("×5"); "Borrar todo" **en dos pasos** (armar → confirmar).
5. **Urgencia = permanencia:** éxito/info se retiran solos (~5–6 s);
   error/aviso/carga **permanecen** hasta que el usuario actúa.
6. **Acción junto al mensaje** (máx. 1, con verbo: Deshacer/Reintentar).
7. **Ciclo de vida de una promesa en un solo toast:** *loading → éxito/error →
   (Reintentar)*.
8. **Políticas de atención:** `auto` / `open` (se abre sola) / `stack`
   (se acumula en silencio) según importancia.
9. **Contexto:** posición arriba/abajo, RTL, tema claro/oscuro, dispositivos
   plegables/tableta; icono + texto + color (no solo color).

## 7.2 Reglas de UX
| Urgencia | Componente | Duración | ¿Bloquea? |
|---|---|---|---|
| Crítica | Modal / diálogo | hasta actuar | sí |
| Importante | Banner persistente | hasta cerrar | no |
| Estándar | **Toast / Snackbar** | ~3–7 s (≈ 5 s) | no |

- Solo como **respuesta a una acción** o para ofrecer **deshacer**.
- **Nunca** para errores críticos, ni como **única** señal de una acción
  destructiva (deja también estado visible en la UI).
- Texto corto y humano; verbos explícitos; duración suficiente para leerlo
  (más larga si hay acción); **pausa al hover y al foco**; posición constante;
  historial/centro de notificaciones para lo importante.

## 7.3 Accesibilidad
- **Web:** región `role="region" aria-label="Notificaciones"`; cada toast
  `role="status"` (éxito/info, `aria-live="polite"`) o `role="alert"`
  (error/aviso, `assertive`); región viva **montada antes** de insertar;
  tiempo ajustable (WCAG 2.2.1: pausa/cierre); teclado (Tab a acciones, Esc,
  sin trampa de foco); `prefers-reduced-motion`; contraste ≥ 4.5:1; objetivos
  ≥ 24 px (idealmente 44).
- **Android:** probar con TalkBack; respeta el tiempo recomendado del sistema
  (`AccessibilityManager.getRecommendedTimeoutMillis`).
- **iOS:** anuncio a VoiceOver (`AccessibilityNotification.Announcement` en
  SwiftUI; `UIAccessibility.post(.announcement)` en UIKit); Reduce Motion.
```html
<section role="region" aria-label="Notificaciones" class="toaster">
  <div role="status" aria-live="polite" aria-atomic="true" class="toast">
    <span aria-hidden="true">✓</span> Foto movida al archivo
    <button type="button">Deshacer</button>
    <button type="button" aria-label="Cerrar notificación">×</button>
  </div>
</section>
```

## 7.4 Matriz por plataforma
| | **Web** | **Android** | **iOS** | **Desktop** |
|---|---|---|---|---|
| Componente | toast propio/librería (Cloudlet, Sonner…) | **Snackbar (Material)** preferido sobre `Toast` | **overlay propio** bajo la safe area | toast in-app **+ notificación del sistema** |
| "Isla" | posible (estilo propio) | solo estilo visual | **Dynamic Island real = Live Activities** (eventos con inicio y fin; sin anuncios ni datos sensibles) | estilo propio |
| Apilado | propio | **un Snackbar a la vez** → cola propia | propio | in-app propio; el SO agrupa las suyas |
| Posición | arriba/abajo-centro | abajo, sobre la nav inferior | bajo la safe area (no invadir isla/notch) | **abajo-centro** (evita esquinas del SO) |
| Cerrar | × y Esc | deslizar | deslizar, × | Esc, ×; hover pausa |

- `Toast` de Android: desde Android 11 las **vistas personalizadas** están
  restringidas; usa Snackbar. Un Snackbar admite acción, cierre por deslizar
  y, opcionalmente, botón de cierre.
- iOS no ofrece un componente "toast" estándar: el feedback in-app es una vista
  propia. La **Dynamic Island no es un lienzo libre**: solo vía Live Activities
  y no todos los iPhone la tienen.
- Desktop: **dos capas**. App en segundo plano → **notificación del sistema**
  (permiso; en macOS app firmada); feedback inmediato → toast in-app. En Rust:
  `notify-rust`/plugin de Tauri; en Go: API de notificaciones de Wails u otras
  librerías.

**Regla de decisión:**
```
¿App en primer plano y es feedback de una acción?
 ├─ sí → toast in-app (web/desktop) · Snackbar (Android) · overlay (iOS)
 └─ no → notificación del SISTEMA (con permiso)
¿Evento con inicio y fin que el usuario quiere seguir (iOS)? → Live Activity
¿Es crítico o bloquea? → modal / banner persistente, no toast
```

## 7.5 Esqueletos
**Android (Compose M3)**
```kotlin
val snackbarHostState = remember { SnackbarHostState() }
val scope = rememberCoroutineScope()
Scaffold(snackbarHost = { SnackbarHost(snackbarHostState) }) { padding ->
    Button(onClick = {
        scope.launch {
            val r = snackbarHostState.showSnackbar(
                message = "Foto movida al archivo", actionLabel = "Deshacer",
                withDismissAction = true, duration = SnackbarDuration.Short)
            if (r == SnackbarResult.ActionPerformed) undoMove()
        }
    }) { Text("Archivar") }
}
```
**iOS (SwiftUI, overlay propio; anuncio en iOS 17+)**
```swift
struct Toast: Identifiable, Equatable { let id = UUID(); var title: String }

struct ToastHost: ViewModifier {
    @Binding var toast: Toast?
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    func body(content: Content) -> some View {
        content
            .overlay(alignment: .top) {
                if let toast {
                    Text(toast.title)
                        .padding(.horizontal, 16).padding(.vertical, 10)
                        .background(.ultraThinMaterial, in: Capsule())
                        .padding(.top, 8)
                        .transition(reduceMotion ? .opacity : .move(edge: .top).combined(with: .opacity))
                        .onAppear { AccessibilityNotification.Announcement(toast.title).post() }
                        .task(id: toast.id) {
                            try? await Task.sleep(for: .seconds(5))
                            if self.toast?.id == toast.id { self.toast = nil }
                        }
                }
            }
            .animation(reduceMotion ? nil : .spring(response: 0.4, dampingFraction: 0.8), value: toast)
    }
}
extension View { func toast(_ t: Binding<Toast?>) -> some View { modifier(ToastHost(toast: t)) } }
```
**Web (React + Motion, esqueleto):** store simple (`useSyncExternalStore`),
`<MotionConfig reducedMotion="user">`, `motion.div layout` con
`transition={{ type: "spring", stiffness: 420, damping: 32 }}`, `AnimatePresence`,
temporizador que **pausa** en hover/foco y conserva el tiempo restante. Para
promesas, un único toast que cambia de estado. Antes de construirlo, evalúa
**Cloudlet, Sonner o react-hot-toast** (verifica su API en su documentación).

**Multiplataforma (RN, Flutter, KMP, Electron, Tauri):** interfaz común
`notify({kind,title,description,action,persistent})` + **un adaptador por
plataforma**; los tokens (color, radio, tiempos, spring) se definen una vez.

## 7.6 Anti-patrones
Toast para errores críticos · 2 s sin pausa · "OK"/"Haz clic aquí" · 5 toasts
apilados · tres toasts para una operación · solo color rojo/verde · aparece de
golpe · animación que bloquea la siguiente · toast como única prueba de un
borrado · cambiar de esquina por pantalla · copiar el toast web a
Android/iOS sin adaptar · usar la Dynamic Island para promociones.

---
