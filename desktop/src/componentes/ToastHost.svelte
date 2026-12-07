<script lang="ts">
  // UI-16 / notifications.md: toast abajo-centro; éxito/info auto-cierra a 5000ms
  // con pausa en hover/foco; error/advertencia son persistentes hasta acción manual.
  import { app } from '@/lib/estado.svelte';
  import { t } from '@/lib/i18n';
  import Icono from './Icono.svelte';

  let indice = $state(0);
  let pausado = $state(false);

  let total = $derived(app.toasts.length);
  let actual = $derived(app.toasts[Math.min(indice, Math.max(0, total - 1))] ?? null);

  $effect(() => {
    if (indice >= total && total > 0) {
      indice = total - 1;
    }
  });

  $effect(() => {
    const item = actual;
    if (!item || item.persistente || pausado) return;
    const timer = setTimeout(() => {
      app.cerrarToast(item.id);
    }, 5000);
    return () => clearTimeout(timer);
  });
</script>

{#if actual}
  <section
    class="toast-host"
    aria-label={t('notificacion_region')}
    onmouseenter={() => (pausado = true)}
    onmouseleave={() => (pausado = false)}
    onfocusin={() => (pausado = true)}
    onfocusout={() => (pausado = false)}
  >
    <div
      class="toast toast-{actual.nivel}"
      role={actual.nivel === 'error' || actual.nivel === 'advertencia' ? 'alert' : 'status'}
      aria-live={actual.nivel === 'error' ? 'assertive' : 'polite'}
      data-testid="toast-activo"
    >
      <span class="toast-icono">
        <Icono
          nombre={actual.nivel === 'exito'
            ? 'check'
            : actual.nivel === 'advertencia'
              ? 'alerta'
              : actual.nivel === 'error'
                ? 'error'
                : 'info'}
          tamano={20}
        />
      </span>
      <div class="toast-texto">
        <div class="toast-cab">
          <strong>{actual.titulo}</strong>
          {#if actual.codigo}
            <code class="toast-code">{actual.codigo}</code>
          {/if}
        </div>
        {#if actual.detalle}
          <p>{actual.detalle}</p>
        {/if}
      </div>
      {#if actual.accionTexto && actual.accion}
        <button
          type="button"
          class="mvx-btn"
          onclick={() => {
            actual.accion?.();
            app.cerrarToast(actual.id);
          }}
        >
          {actual.accionTexto}
        </button>
      {/if}
      {#if total > 1}
        <div class="toast-pag">
          <button
            type="button"
            class="mvx-btn mvx-btn-icono"
            aria-label="Notificación anterior"
            onclick={() => (indice = (indice - 1 + total) % total)}
          >
            ‹
          </button>
          <span class="mvx-pie mvx-numeral">
            {t('notificacion_paginador', { actual: indice + 1, total })}
          </span>
          <button
            type="button"
            class="mvx-btn mvx-btn-icono"
            aria-label="Notificación siguiente"
            onclick={() => (indice = (indice + 1) % total)}
          >
            ›
          </button>
        </div>
      {/if}
      <button
        type="button"
        class="mvx-btn mvx-btn-icono"
        aria-label={t('notificacion_cerrar')}
        onclick={() => app.cerrarToast(actual.id)}
      >
        <Icono nombre="cerrar" tamano={16} />
      </button>
    </div>
  </section>
{/if}

<style>
  .toast-host {
    position: fixed;
    left: 50%;
    bottom: var(--mvx-espacio-lg);
    transform: translateX(-50%);
    z-index: 150;
    width: min(640px, calc(100vw - 32px));
  }
  .toast {
    display: flex;
    align-items: center;
    gap: var(--mvx-espacio-sm);
    padding: var(--mvx-espacio-sm) var(--mvx-espacio-md);
    border-radius: var(--mvx-radio-md);
    border: 1.5px solid currentColor;
    background-color: var(--mvx-color-superficie-elevada);
  }
  .toast-exito {
    color: var(--mvx-color-exito);
    background-color: var(--mvx-color-exito-fondo);
  }
  .toast-info {
    color: var(--mvx-color-info);
    background-color: var(--mvx-color-info-fondo);
  }
  .toast-advertencia {
    color: var(--mvx-color-advertencia);
    background-color: var(--mvx-color-advertencia-fondo);
  }
  .toast-error {
    color: var(--mvx-color-error);
    background-color: var(--mvx-color-error-fondo);
  }
  .toast-texto {
    flex: 1;
    min-width: 0;
  }
  .toast-cab {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--mvx-espacio-xs);
    font-size: var(--mvx-texto-cuerpo-pequeno-tamano);
  }
  .toast-texto p {
    margin: 2px 0 0;
    font-size: var(--mvx-texto-etiqueta-tamano);
    color: var(--mvx-color-texto-primario);
  }
  .toast-code {
    font-family: var(--mvx-fuente-mono);
    font-size: var(--mvx-texto-pie-tamano);
    padding: 1px 6px;
    border: 1px solid currentColor;
    border-radius: var(--mvx-radio-xs);
  }
  .toast-pag {
    display: flex;
    align-items: center;
    gap: var(--mvx-espacio-xxs);
  }
</style>
