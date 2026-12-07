<script lang="ts">
  import { t } from '@/lib/i18n';

  let {
    titulo = t('estado_vacio_titulo'),
    descripcion = t('estado_vacio_descripcion'),
    ctaTexto = '',
    alPulsar,
  }: {
    titulo?: string;
    descripcion?: string;
    ctaTexto?: string;
    alPulsar?: () => void;
  } = $props();
</script>

<div class="vacio" data-testid="estado-vacio">
  <svg
    width="72"
    height="72"
    viewBox="0 0 72 72"
    fill="none"
    aria-hidden="true"
  >
    <rect
      x="10"
      y="16"
      width="52"
      height="42"
      rx="10"
      fill="var(--mvx-color-superficie-sutil)"
      stroke="var(--mvx-color-borde-sutil)"
      stroke-width="2"
    />
    <path
      d="M22 30h28M22 40h18"
      stroke="var(--mvx-color-borde)"
      stroke-width="2.5"
      stroke-linecap="round"
    />
    <circle cx="52" cy="48" r="10" fill="var(--mvx-color-acento-contenedor)" />
    <path
      d="M52 44v8M48 48h8"
      stroke="var(--mvx-color-acento)"
      stroke-width="2.2"
      stroke-linecap="round"
    />
  </svg>
  <h3 class="mvx-titulo">{titulo}</h3>
  <p class="mvx-sub">{descripcion}</p>
  {#if ctaTexto && alPulsar}
    <button type="button" class="mvx-btn mvx-btn-primario" onclick={alPulsar}>
      {ctaTexto}
    </button>
  {/if}
</div>

<style>
  .vacio {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: var(--mvx-espacio-sm);
    padding: var(--mvx-espacio-xxl) var(--mvx-espacio-lg);
    border: 1px dashed var(--mvx-color-borde-sutil);
    border-radius: var(--mvx-radio-lg);
    background-color: var(--mvx-color-superficie);
  }
  .vacio p {
    max-width: 420px;
  }
</style>
