# Relé Cloudflare Opcional — MIPVentaX

Este módulo es **opcional y está desactivado por defecto** para preservar el funcionamiento 100 % offline y sin servidor de MIPVentaX.

Solo se utiliza si un negocio necesita sincronizar dispositivos **Principal ↔ Secundaria** entre redes distintas cuando no hay conexión LAN directa.

## Despliegue (opcional)
```bash
cd relay
npx wrangler deploy
```

> Nota: El relé solo reenvía sobres cifrados de extremo a extremo; nunca tiene acceso a claves de descifrado ni a datos en claro.
