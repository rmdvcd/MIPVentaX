<script lang="ts">
  // MOD-08 — Precios (ajuste individual, ajuste masivo porcentual BigInt e historial de precios).
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import {
    aplicarPorcentajeEntero,
    formatearCup,
    formatearFechaHora,
    parsearCupEntero,
  } from '@/lib/formato';
  import type { PrecioHistoricoDto, ProductoDto } from '@/lib/tipos';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import EstadoVacio from '@/componentes/EstadoVacio.svelte';

  let borradores = $state<Record<string, string>>({});
  let guardandoId = $state<string | null>(null);
  let porcentajeMasivo = $state('10');
  let historialDe = $state<{ producto: ProductoDto; items: PrecioHistoricoDto[] } | null>(null);

  async function cambiarPrecio(p: ProductoDto): Promise<void> {
    if (!app.localOperativoId) return;
    const centavos = parsearCupEntero(borradores[p.id] ?? '');
    if (centavos === null || centavos <= 0) {
      app.notificar('error', 'Precio inválido', t('error_importe_invalido'));
      return;
    }
    guardandoId = p.id;
    try {
      const res = await api.cambiarPrecio(app.localOperativoId, p.id, centavos);
      const copia = { ...borradores };
      delete copia[p.id];
      borradores = copia;
      await app.cargarDatosLocal();
      if (res.advertencias.length > 0) {
        app.notificar('advertencia', `${p.nombre} → ${formatearCup(centavos)}`, res.advertencias.join(' · '));
      } else {
        app.notificar('exito', 'Precio actualizado', `${p.nombre} → ${formatearCup(centavos)}`);
      }
    } catch (e) {
      app.notificarError(e);
    } finally {
      guardandoId = null;
    }
  }

  function previsualizarAjusteMasivo(): void {
    const pct = Number.parseInt(porcentajeMasivo, 10);
    if (!Number.isFinite(pct) || pct === 0 || pct <= -100 || pct > 500) {
      app.notificar('error', 'Porcentaje inválido', 'Usa un entero entre -99 y +500 %.');
      return;
    }
    const nuevo: Record<string, string> = {};
    for (const p of app.productos) {
      const calc = aplicarPorcentajeEntero(p.precio_venta_centavos, pct);
      nuevo[p.id] = `${Math.floor(calc / 100)}.${String(calc % 100).padStart(2, '0')}`;
    }
    borradores = nuevo;
    app.notificar(
      'info',
      `Previsualización ${pct > 0 ? '+' : ''}${pct} %`,
      'Revisa los borradores y pulsa «Aplicar» en cada producto que quieras confirmar.',
    );
  }

  async function verHistorial(p: ProductoDto): Promise<void> {
    if (!app.localOperativoId) return;
    try {
      const items = await api.historialPrecios(app.localOperativoId, p.id);
      historialDe = { producto: p, items };
    } catch (e) {
      app.notificarError(e);
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-precios">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_precios')}</h1>
      <p class="mvx-sub">
        Actualización de precios por local, previsualización porcentual exacta (BigInt) e historial.
      </p>
    </div>
    {#if app.esPrincipal && !app.esVistaConsolidada && app.productos.length > 0}
      <div class="mvx-row">
        <label for="pct-masivo" class="mvx-pie">Ajuste (%):</label>
        <input
          id="pct-masivo"
          type="number"
          class="mvx-input mvx-numeral"
          style="width: 90px;"
          bind:value={porcentajeMasivo}
        />
        <button type="button" class="mvx-btn" onclick={previsualizarAjusteMasivo}>
          Previsualizar
        </button>
      </div>
    {/if}
  </div>

  {#if !app.esPrincipal}
    <EstadoBanner
      tipo="info"
      titulo="Modo solo lectura (Secundaria)"
      mensaje="Puedes consultar precios vigentes e historial de tu local; solo el dispositivo principal puede modificarlos."
    />
  {/if}

  {#if app.esVistaConsolidada}
    <EstadoBanner
      tipo="info"
      titulo="Selecciona un local"
      mensaje="Cada local puede tener precios diferenciados. Elige uno en la cabecera."
    />
  {:else if app.productos.length === 0}
    <EstadoVacio
      titulo="Sin productos en este local"
      descripcion="Agrega productos para gestionar sus precios y consultar su evolución."
      ctaTexto="Ir a Productos"
      alPulsar={() => app.navegar('productos')}
    />
  {:else}
    <div class="mvx-table-wrap">
      <table class="mvx-table">
        <thead>
          <tr>
            <th>Producto</th>
            <th class="mvx-num-col">Costo</th>
            <th class="mvx-num-col">Vigente</th>
            <th class="mvx-num-col">Margen</th>
            {#if app.esPrincipal}
              <th>Nuevo precio (CUP)</th>
            {/if}
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each app.productos as p (p.id)}
            {@const margen = p.precio_venta_centavos - p.precio_costo_centavos}
            {@const pct =
              p.precio_venta_centavos > 0
                ? Math.round((margen * 100) / p.precio_venta_centavos)
                : 0}
            <tr>
              <td>
                <strong>{p.nombre}</strong>
                <div class="mvx-pie">{p.categoria}</div>
              </td>
              <td class="mvx-num-col">{formatearCup(p.precio_costo_centavos)}</td>
              <td class="mvx-num-col"><strong>{formatearCup(p.precio_venta_centavos)}</strong></td>
              <td class="mvx-num-col">
                <span class={`mvx-pill ${margen >= 0 ? 'mvx-pill-exito' : 'mvx-pill-error'}`}>
                  {pct} %
                </span>
              </td>
              {#if app.esPrincipal}
                <td style="width: 170px;">
                  <label for={`precio-${p.id}`} class="sr-only">Nuevo precio para {p.nombre}</label>
                  <input
                    id={`precio-${p.id}`}
                    class="mvx-input mvx-numeral"
                    inputmode="decimal"
                    placeholder={formatearCup(p.precio_venta_centavos, false)}
                    value={borradores[p.id] ?? ''}
                    oninput={(e) => {
                      borradores = {
                        ...borradores,
                        [p.id]: (e.currentTarget as HTMLInputElement).value,
                      };
                    }}
                  />
                </td>
              {/if}
              <td class="mvx-num-col">
                <div class="mvx-row" style="justify-content:flex-end;">
                  {#if app.esPrincipal}
                    <button
                      type="button"
                      class="mvx-btn mvx-btn-tonal"
                      disabled={!borradores[p.id] || guardandoId === p.id}
                      onclick={() => cambiarPrecio(p)}
                    >
                      {guardandoId === p.id ? 'Aplicando…' : 'Aplicar'}
                    </button>
                  {/if}
                  <button type="button" class="mvx-btn" onclick={() => verHistorial(p)}>
                    Historial
                  </button>
                </div>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</section>

{#if historialDe}
  <div class="mvx-backdrop" role="presentation">
    <div class="mvx-modal" role="dialog" aria-modal="true" aria-labelledby="hist-titulo">
      <div class="mvx-between">
        <h2 id="hist-titulo" class="mvx-h2">Historial · {historialDe.producto.nombre}</h2>
        <button type="button" class="mvx-btn" onclick={() => (historialDe = null)}>
          {t('accion_cerrar')}
        </button>
      </div>
      {#if historialDe.items.length === 0}
        <p class="mvx-sub">Aún no hay cambios históricos registrados para este producto.</p>
      {:else}
        <div class="mvx-table-wrap">
          <table class="mvx-table">
            <thead>
              <tr>
                <th>Vigente desde</th>
                <th class="mvx-num-col">Precio (CUP)</th>
              </tr>
            </thead>
            <tbody>
              {#each historialDe.items as h (h.id)}
                <tr>
                  <td>{formatearFechaHora(h.vigente_desde_ms)}</td>
                  <td class="mvx-num-col"><strong>{formatearCup(h.precio_centavos)}</strong></td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </div>
  </div>
{/if}
