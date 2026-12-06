# Errata, decisiones de fusión y fuentes

> Archivo de referencia de la skill **product-craft**. Léelo cuando la tarea lo requiera (ver router en `SKILL.md`). Los principios universales, valores unificados y equivalencias están en `SKILL.md` (Parte 1).
> (Antes: Apéndices A y B de la super-skill.)

# A. Errata y decisiones de fusión

**Limpieza de formato (en los documentos de origen)**
- `compose-ux`, `swiftui-ux`, `webui-ix`, `webui-ux` llegaban con un bloque
  extra `---` + título y la envoltura ```` ```markdown ````, lo que rompía el
  *frontmatter*; se eliminó.
- Marcadores de cita residuales tipo `[reference:N]` eliminados.
- Bloques de código sin cierre/etiquetas sueltas (`kotlin`, `swift`, `css`,
  `text`) reconstruidos; el último ítem de checklist de `webui-ix` estaba
  truncado y se completó (foco tras *swap*).

**Correcciones/ajustes de contenido (verifica los marcados ⚠)**
1. **Área táctil iOS:** `swiftui-ui` decía "48×48 pt recomendado en iOS 17+";
   no es cifra de la HIG → se usa **44×44 pt**. (48 dp pertenece a Material.)
2. ⚠ **`animateItemPlacement()`** (Compose) aparece deprecado en versiones
   recientes → `Modifier.animateItem()`; verifica tu versión.
3. ⚠ **`.blurReplace`**: el original decía "iOS 18+"; verifica la versión
   mínima en la documentación de Apple.
4. ⚠ **`ramplint` / `insight-ui`** (Django): citados en el original; no se
   verificó su existencia/mantenimiento.
5. ⚠ **Nuxt UI `color-success`**: el token exacto depende de la versión.
6. **Conflictos del IPV:** el original ("el servidor gana si el `device_id` no
   ha sincronizado") era ambiguo; se sustituyó por la regla de **eventos
   inmutables + idempotencia + política explícita de stock negativo y conteos**.
7. **Duraciones unificadas:** micro 100–200 ms; contenido 200–300 ms; pantalla
   300–500 ms (móvil) / < 300 ms (web).
8. ⚠ **PCI DSS:** comprueba la versión vigente y el alcance con tu procesador.
9. **Patrón swipe-to-dismiss de Compose:** reescrito según el patrón de la
   documentación oficial (el original anidaba `awaitPointerEventScope` sin
   `consume()`/límites).

**Decisiones**
- Rust/Go: se añadieron módulos nuevos (UI, UX, IX, idioms, tooling, IPV) a
  partir de documentación y guías de la comunidad; **los frameworks de GUI en
  ambos lenguajes evolucionan rápido** → confirma versión, licencia (p. ej.
  Slint), soporte de accesibilidad e IME antes de elegir.
- Las cifras de las demos (blur 30 px, tracking −6 px, +11 px de ajuste óptico,
  76 px de titular…) son **valores de partida**, no constantes.

# B. Fuentes

- **Documentos aportados:** compose-ui/ux/ix, swiftui-ui/ux/ix, webui-ui/ux/ix,
  ipv-pos-inventory, unslop, design-system.md y Notificacion.md.
- **Plataformas:** Material Design 3 / Material Components Android (Snackbar,
  Toast); Apple HIG y ActivityKit (Live Activities); WCAG 2.2 (W3C).
- **Rust:** Rust API Guidelines; guías de la comunidad (thiserror/anyhow,
  clippy, rustfmt, cargo-machete/udeps/deny); *Are we GUI yet?*; comparativas de
  Dioxus/egui/iced/Slint; análisis de Linebender sobre GUIs en Rust y
  AccessKit; ejemplos de dinero con `i64` + `rust_decimal`.
- **Go:** convenciones (gofmt/goimports, vet, staticcheck, golangci-lint,
  `%w`, `context`, goroutines, `slog`); "The 10x commandments of highly
  effective Go" (JetBrains); documentación de Wails; panorama de GUIs en Go
  (Fyne, Gio, Wails); `sqlc` y `shopspring/decimal`.
- **Notificaciones:** repositorio y notas de versión de Cloudlet; sistemas de
  diseño (toast: duración, ARIA) y guías de accesibilidad.

