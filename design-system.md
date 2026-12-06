# MIPVentaX — Sistema de Diseño (`design-system.md`)

> Referencia normativa de apariencia, tokens y micro-UX (`ARQ-10`, `UI-13`, `UI-14`, `SKILL.md` §1.5, `ipv-pos.md` §8.4).
> **Antes de crear o modificar UI, lee este archivo y usa los tokens generados desde `shared/design/tokens.json`.**
> No definas colores, tamaños ni espacios literales en Kotlin, Swift ni CSS.

## 1. Principio visual: *Claridad de mostrador*

MIPVentaX es un punto de venta e inventario (IPV/POS) offline-first para negocios en Cuba. La interfaz prioriza **velocidad, precisión y contraste** bajo luz solar fuerte (tema claro) y turnos nocturnos sin deslumbramiento (tema oscuro):

- **Un protagonista por pantalla:** en Inicio, el resumen de caja/turno; en Venta, el total del carrito y el botón **Cobrar**; en Turno, el arqueo.
- **Un solo acento de marca:** verde esmeralda profundo (`#0F6E5C` claro / `#4DD0B4` oscuro). Sin degradados decorativos ni múltiples acentos compitiendo.
- **El color nunca es el único indicador:** todo estado (éxito, advertencia, error, info, offline) combina icono + texto + color.
- **Sin negro ni blanco puros en base:** en oscuro el fondo lleva matiz (`#0D1513`) y la elevación se logra con **superficies más claras**, no sombras negras.
- **Dígitos tabulares obligatorios** (`tabular-nums` / `tnum`) en importes `CUP`, cantidades, stock, conteos de billetes, gráficos y relojes.
- **Un borde izquierdo común:** alineación a la izquierda en textos multilínea y formularios; etiquetas visibles y persistentes encima de cada campo (el *placeholder* es solo ejemplo de formato).

## 2. Fuente única de verdad y generación

```text
shared/design/tokens.json
  └─ python3 tools/generar_tokens.py
       ├─ generated/android/theme/MIPVentaXTheme.kt     (Jetpack Compose + Material 3)
       ├─ generated/ios/theme/MIPVentaXTheme.swift      (SwiftUI + colores semánticos)
       └─ generated/desktop/theme/tokens.css            (Variables CSS claro/oscuro)
```

El generador valida automáticamente el **contraste WCAG 2.2 AA** (≥ 4.5:1 texto normal, ≥ 3.0:1 UI/texto grande) en ambos temas. CI falla si algún archivo generado diverge de `tokens.json` (`--verificar`).

## 3. Paleta y roles de color

| Rol | Claro | Oscuro | Uso |
|---|---|---|---|
| `fondo` | `#F4F6F5` | `#0D1513` | Lienzo base de pantalla |
| `superficie` | `#FBFCFB` | `#14201D` | Tarjetas, paneles, barras |
| `superficieElevada` | `#FFFFFF` | `#1C2C28` | Elementos elevados, hojas modales |
| `superficieSutil` | `#E6ECE9` | `#233631` | Fondos secundarios, chips inactivos, filas alternas |
| `borde` | `#74827C` | `#678079` | Contornos de controles interactivos (≥ 3:1 WCAG AA) |
| `bordeSutil` | `#C9D3CE` | `#2D423C` | Divisores decorativos y separadores suaves |
| `bordeFoco` | `#0F6E5C` | `#4DD0B4` | Doble anillo de foco teclado/accesibilidad |
| `textoPrimario` | `#121A17` | `#E6EEEC` | Títulos, importes, cuerpo principal |
| `textoSecundario` | `#3D4C46` | `#AEC0BA` | Metadatos, etiquetas de apoyo |
| `textoApagado` | `#50605A` | `#8EA49C` | Ejemplos de formato, pies secundarios (≥ 4.5:1) |
| `acento` | `#0F6E5C` | `#4DD0B4` | Acción primaria única, estado activo |
| `acentoHover` | `#0B5648` | `#6ADDC5` | Hover/pressed sobre acento |
| `sobreAcento` | `#FBFCFB` | `#08241E` | Texto/icono encima de `acento` |
| `acentoContenedor` | `#D7F0E9` | `#133F36` | Fondo suave de selección/botón tonal |
| `sobreAcentoContenedor` | `#0A4A3E` | `#B8F2E4` | Texto sobre `acentoContenedor` |
| `exito` | `#146C43` | `#5ED19A` | Icono/texto de confirmación |
| `exitoFondo` | `#DCF4E7` | `#123526` | Banner/insignia de éxito |
| `advertencia` | `#8A4F00` | `#F0B44C` | Stock bajo, precio < costo (`DB-02`) |
| `advertenciaFondo` | `#FDF0D5` | `#38280D` | Banner de advertencia |
| `error` | `#B42318` | `#FF8A80` | Errores de negocio/validación, acción destructiva |
| `errorFondo` | `#FDE8E6` | `#3E1816` | Banner de error |
| `info` | `#0B5ED7` | `#74B9FF` | Sincronización e información neutra |
| `infoFondo` | `#E0ECFF` | `#122B4A` | Banner informativo |
| `offline` | `#7A4600` | `#E6AE4C` | Indicador persistente no bloqueante "Modo sin conexión" |
| `offlineFondo` | `#FBEBD0` | `#33240C` | Píldora de estado offline |

