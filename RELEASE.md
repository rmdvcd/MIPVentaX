# Guía de Release — MIPVentaX

## 1. Versión única (`DIS-04`)
Antes de generar artefactos de release, verifica que la versión sea idéntica en todas las plataformas ejecutando:
```bash
python3 tools/auditar_fas15.py
```

## 2. Android (APK + AAB)
1. Configura el keystore de firma en `android/keystore.properties` (no versionar en Git).
2. Compila las bibliotecas nativas Rust para las 3 ABIs (`arm64-v8a`, `armeabi-v7a`, `x86_64`) y genera el bundle/APK:
   ```bash
   cd android
   ./gradlew bundleRelease assembleRelease
   ```
3. Verifica la firma del APK con `apksigner verify --verbose`.

## 3. Desktop (Tauri 2)
```bash
cd desktop
npm ci && npm run check && npx tsc --noEmit && npm run build
```
Luego empaqueta con `cargo tauri build`.

## 4. iOS / macOS
1. Compila `MIPVentaXFFI.xcframework` (`ios-arm64` + `ios-arm64_x86_64-simulator`).
2. Ejecuta `swift test` en `ios/` y archiva desde Xcode para distribución.

## 5. Prueba de humo post-release
- Abrir turno con fondo inicial en CUP.
- Registrar una venta en efectivo y una por transferencia.
- Exportar respaldo cifrado `.mipventax` y verificar su integridad.
- Comprobar estado de licencia offline y versión en **Perfil / Ayuda**.
