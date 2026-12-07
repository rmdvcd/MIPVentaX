<script lang="ts">
  // MOD-04 — Inventario (existencias, alertas de stock bajo/agotado y valorización al costo y venta).
  import { app } from '@/lib/estado.svelte';
  import { t } from '@/lib/i18n';
  import {
    formatearCantidad,
    formatearCup,
    multiplicarCupPorMilesimas,
  } from '@/lib/formato';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import EstadoVacio from '@/componentes/EstadoVacio.svelte';

  const UMBRAL_BAJO = 5000;

  let tab = $state<'productos' | 'insumos'>('productos');
  let filtro = $state<'todos' | 'bajo' | 'agotado'>('todos');
  let busqueda = $state('');

  let productosVis = $derived(
    app.productos.filter((p) => {
      if (!p.activo) return false;
      if (filtro === 'agotado' && p.cantidad_milesimas > 0) return false;
      if (filtro === 'bajo' && p.cantidad_milesimas > UMBRAL_BAJO) return false;
      const q = busqueda.trim().toLowerCase();
      return !q || p.nombre.toLowerCase().includes(q) || p.categoria.toLowerCase().includes(q);
    }),
  );

  let insumosVis = $derived(
    app.insumos.filter((i) => {
      if (!i.activo) return false;
      if (filtro === 'agotado' && i.cantidad_milesimas > 0) return false;
      if (filtro === 'bajo' && i.cantidad_milesimas > UMBRAL_BAJO) return false;
      const q = busqueda.trim().toLowerCase();
      return !q || i.nombre.toLowerCase().includes(q);
    }),
  );

  let valorCostoProductos = $derived(
    app.productos.reduce(
      (acc, p) => acc + multiplicarCupPorMilesimas(p.precio_costo_centavos, p.cantidad_milesimas),
      0,
    ),
  );

  let valorVentaProductos = $derived(
    app.productos.reduce(
      (acc, p) => acc + multiplicarCupPorMilesimas(p.precio_venta_centavos, p.cantidad_milesimas),
      0,
    ),
  );

  let valorInsumos = $derived(
    app.insumos.reduce(
      (acc, i) => acc + multiplicarCupPorMilesimas(i.costo_centavos, i.cantidad_milesimas),
      0,
    ),
  );
</script>

