<script lang="ts">
  // MOD-01 — Inicio / Dashboard (KPIs del local activo o vista consolidada multi-local UI-06).
  import { app } from '@/lib/estado.svelte';
  import { t } from '@/lib/i18n';
  import { formatearCantidad, formatearCup, formatearFechaHora } from '@/lib/formato';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import EstadoVacio from '@/componentes/EstadoVacio.svelte';
  import Icono from '@/componentes/Icono.svelte';

  const STOCK_BAJO_UMBRAL = 5000; // 5 unidades (en milésimas)

  let periodos: Array<{ dias: 1 | 7 | 30 | 365; etiqueta: string }> = [
    { dias: 1, etiqueta: 'Hoy' },
    { dias: 7, etiqueta: '7 días' },
    { dias: 30, etiqueta: '30 días' },
    { dias: 365, etiqueta: 'Año' },
  ];

  let ventasTotalCentavos = $derived(
    app.esVistaConsolidada
      ? (app.consolidado?.ventas_total_centavos ?? 0)
      : (app.resumen?.ventas_total_centavos ?? 0),
  );
  let ventasEfectivoCentavos = $derived(
    app.esVistaConsolidada
      ? (app.consolidado?.ventas_efectivo_centavos ?? 0)
      : (app.resumen?.ventas_efectivo_centavos ?? 0),
  );
  let ventasTransfCentavos = $derived(
    app.esVistaConsolidada
      ? (app.consolidado?.ventas_transferencia_centavos ?? 0)
      : (app.resumen?.ventas_transferencia_centavos ?? 0),
  );
  let cantidadVentas = $derived(
    app.esVistaConsolidada
      ? (app.consolidado?.cantidad_ventas ?? 0)
      : (app.resumen?.cantidad_ventas ?? 0),
  );
  let valorInventarioCosto = $derived(
    app.esVistaConsolidada
      ? (app.consolidado?.valor_inventario_costo_centavos ?? 0)
      : (app.resumen?.valor_inventario_costo_centavos ?? 0),
  );
  let valorInventarioVenta = $derived(
    app.esVistaConsolidada
      ? (app.consolidado?.valor_inventario_venta_centavos ?? 0)
      : (app.resumen?.valor_inventario_venta_centavos ?? 0),
  );

  let alertasStockBajo = $derived(
    app.productos.filter((p) => p.activo && p.cantidad_milesimas <= STOCK_BAJO_UMBRAL).length,
  );
  let pendientesConfirmar = $derived(
    app.turnos.filter((tr) => tr.estado === 'PendienteConfirmacionCierre').length,
  );
  let ultimasVentas = $derived(app.ventas.slice(0, 6));
</script>