## 4. Tipografía

- **Familias:** fuente nativa del sistema en cada plataforma (Roboto en Android, SF Pro en iOS, pila sans-serif de sistema en Desktop) para legibilidad, velocidad offline y soporte de *Dynamic Type* / zoom 200 % (`UI-13`).
- **Escala:** `h1: 32`, `h2: 24`, `h3: 20`, `titulo: 18`, `cuerpo: 16`, `cuerpoPequeno: 14`, `etiqueta: 13`, `pie: 12` (sp/pt/px).
- **Importes protagonistas:** `montoHero: 36` (peso 700, tracking `-0.03em`, `tabular-nums`).
- **Tracking:** apretado en titulares grandes (`-0.03em` a `-0.015em`); neutro (`0em`) en cuerpo.

## 5. Espaciado y radios concéntricos

- **Escala de espacio (múltiplos de 4/8):** `4, 8, 12, 16, 20, 24, 32, 40, 48, 64`. Máximo 3 tamaños de *gap* por componente.
- **Radios:** `xs: 6`, `sm: 8`, `md: 12`, `lg: 16`, `xl: 24`, `pill: 9999`.
- **Regla concéntrica:** `radio_interno = radio_externo - padding` (ej. tarjeta `lg: 16` con padding `8` → botón interno `sm: 8`).

## 6. Objetivos táctiles y layout POS

- **Mínimo Android:** `48×48 dp` (Material 3 + `UI-13`).
- **Mínimo iOS:** `48×48 pt` (cumple `UI-13` ≥ 48 pt y supera el mínimo oficial de 44×44 pt de Apple HIG; ver `errata-sources.md` #1).
- **Mínimo Desktop táctil/ratón:** `44×44 px` (supera WCAG 2.2 AA 24×24 px).
- **Layout POS de Venta (`ipv-pos.md` §8.4):** split de 2 paneles en tablet/escritorio (`32 %` carrito/orden, `68 %` catálogo/búsqueda); tarjetas de producto ≥ `112 px`; navegación lateral fija (nunca menú hamburguesa en tablet/escritorio).

## 7. Movimiento, feedback y notificaciones (`notifications.md`)

- **Duraciones:** toque `0 ms`, micro-interacción `150 ms`, contenido `240 ms`, pantalla `320 ms` (nunca > 500 ms en flujos frecuentes).
- **Springs interrumpibles:** `duration: 0.35 s`, `bounce: 0.1` (`stiffness: 400`, `damping: 32`). La entrada del usuario manda siempre sobre la animación.
- **Reducir movimiento:** respetar ajuste del sistema (`prefers-reduced-motion`, `accessibilityReduceMotion`, escala de animación Android) sustituyendo traslaciones/springs por cambio directo o fundido suave.
- **Notificaciones in-app:**
  - Éxito/info: auto-cierre `5000 ms`, pausa en *hover*/foco, máx. 1 acción con verbo (*Deshacer*).
  - Error/advertencia/carga: **persistentes** hasta acción del usuario.
  - Adaptador por plataforma: `Snackbar` en Android, *overlay* bajo *safe area* en iOS, toast abajo-centro + notificación del SO en Desktop.
