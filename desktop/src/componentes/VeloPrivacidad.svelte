<script lang="ts">
  // SEC-05 — Velo de privacidad al perder foco o bloqueo manual rápido.
  import { app } from '@/lib/estado.svelte';
  import { t } from '@/lib/i18n';
  import Icono from './Icono.svelte';
</script>

{#if app.ventanaOculta}
  <div
    class="mvx-privacidad-velo"
    role="dialog"
    aria-modal="true"
    aria-labelledby="priv-titulo"
    data-testid="velo-privacidad"
  >
    <div class="mvx-card-elevada mvx-stack" style="max-width: 420px; align-items: center;">
      <span class="mvx-pill mvx-pill-info">
        <Icono nombre="escudo" tamano={16} />
        Protección de pantalla activa
      </span>
      <h2 id="priv-titulo" class="mvx-h2">{t('app_nombre')}</h2>
      <p class="mvx-sub">
        El contenido sensible se ocultó para evitar miradas indiscretas o capturas de pantalla.
      </p>
      <button
        type="button"
        class="mvx-btn mvx-btn-primario"
        onclick={() => (app.ventanaOculta = false)}
      >
        Volver al mostrador
      </button>
    </div>
  </div>
{/if}