<section class="mvx-stack" data-testid="vista-inicio">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">
        {#if app.esVistaConsolidada}
          Resumen consolidado
        {:else if app.localOperativo}
          {app.localOperativo.nombre}
        {:else}
          {t('nav_inicio')}
        {/if}
      </h1>
      <p class="mvx-sub">
        {#if app.esVistaConsolidada}
          Vista global de {app.consolidado?.por_local.length ?? 0} locales activos (cálculos exactos en CUP desde Rust).
        {:else if app.localOperativo?.direccion}
          {app.localOperativo.direccion} · Operación 100 % local en CUP
        {:else}
          {t('app_subtitulo')}
        {/if}
      </p>
    </div>

    <div class="mvx-row">
      <div class="mvx-row" role="group" aria-label="Período del resumen">
        {#each periodos as p (p.dias)}
          <button
            type="button"
            class="mvx-chip"
            aria-pressed={app.periodoDias === p.dias}
            onclick={() => app.cambiarPeriodo(p.dias)}
          >
            {p.etiqueta}
          </button>
        {/each}
      </div>
      {#if !app.esVistaConsolidada && app.localOperativo}
        <button
          type="button"
          class="mvx-btn mvx-btn-primario"
          onclick={() => app.navegar('venta')}
          data-testid="cta-nueva-venta"
        >
          <Icono nombre="venta" tamano={18} />
          Ir a vender
        </button>
      {/if}
    </div>
  </div>

  {#if !app.esVistaConsolidada && !app.turnoAbierto && app.localOperativo}
    <EstadoBanner
      tipo="advertencia"
      titulo="Sin turno abierto en este local"
      mensaje={t('turno_requerido')}
      accionTexto={t('accion_abrir_turno')}
      alAccionar={() => app.navegar('turno')}
    />
  {/if}

  {#if app.esPrincipal && pendientesConfirmar > 0}
    <EstadoBanner
      tipo="info"
      titulo={`${pendientesConfirmar} cierre(s) de turno pendiente(s) de confirmación`}
      mensaje="Una caja secundaria cerró turno sin conexión. Revisa el arqueo en Turno y caja."
      accionTexto="Ver turnos"
      alAccionar={() => app.navegar('turno')}
    />
  {/if}

  {#if app.locales.filter((l) => l.activo).length === 0}
    <EstadoVacio
      titulo="Todavía no tienes locales configurados"
      descripcion="Crea tu primer local o abre el asistente de bienvenida para comenzar a vender."
      ctaTexto="Crear primer local"
      alPulsar={() => app.navegar('locales')}
    />
  {:else}
    <!-- Hero KPI único y sereno + desglose efectivo/transferencia -->
    <div class="mvx-card-elevada hero-card">
      <div class="mvx-stack-sm">
        <span class="mvx-sub">
          {app.esVistaConsolidada
            ? `Ventas consolidadas (${app.periodoDias === 1 ? 'hoy' : `últimos ${app.periodoDias} días`})`
            : `Ventas del local (${app.periodoDias === 1 ? 'hoy' : `últimos ${app.periodoDias} días`})`}
        </span>
        <p class="mvx-hero-monto" data-testid="kpi-ventas-total">
          {formatearCup(ventasTotalCentavos)}
        </p>
        <span class="mvx-pie mvx-numeral">
          {cantidadVentas} venta(s) · Exactitud entera en centavos CUP
        </span>
      </div>
      <div class="hero-split">
        <div class="hero-subitem">
          <span class="mvx-pie">{t('venta_metodo_efectivo')}</span>
          <strong class="mvx-numeral">{formatearCup(ventasEfectivoCentavos)}</strong>
        </div>
        <div class="hero-subitem">
          <span class="mvx-pie">{t('venta_metodo_transferencia')}</span>
          <strong class="mvx-numeral">{formatearCup(ventasTransfCentavos)}</strong>
        </div>
      </div>
    </div>

    <div class="mvx-grid-kpi">
      <article class="mvx-card-compact mvx-stack-sm">
        <span class="mvx-pie">Turno de caja</span>
        <strong class="mvx-h3">
          {#if app.esVistaConsolidada}
            {app.consolidado?.turnos_abiertos ?? 0} / {app.consolidado?.por_local.length ?? 0} abiertos
          {:else if app.turnoAbierto}
            {t('turno_abierto')}
          {:else}
            {t('turno_cerrado')}
          {/if}
        </strong>
        <span class="mvx-pie mvx-numeral">
          {#if !app.esVistaConsolidada && app.turnoAbierto}
            Fondo: {formatearCup(app.turnoAbierto.fondo_inicial_centavos)}
          {:else}
            Control IPV por billetes CUP
          {/if}
        </span>
      </article>

      <article class="mvx-card-compact mvx-stack-sm">
        <span class="mvx-pie">Inventario al costo</span>
        <strong class="mvx-h3 mvx-numeral">{formatearCup(valorInventarioCosto)}</strong>
        <span class="mvx-pie mvx-numeral">
          Precio venta: {formatearCup(valorInventarioVenta)}
        </span>
      </article>

      <article class="mvx-card-compact mvx-stack-sm">
        <span class="mvx-pie">Productos activos</span>
        <strong class="mvx-h3 mvx-numeral">
          {app.esVistaConsolidada
            ? (app.consolidado?.productos_activos ?? 0)
            : (app.resumen?.productos_activos ?? app.productos.length)}
        </strong>
        <span class="mvx-pie mvx-numeral">
          {#if app.esVistaConsolidada}
            Existencias: {formatearCantidad(app.consolidado?.stock_total_milesimas ?? 0)}
          {:else}
            {alertasStockBajo} con poca existencia (≤ 5)
          {/if}
        </span>
      </article>

      <article class="mvx-card-compact mvx-stack-sm">
        <span class="mvx-pie">Órdenes retenidas</span>
        <strong class="mvx-h3 mvx-numeral">{app.ordenesRetenidas.length}</strong>
        <span class="mvx-pie">En espera en mostrador</span>
      </article>
    </div>

    {#if app.esVistaConsolidada && app.consolidado}
      <section class="mvx-card mvx-stack" data-testid="tabla-consolidado">
        <div class="mvx-between">
          <h2 class="mvx-h2">Desglose por local</h2>
          <span class="mvx-pie">Pulsa «Entrar» para operar en un local específico</span>
        </div>
        <div class="mvx-table-wrap">
          <table class="mvx-table">
            <thead>
              <tr>
                <th>Local</th>
                <th>Turno</th>
                <th class="mvx-num-col">Productos</th>
                <th class="mvx-num-col">Inv. costo</th>
                <th class="mvx-num-col">Ventas</th>
                <th class="mvx-num-col">Total vendido</th>
                <th></th>
              </tr>
            </thead>
            <tbody>
              {#each app.consolidado.por_local as fila (fila.local_id)}
                <tr>
                  <td><strong>{fila.nombre}</strong></td>
                  <td>
                    {#if fila.tiene_turno_abierto}
                      <span class="mvx-pill mvx-pill-exito">Abierto</span>
                    {:else}
                      <span class="mvx-pill mvx-pill-neutro">Cerrado</span>
                    {/if}
                  </td>
                  <td class="mvx-num-col">{fila.productos_activos}</td>
                  <td class="mvx-num-col">{formatearCup(fila.valor_inventario_costo_centavos)}</td>
                  <td class="mvx-num-col">{fila.cantidad_ventas}</td>
                  <td class="mvx-num-col"><strong>{formatearCup(fila.ventas_total_centavos)}</strong></td>
                  <td class="mvx-num-col">
                    <button
                      type="button"
                      class="mvx-btn mvx-btn-tonal"
                      onclick={() => app.seleccionarLocal(fila.local_id)}
                    >
                      Entrar
                    </button>
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </section>
    {:else}
      <section class="mvx-card mvx-stack">
        <div class="mvx-between">
          <h2 class="mvx-h2">Últimas ventas</h2>
          <div class="mvx-row">
            <button type="button" class="mvx-btn" onclick={() => (app.onboardingAbierto = true)}>
              Asistente inicial
            </button>
            <button type="button" class="mvx-btn" onclick={() => app.navegar('registros')}>
              Ver registros
            </button>
          </div>
        </div>
        {#if ultimasVentas.length === 0}
          <EstadoVacio
            titulo="Aún no hay ventas en este local"
            descripcion="Cuando registres tu primer cobro aparecerá aquí con su método de pago y ganancia bruta."
            ctaTexto="Ir a Venta"
            alPulsar={() => app.navegar('venta')}
          />
        {:else}
          <div class="mvx-table-wrap">
            <table class="mvx-table">
              <thead>
                <tr>
                  <th>Fecha</th>
                  <th>Vendedor</th>
                  <th>Ítems</th>
                  <th>Método</th>
                  <th class="mvx-num-col">Ganancia</th>
                  <th class="mvx-num-col">Total</th>
                </tr>
              </thead>
              <tbody>
                {#each ultimasVentas as venta (venta.id)}
                  <tr>
                    <td>{formatearFechaHora(venta.fecha_ms)}</td>
                    <td>{venta.vendedor}</td>
                    <td class="mvx-numeral">{venta.detalles.length} línea(s)</td>
                    <td>
                      {#if venta.metodo_pago === 'Efectivo'}
                        <span class="mvx-pill mvx-pill-neutro">Efectivo</span>
                      {:else}
                        <span class="mvx-pill mvx-pill-info">
                          {venta.metodo_pago.Transferencia.canal ?? 'Transferencia'} · {venta.metodo_pago.Transferencia.numero_transaccion}
                        </span>
                      {/if}
                    </td>
                    <td class="mvx-num-col">{formatearCup(venta.ganancia_bruta_centavos)}</td>
                    <td class="mvx-num-col"><strong>{formatearCup(venta.total_centavos)}</strong></td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      </section>
    {/if}
  {/if}
</section>

<style>
  .hero-card {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--mvx-espacio-lg);
  }
  .hero-split {
    display: flex;
    gap: var(--mvx-espacio-xl);
    flex-wrap: wrap;
    padding-left: var(--mvx-espacio-lg);
    border-left: 1px solid var(--mvx-color-borde-sutil);
  }
  .hero-subitem {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: var(--mvx-texto-titulo-tamano);
  }
</style>
