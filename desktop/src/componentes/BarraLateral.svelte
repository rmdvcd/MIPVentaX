<script lang="ts">
  // Navegación lateral fija de escritorio (UI-01, UI-07, ARQ-05).
  import { app } from '@/lib/estado.svelte';
  import { t } from '@/lib/i18n';
  import type { RutaApp } from '@/lib/tipos';
  import Icono, { type NombreIcono } from './Icono.svelte';

  interface ItemNav {
    ruta: RutaApp;
    etiqueta: string;
    icono: NombreIcono;
    soloPrincipal?: boolean;
    badge?: () => string | null;
  }

  interface GrupoNav {
    titulo: string;
    items: ItemNav[];
  }

  const grupos: GrupoNav[] = [
    {
      titulo: 'Operación',
      items: [
        { ruta: 'inicio', etiqueta: t('nav_inicio'), icono: 'inicio' },
        {
          ruta: 'venta',
          etiqueta: t('nav_venta'),
          icono: 'venta',
          badge: () => {
            const total = app.carrito.length + app.ordenesRetenidas.length;
            return total > 0 ? String(total) : null;
          },
        },
        {
          ruta: 'turno',
          etiqueta: t('nav_turno'),
          icono: 'turno',
          badge: () => (app.turnoAbierto ? 'Abierto' : null),
        },
        { ruta: 'inventario', etiqueta: t('nav_inventario'), icono: 'inventario' },
      ],
    },
    {
      titulo: 'Catálogo',
      items: [
        { ruta: 'productos', etiqueta: t('nav_productos'), icono: 'productos' },
        { ruta: 'insumos', etiqueta: t('nav_insumos'), icono: 'insumos' },
        { ruta: 'servicios', etiqueta: t('nav_servicios'), icono: 'servicios' },
        { ruta: 'precios', etiqueta: t('nav_precios'), icono: 'precios' },
      ],
    },
    {
      titulo: 'Gestión',
      items: [
        { ruta: 'registros', etiqueta: t('nav_registros'), icono: 'registros' },
        { ruta: 'pago-electronico', etiqueta: t('nav_pago_electronico'), icono: 'pago' },
        { ruta: 'locales', etiqueta: t('nav_locales'), icono: 'locales', soloPrincipal: true },
        {
          ruta: 'empleados',
          etiqueta: t('nav_empleados'),
          icono: 'empleados',
          soloPrincipal: true,
          badge: () => {
            const activas = app.vinculaciones.filter((v) => v.activa).length;
            return activas > 0 ? String(activas) : null;
          },
        },
        { ruta: 'perfil', etiqueta: t('nav_perfil'), icono: 'perfil' },
      ],
    },
    {
      titulo: 'Sistema',
      items: [
        {
          ruta: 'sincronizacion',
          etiqueta: t('nav_sincronizacion'),
          icono: 'sync',
          badge: () => {
            const s = app.estadoSync;
            if (!s) return null;
            const total = s.pendientes + s.conflictos_pendientes + s.turnos_por_confirmar;
            return total > 0 ? String(total) : null;
          },
        },
        { ruta: 'licencia', etiqueta: t('nav_licencia'), icono: 'licencia', soloPrincipal: true },
        { ruta: 'respaldo', etiqueta: t('nav_respaldo'), icono: 'respaldo', soloPrincipal: true },
        { ruta: 'ajustes', etiqueta: t('nav_ajustes'), icono: 'ajustes' },
        { ruta: 'ayuda', etiqueta: t('nav_ayuda'), icono: 'ayuda' },
      ],
    },
  ];
</script>

<aside class="mvx-sidebar" aria-label="Navegación principal">
  <div class="mvx-brand">
    <div class="mvx-brand-mark" aria-hidden="true">M</div>
    <div>
      <div class="mvx-brand-title">{t('app_nombre')}</div>
      <div class="mvx-brand-sub">
        {app.info ? (app.esPrincipal ? t('rol_principal') : t('rol_secundaria')) : t('estado_cargando')}
      </div>
    </div>
  </div>

  <nav class="mvx-stack" aria-label="Módulos">
    {#each grupos as grupo (grupo.titulo)}
      {@const visibles = grupo.items.filter((it) => !it.soloPrincipal || app.esPrincipal)}
      {#if visibles.length > 0}
        <div class="mvx-nav-group">
          <div class="mvx-nav-label">{grupo.titulo}</div>
          {#each visibles as item (item.ruta)}
            {@const b = item.badge?.()}
            <button
              type="button"
              class="mvx-nav-item"
              aria-current={app.ruta === item.ruta ? 'page' : undefined}
              data-testid={`nav-${item.ruta}`}
              onclick={() => app.navegar(item.ruta)}
            >
              <Icono nombre={item.icono} tamano={18} />
              <span>{item.etiqueta}</span>
              {#if b}
                <span class="mvx-nav-badge mvx-numeral">{b}</span>
              {/if}
            </button>
          {/each}
        </div>
      {/if}
    {/each}
  </nav>

  <div class="mvx-sidebar-footer">
    <div class="mvx-between">
      <span>v{app.info?.version ?? '0.1.0'}</span>
      <span>{app.enTauri ? 'Tauri · SQLCipher' : 'Vista previa web'}</span>
    </div>
    {#if app.perfil?.nombre_negocio}
      <span title={app.perfil.nombre_negocio} class="negocio-trunc">
        {app.perfil.nombre_negocio}
      </span>
    {/if}
  </div>
</aside>

<style>
  .negocio-trunc {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--mvx-color-texto-secundario);
    font-weight: 500;
  }
</style>