<section class="mvx-stack" data-testid="vista-inventario">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_inventario')}</h1>
      <p class="mvx-sub">
        Control de existencias exactas en milésimas, alertas de poca existencia y valorización en CUP.
      </p>
    </div>
    {#if !app.esVistaConsolidada}
      <div class="mvx-row">
        <button type="button" class="mvx-btn" onclick={() => app.navegar('productos')}>
          + Producto
        </button>
        <button type="button" class="mvx-btn" onclick={() => app.navegar('insumos')}>
          + Insumo
        </button>
      </div>
    {/if}
  </div>

  {#if app.esVistaConsolidada && app.consolidado}
    <EstadoBanner
      tipo="info"
      titulo="Inventario consolidado"
      mensaje="Mostrando totales agregados por local. Selecciona un local para inspeccionar ítem por ítem."
    />
    <div class="mvx-table-wrap">
      <table class="mvx-table">
        <thead>
          <tr>
            <th>Local</th>
            <th class="mvx-num-col">Productos activos</th>
            <th class="mvx-num-col">Unidades totales</th>
            <th class="mvx-num-col">Valor costo</th>
            <th class="mvx-num-col">Valor venta</th>
          </tr>
        </thead>
        <tbody>
          {#each app.consolidado.por_local as r (r.local_id)}
            <tr>
              <td><strong>{r.nombre}</strong></td>
              <td class="mvx-num-col">{r.productos_activos}</td>
              <td class="mvx-num-col">{formatearCantidad(r.stock_total_milesimas)}</td>
              <td class="mvx-num-col">{formatearCup(r.valor_inventario_costo_centavos)}</td>
              <td class="mvx-num-col"><strong>{formatearCup(r.valor_inventario_venta_centavos)}</strong></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else}
    <div class="mvx-grid-kpi">
      <article class="mvx-card-compact mvx-stack-sm">
        <span class="mvx-pie">Productos al costo</span>
        <strong class="mvx-h3 mvx-numeral">{formatearCup(valorCostoProductos)}</strong>
        <span class="mvx-pie">Inversión en mostrador</span>
      </article>
      <article class="mvx-card-compact mvx-stack-sm">
        <span class="mvx-pie">Productos a precio venta</span>
        <strong class="mvx-h3 mvx-numeral">{formatearCup(valorVentaProductos)}</strong>
        <span class="mvx-pie mvx-numeral">
          Margen potencial: {formatearCup(valorVentaProductos - valorCostoProductos)}
        </span>
      </article>
      <article class="mvx-card-compact mvx-stack-sm">
        <span class="mvx-pie">Insumos al costo</span>
        <strong class="mvx-h3 mvx-numeral">{formatearCup(valorInsumos)}</strong>
        <span class="mvx-pie">{app.insumos.length} insumo(s) activo(s)</span>
      </article>
    </div>

    <div class="mvx-card-compact mvx-between">
      <div class="mvx-row" role="tablist" aria-label="Sección de inventario">
        <button
          type="button"
          role="tab"
          class="mvx-chip"
          aria-selected={tab === 'productos'}
          onclick={() => (tab = 'productos')}
        >
          Productos ({app.productos.length})
        </button>
        <button
          type="button"
          role="tab"
          class="mvx-chip"
          aria-selected={tab === 'insumos'}
          onclick={() => (tab = 'insumos')}
        >
          Insumos ({app.insumos.length})
        </button>
      </div>
      <div class="mvx-row">
        <input
          type="search"
          class="mvx-input"
          style="width: 220px;"
          placeholder="Filtrar…"
          bind:value={busqueda}
          aria-label="Filtrar inventario"
        />
        <select class="mvx-select" style="width:auto;" bind:value={filtro} aria-label="Filtrar por existencia">
          <option value="todos">Todos los estados</option>
          <option value="bajo">Poca existencia (≤ 5)</option>
          <option value="agotado">Agotados (0)</option>
        </select>
      </div>
    </div>

    {#if tab === 'productos'}
      {#if productosVis.length === 0}
        <EstadoVacio
          titulo="Sin productos en esta vista"
          descripcion="Prueba limpiar los filtros o registra un producto nuevo."
          ctaTexto={t('accion_limpiar_filtros')}
          alPulsar={() => {
            filtro = 'todos';
            busqueda = '';
          }}
        />
      {:else}
        <div class="mvx-table-wrap">
          <table class="mvx-table">
            <thead>
              <tr>
                <th>Producto</th>
                <th>Categoría</th>
                <th>Estado</th>
                <th class="mvx-num-col">{t('inventario_stock_actual')}</th>
                <th class="mvx-num-col">Costo unit.</th>
                <th class="mvx-num-col">Valor costo</th>
                <th class="mvx-num-col">Valor venta</th>
              </tr>
            </thead>
            <tbody>
              {#each productosVis as p (p.id)}
                {@const agotado = p.cantidad_milesimas <= 0}
                {@const bajo = !agotado && p.cantidad_milesimas <= UMBRAL_BAJO}
                <tr>
                  <td><strong>{p.nombre}</strong></td>
                  <td>{p.categoria}</td>
                  <td>
                    <span
                      class={`mvx-pill ${agotado ? 'mvx-pill-error' : bajo ? 'mvx-pill-advertencia' : 'mvx-pill-exito'}`}
                    >
                      {agotado
                        ? t('inventario_sin_stock')
                        : bajo
                          ? t('inventario_stock_bajo')
                          : 'Óptimo'}
                    </span>
                  </td>
                  <td class="mvx-num-col">{formatearCantidad(p.cantidad_milesimas)}</td>
                  <td class="mvx-num-col">{formatearCup(p.precio_costo_centavos)}</td>
                  <td class="mvx-num-col">
                    {formatearCup(
                      multiplicarCupPorMilesimas(p.precio_costo_centavos, p.cantidad_milesimas),
                    )}
                  </td>
                  <td class="mvx-num-col">
                    <strong>
                      {formatearCup(
                        multiplicarCupPorMilesimas(p.precio_venta_centavos, p.cantidad_milesimas),
                      )}
                    </strong>
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    {:else if insumosVis.length === 0}
      <EstadoVacio
        titulo="Sin insumos en esta vista"
        descripcion="Registra tus materias primas desde el módulo de Insumos."
        ctaTexto="Ir a Insumos"
        alPulsar={() => app.navegar('insumos')}
      />
    {:else}
      <div class="mvx-table-wrap">
        <table class="mvx-table">
          <thead>
            <tr>
              <th>Insumo</th>
              <th>Estado</th>
              <th class="mvx-num-col">{t('inventario_stock_actual')}</th>
              <th class="mvx-num-col">Costo unit.</th>
              <th class="mvx-num-col">Valor total</th>
            </tr>
          </thead>
          <tbody>
            {#each insumosVis as ins (ins.id)}
              {@const agotado = ins.cantidad_milesimas <= 0}
              {@const bajo = !agotado && ins.cantidad_milesimas <= UMBRAL_BAJO}
              <tr>
                <td><strong>{ins.nombre}</strong></td>
                <td>
                  <span
                    class={`mvx-pill ${agotado ? 'mvx-pill-error' : bajo ? 'mvx-pill-advertencia' : 'mvx-pill-exito'}`}
                  >
                    {agotado ? t('inventario_sin_stock') : bajo ? t('inventario_stock_bajo') : 'Óptimo'}
                  </span>
                </td>
                <td class="mvx-num-col">{formatearCantidad(ins.cantidad_milesimas)} {ins.unidad}</td>
                <td class="mvx-num-col">{formatearCup(ins.costo_centavos)}</td>
                <td class="mvx-num-col">
                  <strong>
                    {formatearCup(multiplicarCupPorMilesimas(ins.costo_centavos, ins.cantidad_milesimas))}
                  </strong>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}
</section>
