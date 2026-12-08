<script lang="ts">
  import { app } from '../lib/estado.svelte';
  import { t } from '../lib/i18n';
</script>

{#if app.actualizacion.obligatoria && (app.actualizacion.estado === 'BloqueadaObligatoria' || app.actualizacion.estado === 'ListoParaReiniciar')}
  <div
    class="mvx-bloqueo-overlay"
    role="alertdialog"
    aria-modal="true"
    aria-labelledby="blq-act-titulo"
    data-testid="bloqueo-actualizacion"
  >
    <div class="mvx-bloqueo-tarjeta mvx-tarjeta">
      <h2 id="blq-act-titulo" class="mvx-h2">
        {t('actualizacion_bloqueo_titulo')}
      </h2>
      <p class="mvx-sub">
        {t('actualizacion_bloqueo_detalle')}
      </p>
      <p class="mvx-mono">
        v{app.actualizacion.version_actual} → v{app.actualizacion.version_disponible ?? '—'}
      </p>
      {#if app.actualizacion.notas_lanzamiento}
        <p class="mvx-sub">{app.actualizacion.notas_lanzamiento}</p>
      {/if}
      {#if app.actualizacion.respaldo_previo_ruta}
        <p class="mvx-insignia mvx-insignia-exito" data-testid="respaldo-previo-badge">
          {t('actualizacion_respaldo_previo')}: {app.actualizacion.respaldo_previo_ruta}
        </p>
      {/if}
      <div class="mvx-acciones-fila">
        {#if app.actualizacion.estado === 'BloqueadaObligatoria'}
          <button
            type="button"
            class="mvx-btn-primario"
            data-testid="btn-blq-instalar-actualizacion"
            onclick={() => void app.instalarActualizacion()}
          >
            {t('actualizacion_btn_descargar')}
          </button>
        {:else if app.actualizacion.estado === 'ListoParaReiniciar'}
          <button
            type="button"
            class="mvx-btn-primario"
            data-testid="btn-blq-reiniciar-actualizacion"
            onclick={() => void app.reiniciarTrasActualizar()}
          >
            {t('actualizacion_btn_reiniciar')}
          </button>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .mvx-bloqueo-overlay {
    position: fixed;
    inset: 0;
    z-index: 950;
    background: color-mix(in srgb, var(--mvx-fondo, #0b1220) 88%, transparent);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 1.5rem;
  }
  .mvx-bloqueo-tarjeta {
    max-width: 28rem;
    width: 100%;
    display: grid;
    gap: 0.75rem;
  }
</style>
