<script lang="ts">
  import Icono, { type NombreIcono } from './Icono.svelte';

  let {
    tipo = 'info',
    titulo,
    mensaje = '',
    codigo = '',
    accionTexto = '',
    alAccionar,
  }: {
    tipo?: 'exito' | 'advertencia' | 'error' | 'info' | 'offline';
    titulo: string;
    mensaje?: string;
    codigo?: string;
    accionTexto?: string;
    alAccionar?: () => void;
  } = $props();

  const iconoPorTipo: Record<string, NombreIcono> = {
    exito: 'check',
    advertencia: 'alerta',
    error: 'error',
    info: 'info',
    offline: 'offline',
  };

  let esAlerta = $derived(tipo === 'error' || tipo === 'advertencia');
</script>

<div class="banner banner-{tipo}" role={esAlerta ? 'alert' : 'status'}>
  <span class="banner-icon">
    <Icono nombre={iconoPorTipo[tipo]} tamano={20} />
  </span>
  <div class="banner-body">
    <div class="banner-head">
      <strong>{titulo}</strong>
      {#if codigo}
        <code class="banner-code">{codigo}</code>
      {/if}
    </div>
    {#if mensaje}
      <p class="banner-msg">{mensaje}</p>
    {/if}
  </div>
  {#if accionTexto && alAccionar}
    <button type="button" class="mvx-btn" onclick={alAccionar}>
      {accionTexto}
    </button>
  {/if}
</div>

<style>
  .banner {
    display: flex;
    align-items: center;
    gap: var(--mvx-espacio-sm);
    padding: var(--mvx-espacio-sm) var(--mvx-espacio-md);
    border-radius: var(--mvx-radio-md);
    border: 1px solid currentColor;
  }
  .banner-icon {
    display: grid;
    place-items: center;
    flex-shrink: 0;
  }
  .banner-body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .banner-head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--mvx-espacio-xs);
    font-size: var(--mvx-texto-cuerpo-pequeno-tamano);
  }
  .banner-code {
    font-family: var(--mvx-fuente-mono);
    font-size: var(--mvx-texto-pie-tamano);
    padding: 1px 6px;
    border-radius: var(--mvx-radio-xs);
    border: 1px solid currentColor;
  }
  .banner-msg {
    margin: 0;
    font-size: var(--mvx-texto-cuerpo-pequeno-tamano);
    color: var(--mvx-color-texto-primario);
  }
  .banner-exito {
    background-color: var(--mvx-color-exito-fondo);
    color: var(--mvx-color-exito);
  }
  .banner-advertencia {
    background-color: var(--mvx-color-advertencia-fondo);
    color: var(--mvx-color-advertencia);
  }
  .banner-error {
    background-color: var(--mvx-color-error-fondo);
    color: var(--mvx-color-error);
  }
  .banner-info {
    background-color: var(--mvx-color-info-fondo);
    color: var(--mvx-color-info);
  }
  .banner-offline {
    background-color: var(--mvx-color-offline-fondo);
    color: var(--mvx-color-offline);
  }
</style>
