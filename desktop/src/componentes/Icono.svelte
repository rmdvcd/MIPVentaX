<script lang="ts">
  export type NombreIcono =
    | 'inicio'
    | 'venta'
    | 'turno'
    | 'inventario'
    | 'productos'
    | 'insumos'
    | 'servicios'
    | 'precios'
    | 'registros'
    | 'pago'
    | 'perfil'
    | 'locales'
    | 'empleados'
    | 'sync'
    | 'licencia'
    | 'respaldo'
    | 'ajustes'
    | 'ayuda'
    | 'sol'
    | 'luna'
    | 'offline'
    | 'online'
    | 'check'
    | 'alerta'
    | 'error'
    | 'info'
    | 'escudo'
    | 'cerrar'
    | 'mas'
    | 'menos'
    | 'buscar'
    | 'basura'
    | 'qr'
    | 'reloj'
    | 'candado'
    | 'descargar'
    | 'subir'
    | 'pausa';

  let { nombre, tamano = 18 }: { nombre: NombreIcono; tamano?: number } = $props();
</script>

<svg
  width={tamano}
  height={tamano}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.8"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  style="flex-shrink:0"
>
  {#if nombre === 'inicio'}
    <path d="M3 10.5 12 3l9 7.5" />
    <path d="M5 9.5V20a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9.5" />
    <path d="M9 21v-6h6v6" />
  {:else if nombre === 'venta'}
    <circle cx="9" cy="20" r="1.5" />
    <circle cx="18" cy="20" r="1.5" />
    <path d="M2.5 4h3l2.2 11a1.5 1.5 0 0 0 1.5 1.2h8.6a1.5 1.5 0 0 0 1.45-1.1L21 8H6.2" />
  {:else if nombre === 'turno'}
    <rect x="3" y="5" width="18" height="14" rx="2" />
    <path d="M3 10h18" />
    <path d="M8 15h3" />
    <path d="M15 15h1.5" />
  {:else if nombre === 'inventario'}
    <path d="M12 3 3.5 7.5 12 12l8.5-4.5Z" />
    <path d="M3.5 12.5 12 17l8.5-4.5" />
    <path d="M3.5 17 12 21.5 20.5 17" />
  {:else if nombre === 'productos'}
    <path d="M4 7.5 12 3l8 4.5v9L12 21l-8-4.5Z" />
    <path d="M12 12v9" />
    <path d="M12 12 20 7.5" />
    <path d="M12 12 4 7.5" />
  {:else if nombre === 'insumos'}
    <path d="M9 3h6" />
    <path d="M10 3v5.5L5.2 17.8A2 2 0 0 0 7 20.7h10a2 2 0 0 0 1.8-2.9L14 8.5V3" />
    <path d="M7.5 15h9" />
  {:else if nombre === 'servicios'}
    <path d="M14.7 6.3a4 4 0 0 0-5.4 5.4l-5.6 5.6a1.8 1.8 0 0 0 2.6 2.6l5.6-5.6a4 4 0 0 0 5.4-5.4l-2.3 2.3-2.6-2.6Z" />
  {:else if nombre === 'precios'}
    <path d="M20.5 13.4 13.4 20.5a2 2 0 0 1-2.8 0L3 13V4a1 1 0 0 1 1-1h9l7.5 7.6a2 2 0 0 1 0 2.8Z" />
    <circle cx="8" cy="8" r="1.2" />
  {:else if nombre === 'registros'}
    <path d="M6 3h10l4 4v14H6a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z" />
    <path d="M16 3v4h4" />
    <path d="M8 12h8" />
    <path d="M8 16h6" />
  {:else if nombre === 'pago'}
    <rect x="2.5" y="5.5" width="19" height="13" rx="2" />
    <path d="M2.5 10h19" />
    <path d="M7 14.5h4" />
  {:else if nombre === 'perfil'}
    <circle cx="12" cy="8" r="4" />
    <path d="M4.5 20.5a7.5 7.5 0 0 1 15 0" />
  {:else if nombre === 'locales'}
    <path d="M3 9.5 5 4h14l2 5.5a2.5 2.5 0 0 1-4.5 1.5 2.5 2.5 0 0 1-4.5 0 2.5 2.5 0 0 1-4.5 0A2.5 2.5 0 0 1 3 9.5Z" />
    <path d="M5 12v8h14v-8" />
    <path d="M10 20v-5h4v5" />
  {:else if nombre === 'licencia'}
    <circle cx="8.5" cy="14.5" r="4" />
    <path d="m11.4 11.6 8.1-8.1" />
    <path d="m16.5 6.5 2.5 2.5" />
    <path d="m14 9 2 2" />
  {:else if nombre === 'respaldo'}
    <path d="M12 3v12" />
    <path d="m7.5 10.5 4.5 4.5 4.5-4.5" />
    <path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" />
  {:else if nombre === 'ajustes'}
    <circle cx="12" cy="12" r="3" />
    <path d="M19.4 15a1.6 1.6 0 0 0 .3 1.8l.1.1a2 2 0 0 1-2.8 2.8l-.1-.1a1.6 1.6 0 0 0-1.8-.3 1.6 1.6 0 0 0-1 1.5V21a2 2 0 0 1-4 0v-.2a1.6 1.6 0 0 0-1-1.5 1.6 1.6 0 0 0-1.8.3l-.1.1a2 2 0 0 1-2.8-2.8l.1-.1a1.6 1.6 0 0 0 .3-1.8 1.6 1.6 0 0 0-1.5-1H3a2 2 0 0 1 0-4h.2a1.6 1.6 0 0 0 1.5-1 1.6 1.6 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.6 1.6 0 0 0 1.8.3h.1A1.6 1.6 0 0 0 10 3.2V3a2 2 0 0 1 4 0v.2a1.6 1.6 0 0 0 1 1.5 1.6 1.6 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.6 1.6 0 0 0-.3 1.8v.1a1.6 1.6 0 0 0 1.5 1H21a2 2 0 0 1 0 4h-.2a1.6 1.6 0 0 0-1.4.9Z" />
  {:else if nombre === 'ayuda'}
    <circle cx="12" cy="12" r="9.5" />
    <path d="M9.5 9.2a2.6 2.6 0 0 1 4.9.9c0 1.8-2.4 2.2-2.4 3.9" />
    <circle cx="12" cy="17.2" r="0.7" fill="currentColor" />
  {:else if nombre === 'sol'}
    <circle cx="12" cy="12" r="4" />
    <path d="M12 2.5v2.2M12 19.3v2.2M4.9 4.9l1.6 1.6M17.5 17.5l1.6 1.6M2.5 12h2.2M19.3 12h2.2M4.9 19.1l1.6-1.6M17.5 6.5l1.6-1.6" />
  {:else if nombre === 'luna'}
    <path d="M20.5 14.5A8.5 8.5 0 1 1 9.5 3.5a6.8 6.8 0 0 0 11 11Z" />
  {:else if nombre === 'offline'}
    <path d="M2 2l20 20" />
    <path d="M8.5 16.5a5 5 0 0 1 5.6-1" />
    <path d="M5 12.9a10 10 0 0 1 5.1-2.6" />
    <path d="M15.8 10.6a10 10 0 0 1 3.2 2.3" />
    <circle cx="12" cy="19.5" r="1" fill="currentColor" />
  {:else if nombre === 'online'}
    <path d="M5 12.5a10 10 0 0 1 14 0" />
    <path d="M8.5 16a5 5 0 0 1 7 0" />
    <circle cx="12" cy="19.5" r="1" fill="currentColor" />
  {:else if nombre === 'check'}
    <circle cx="12" cy="12" r="9.5" />
    <path d="m8.2 12.3 2.5 2.5 5.3-5.4" />
  {:else if nombre === 'alerta'}
    <path d="M10.4 4.2 2.7 17.5A1.8 1.8 0 0 0 4.3 20h15.4a1.8 1.8 0 0 0 1.6-2.5L13.6 4.2a1.8 1.8 0 0 0-3.2 0Z" />
    <path d="M12 9.2v4.3" />
    <circle cx="12" cy="16.8" r="0.7" fill="currentColor" />
  {:else if nombre === 'error'}
    <circle cx="12" cy="12" r="9.5" />
    <path d="m9 9 6 6M15 9l-6 6" />
  {:else if nombre === 'info'}
    <circle cx="12" cy="12" r="9.5" />
    <path d="M12 11v5" />
    <circle cx="12" cy="7.8" r="0.7" fill="currentColor" />
  {:else if nombre === 'escudo'}
    <path d="M12 3 4.5 6v6c0 4.8 3.2 7.8 7.5 9 4.3-1.2 7.5-4.2 7.5-9V6Z" />
    <path d="m9 12 2 2 4-4" />
  {:else if nombre === 'cerrar'}
    <path d="m6 6 12 12M18 6 6 18" />
  {:else if nombre === 'mas'}
    <path d="M12 5v14M5 12h14" />
  {:else if nombre === 'menos'}
    <path d="M5 12h14" />
  {:else if nombre === 'buscar'}
    <circle cx="11" cy="11" r="7" />
    <path d="m20 20-3.8-3.8" />
  {:else if nombre === 'basura'}
    <path d="M4 7h16M9 7V4h6v3M7 7l1 13h8l1-13" />
  {:else if nombre === 'qr'}
    <rect x="3" y="3" width="7" height="7" rx="1" />
    <rect x="14" y="3" width="7" height="7" rx="1" />
    <rect x="3" y="14" width="7" height="7" rx="1" />
    <path d="M14 14h3v3h-3zM18 18h3v3h-3zM18 14h3M14 18v3" />
  {:else if nombre === 'reloj'}
    <circle cx="12" cy="12" r="9" />
    <path d="M12 7v5l3.5 2" />
  {:else if nombre === 'candado'}
    <rect x="4.5" y="11" width="15" height="9.5" rx="2" />
    <path d="M8 11V7.5a4 4 0 0 1 8 0V11" />
  {:else if nombre === 'descargar'}
    <path d="M12 4v11M7.5 11.5 12 16l4.5-4.5M4 19h16" />
  {:else if nombre === 'subir'}
    <path d="M12 16V5M7.5 9.5 12 5l4.5 4.5M4 19h16" />
  {:else if nombre === 'empleados'}
    <circle cx="9" cy="8" r="3.5" />
    <path d="M3 19a6 6 0 0 1 12 0" />
    <circle cx="17" cy="9" r="2.5" />
    <path d="M16 14.5a4.5 4.5 0 0 1 5 4.5" />
  {:else if nombre === 'pausa'}
    <rect x="6" y="5" width="4" height="14" rx="1" />
    <rect x="14" y="5" width="4" height="14" rx="1" />
  {:else if nombre === 'sync'}
    <path d="M20 11a8 8 0 0 0-14.5-4.5M4 4v4.5h4.5" />
    <path d="M4 13a8 8 0 0 0 14.5 4.5M20 20v-4.5h-4.5" />
  {/if}
</svg>
