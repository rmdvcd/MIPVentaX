<script lang="ts">
  import { generarMatrizQrVisual } from '@/lib/formato';

  let {
    contenido,
    etiqueta = 'Código QR de cobro',
    tamano = 160,
  }: { contenido: string; etiqueta?: string; tamano?: number } = $props();

  let matriz = $derived(generarMatrizQrVisual(contenido));
</script>

<figure class="qr-wrap">
  <svg
    width={tamano}
    height={tamano}
    viewBox="0 0 25 25"
    role="img"
    aria-label={etiqueta}
    shape-rendering="crispEdges"
  >
    <rect x="0" y="0" width="25" height="25" rx="1.5" fill="var(--mvx-color-superficie-elevada)" />
    {#each matriz as fila, r (r)}
      {#each fila as activo, c (c)}
        {#if activo}
          <rect x={c + 2} y={r + 2} width="1" height="1" fill="var(--mvx-color-texto-primario)" />
        {/if}
      {/each}
    {/each}
  </svg>
  <figcaption class="mvx-pie">{etiqueta}</figcaption>
</figure>

<style>
  .qr-wrap {
    margin: 0;
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    gap: var(--mvx-espacio-xs);
    padding: var(--mvx-espacio-sm);
    border: 1px solid var(--mvx-color-borde-sutil);
    border-radius: var(--mvx-radio-md);
    background-color: var(--mvx-color-superficie-elevada);
  }
</style>
