# Pruebas en Dispositivo Real — MIPVentaX

Las pruebas en CI no sustituyen la validación en dispositivos físicos (dos teléfonos en LAN, instalación firmada y revisión visual).

## 1. Preparación por USB (`adb`)
```bash
adb devices
adb install -r android/app/build/outputs/apk/release/app-release.apk
```

## 2. Checklist de pruebas manuales guiadas
- [ ] **Inicio y biometría:** si el acceso biométrico está activado, solicita huella/rostro antes de mostrar el mostrador.
- [ ] **Turno y caja:** abrir turno con fondo inicial; verificar que el aviso persistente de turno muestra el total válido en CUP.
- [ ] **Venta y cobro:** agregar productos, cobrar en efectivo y por transferencia; verificar rechazo de referencia duplicada en ventas locales.
- [ ] **Sincronización LAN (2 dispositivos):**
  - Vincular Principal y Secundaria por QR/mDNS.
  - Verificar que el aviso de turno en Principal muestra el conteo de secundarias conectadas.
  - Desconectar y reconectar la Secundaria; confirmar que los comandos pendientes se recuperan sin duplicarse.
- [ ] **Respaldo cifrado (`.mipventax`):** exportar respaldo, verificar que el respaldo previo a actualizar (`SEC-09`) se conserva como punto de recuperación explícito.
- [ ] **Accesibilidad:** activar TalkBack / VoiceOver y recorrer Venta, Turno, Inventario y Ayuda.
