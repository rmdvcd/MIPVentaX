<script lang="ts">
  // ARQ-09: textos siempre provistos por el llamador desde i18n o constantes de UI.
  interface Props {
    titulo: string;
    descripcion: string;
    ctaTexto?: string;
    alPulsar?: () => void;
  }
  let { titulo, descripcion, ctaTexto, alPulsar }: Props = $props();
</script>

<div class="mvx-card mvx-stack-sm" role="status">
  <h3 class="mvx-h3">{titulo}</h3>
  <p class="mvx-sub">{descripcion}</p>
  {#if ctaTexto && alPulsar}
    <button type="button" class="mvx-btn mvx-btn-primario" onclick={alPulsar}>
      {ctaTexto}
    </button>
  {/if}
</div>
