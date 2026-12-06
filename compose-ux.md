---

# `compose-ux.md`

```markdown
---
name: compose-ux
description: >-
  Guía de experiencia de usuario para aplicaciones Kotlin/Compose. Úsala al
  diseñar flujos, jerarquía de navegación, patrones de interacción con
  componentes Material 3, manejo de estados de carga/error y accesibilidad
  semántica. Enfocada en claridad, consistencia y reducción de fricción.
---

# UX en Aplicaciones Kotlin: Flujos, Patrones y Accesibilidad

Esta skill define las decisiones de experiencia de usuario que un agente de IA debe respetar al construir pantallas y flujos en Kotlin/Compose. No reemplaza a la skill de UI: mientras `compose-ui` cubre cómo se ve y se compone, `compose-ux` cubre **qué se muestra, en qué orden y con qué consecuencias**.

## 1. Principios rectores de UX para Android/Compose

1. **Claridad antes que densidad:** cada pantalla debe tener una acción primaria evidente. Si hay más de 2–3 acciones de igual peso visual, la jerarquía está mal definida.
2. **Consistencia con Material 3:** el usuario ya conoce los patrones de `TopAppBar`, `NavigationBar`, `FloatingActionButton` y `ModalBottomSheet`. No inventes interacciones para funciones que ya tienen un patrón canónico[reference:20].
3. **Feedback inmediato:** toda acción del usuario debe producir una respuesta visible en menos de 100 ms (visual o háptica). Las operaciones asíncronas necesitan estados de carga explícitos[reference:21].
4. **Reversibilidad:** las acciones destructivas o costosas deben poder deshacerse (Snackbar con “Undo”) o requerir confirmación (diálogo)[reference:22][reference:23].
5. **Optimistic UI con recuperación:** refleja el resultado de la acción de inmediato, pero si el servidor la rechaza, revierte el estado y muestra un error claro, accionable y sin borrar la entrada del usuario[reference:24].

## 2. Jerarquía de navegación y estructura de pantalla

- Usa **una sola Activity** y navega con Navigation Compose (o la solución de navegación del proyecto). Cada destino debe ser un composable de pantalla con su propio `ViewModel`.
- La pantalla raíz de cada sección debe tener un `TopAppBar` que comunique el título y, cuando corresponda, la acción de retroceso con `contentDescription = "Back"`[reference:25].
- Las acciones globales (ej. “Crear”, “Buscar”) van en la App Bar; la acción **principal y creativa** va en el FAB. No dupliques la misma acción en ambos lugares.
- Usa `NavigationBar` para 3–5 destinos de primer nivel. Si hay más, agrupa en un “More” o replantea la arquitectura de información.

## 3. Patrones de componente con impacto UX

### 3.1 Bottom sheets para contexto secundario

Usa `ModalBottomSheet` para detalles, filtros o acciones contextuales que **no deben interrumpir** el flujo principal. Reglas:

- Siempre incluye un **drag handle visible** para que el usuario descubra que puede arrastrar[reference:26].
- El contenido debe ser scrollable si puede exceder el alto visible[reference:27].
- No uses un bottom sheet para una decisión crítica; para eso, usa un diálogo.

### 3.2 Diálogos solo para decisiones críticas

Un diálogo interrumpe el flujo. Úsalo únicamente cuando la decisión no pueda posponerse (ej. “Descartar borrador”, “Eliminar cuenta”). El título debe ser una pregunta o afirmación concisa; el cuerpo, el contexto necesario para decidir. Confirmación con `TextButton`, descarte a la izquierda[reference:28].

### 3.3 Snackbars para feedback no crítico

Los snackbars auto-descartan y no deben contener información que el usuario necesite conservar. Úsalos para confirmar acciones menores o para ofrecer “Undo”. No los uses para errores que requieran acción del usuario; para eso, usa un estado de error inline o un diálogo[reference:29].

### 3.4 Chips y filtros

- `FilterChip` para alternar filtros activos/inactivos.
- `AssistChip` para sugerencias inteligentes o acciones rápidas contextuales.
- No uses chips como botones de acción primaria; para eso existe `Button` o `FilledTonalButton`[reference:30].

## 4. Estados de carga, vacío y error

Cada pantalla que dependa de datos remotos debe contemplar y diseñar explícitamente:

| Estado | Qué mostrar |
|---|---|
| **Cargando** | Indicador de progreso (lineal o circular) y, si es posible, un skeleton de la estructura. No bloquees toda la UI si solo carga una sección. |
| **Vacío** | Mensaje claro que explique por qué no hay contenido y una acción para resolverlo (ej. “Añadir primer elemento”). |
| **Error** | Mensaje en lenguaje humano, causa probable y acción de reintento. Nunca muestres stack traces ni códigos HTTP crudos. |
| **Éxito parcial** | Si algunas secciones cargaron y otras no, muestra las que sí y un aviso no bloqueante para las fallidas. |

Evita usar un diálogo para un error de carga recuperable; prefiere un componente inline con acción de reintento.

## 5. Accesibilidad semántica (UX no visual)

La accesibilidad no es solo UI: es parte de la experiencia. En Compose, la semántica es el contrato entre tu UI y las tecnologías de asistencia.

- **Todo elemento interactivo no textual debe tener `contentDescription`.** Si un icono tiene un `Text` visible al lado, puedes usar `null` en el icono para evitar anuncios duplicados; si es icono solo, `contentDescription` es obligatorio[reference:31].
- Para imágenes decorativas, usa `contentDescription = null` para que el lector de pantalla las ignore.
- Agrupa semántica cuando varios elementos formen una sola unidad lógica: usa `Modifier.semantics(mergeDescendants = true) { }` en contenedores de tarjetas o filas clicables.
- Define **encabezados semánticos** con `Modifier.semantics { heading() }` en títulos de sección para que el usuario pueda navegar por encabezados.
- Prueba la accesibilidad automáticamente: añade la dependencia `ui-test-junit4-accessibility` y llama a `enableAccessibilityChecks()` en tu `AndroidComposeTestRule`[reference:32].

## 6. Textos y microcopy

- Usa **voz activa** y verbos de acción en botones: “Guardar cambios”, no “Aceptar”.
- Los títulos de diálogo deben describir la decisión, no la acción técnica: “¿Descartar borrador?” en lugar de “Confirmación”.
- Los mensajes de error deben decir **qué pasó, por qué y qué puede hacer el usuario**. Ejemplo: “No pudimos conectar. Revisa tu conexión e inténtalo de nuevo.”
- Evita jargon técnico en la UI orientada al usuario final (nada de “Error 500”, “NullPointerException”, etc.).

## 7. Checklist de UX

- [ ] ¿Cada pantalla tiene una acción primaria clara y no compite con más de 2 acciones secundarias?
- [ ] ¿Se usan los patrones canónicos de MD3 para App Bar, FAB, bottom sheets, diálogos y snackbars?
- [ ] ¿Los estados de carga, vacío y error están diseñados y no solo implícitos?
- [ ] ¿Las acciones destructivas tienen confirmación o “Undo”?
- [ ] ¿Los elementos interactivos no textuales tienen `contentDescription`?
- [ ] ¿Los textos de UI usan voz activa y lenguaje no técnico?
- [ ] ¿La accesibilidad está cubierta por pruebas (`enableAccessibilityChecks`)?