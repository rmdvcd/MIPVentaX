# Estructura de la App Móvil — MIPVentaX (alineada con Shalev)

## 1. 5 Secciones Principales (Bottom Navigation + Deslizamiento)
1. **Inicio / Resumen:** KPIs de ventas, ganancia bruta y gráficos (`Charts.kt` en Android, equivalente en iOS/Desktop).
2. **Ventas (POS):** catálogo rápido, carrito con barra inferior persistente para agregar artículos y confirmación antes de descartar una venta con líneas.
3. **Turno y Caja:** apertura con fondo inicial en CUP, movimientos de caja, aviso persistente de turno (`avisoTurnoResumen`) y cierre con arqueo de billetes.
4. **Inventario / Gestión:** productos, insumos, recetas, FEFO contable (`asignar_salida_fefo`), clientes, deudas y multi-local.
5. **Ajustes / Perfil:** licencia GL v1, respaldo cifrado `.mipventax` (`SEC-09`), sincronización LAN, biometría opcional (`biometriaActiva`), onboarding y ayuda (`PantallaAyuda`).

## 2. Recursos reutilizados de Shalev
- **Iconos (`android/app/src/main/res/mipmap-*`):** variantes `ic_launcher`, `ic_launcher_round`, `ic_launcher_foreground`, `ic_launcher_monochrome` y `mipmap-anydpi-v26`.
- **Gráficos (`Charts.kt` + `ChartMathTest.kt`):** componentes Canvas interactivos con validación matemática.
- **Seed (`tools/seed_demo/`):** scripts de generación/verificación de fotos y datos demo.
