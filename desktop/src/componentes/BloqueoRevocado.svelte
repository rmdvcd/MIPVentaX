<script lang="ts">
  // USR-07 / ARQ-12 — Pantalla de bloqueo cuando una Secundaria fue revocada por el Principal.
  import { app } from '@/lib/estado.svelte';
  import { t } from '@/lib/i18n';
  import { formatearFecha } from '@/lib/formato';
  import Icono from './Icono.svelte';
</script>

<section
  class="mvx-card mvx-stack bloqueo-revocado"
  role="alert"
  aria-labelledby="rev-titulo"
  data-testid="bloqueo-acceso-revocado"
>
  <div class="mvx-row">
    <span class="mvx-pill mvx-pill-error">
      <Icono nombre="candado" tamano={14} />
      MVX-ROL-003
    </span>
    {#if app.info?.acceso_revocado_en_ms}
      <span class="mvx-pie">
        Revocado el {formatearFecha(app.info.acceso_revocado_en_ms)}
      </span>
    {/if}
  </div>

  <h1 id="rev-titulo" class="mvx-h1">{t('acceso_revocado_titulo')}</h1>
  <p class="mvx-sub">{t('acceso_revocado_detalle')}</p>
  <p class="mvx-pie">
    Las operaciones de venta, turno e inventario están bloqueadas en el núcleo local hasta completar
    una nueva re-vinculación explícita (no necesitas reinstalar MIPVentaX).
  </p>

  <div class="mvx-row">
    <button
      type="button"
      class="mvx-btn mvx-btn-primario"
      data-testid="btn-ir-revincular"
      onclick={() => app.navegar('ajustes')}
    >
      <Icono nombre="escudo" tamano={16} />
      {t('accion_revincular')}
    </button>
    <button
      type="button"
      class="mvx-btn"
      onclick={() => app.navegar('ayuda')}
    >
      {t('nav_ayuda')}
    </button>
  </div>
</section>

<style>
  .bloqueo-revocado {
    max-width: 640px;
    margin: var(--mvx-espacio-lg) auto;
    border-left: 4px solid var(--mvx-estado-error, #b91c1c);
  }
</style>
