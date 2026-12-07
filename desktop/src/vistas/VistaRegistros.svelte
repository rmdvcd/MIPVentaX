<script lang="ts">
  // MOD-09 / MOD-10 — Registros, historial de ventas, exportación CSV local y bitácora de auditoría.
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import { formatearCantidad, formatearCup, formatearFechaHora } from '@/lib/formato';
  import type { VentaDto } from '@/lib/tipos';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import EstadoVacio from '@/componentes/EstadoVacio.svelte';
  import Icono from '@/componentes/Icono.svelte';

  let tab = $state<'ventas' | 'clientes' | 'auditoria'>('ventas');
  let filtroMetodo = $state<'todos' | 'efectivo' | 'transferencia'>('todos');
  let busqueda = $state('');
  let ventaDetalle = $state<VentaDto | null>(null);

  // Nuevo cliente fijo
  let cliNombre = $state('');
  let cliCi = $state('');
  let cliTel = $state('');
  let guardandoCli = $state(false);

  let ventasFiltradas = $derived.by(() => {
    const q = busqueda.trim().toLowerCase();
    return app.ventas.filter((v) => {
      if (filtroMetodo === 'efectivo' && v.metodo_pago !== 'Efectivo') return false;
      if (filtroMetodo === 'transferencia' && v.metodo_pago === 'Efectivo') return false;
      if (!q) return true;
      const ref =
        v.metodo_pago === 'Efectivo' ? '' : v.metodo_pago.Transferencia.numero_transaccion;
      return (
        v.vendedor.toLowerCase().includes(q) ||
        ref.toLowerCase().includes(q) ||
        v.detalles.some((d) => d.nombre.toLowerCase().includes(q))
      );
    });
  });

  let sumaFiltrada = $derived(ventasFiltradas.reduce((a, v) => a + v.total_centavos, 0));
  let gananciaFiltrada = $derived(
    ventasFiltradas.reduce((a, v) => a + v.ganancia_bruta_centavos, 0),
  );

  function exportarCsv(): void {
    const esc = (s: string) => `"${s.replaceAll('"', '""')}"`;
    const filas = [
      ['id', 'fecha_cuba', 'vendedor', 'metodo', 'referencia', 'total_cup', 'ganancia_cup'].join(','),
      ...ventasFiltradas.map((v) => {
        const metodo =
          v.metodo_pago === 'Efectivo'
            ? 'Efectivo'
            : (v.metodo_pago.Transferencia.canal ?? 'Transferencia');
        const ref =
          v.metodo_pago === 'Efectivo' ? '' : v.metodo_pago.Transferencia.numero_transaccion;
        return [
          esc(v.id),
          esc(formatearFechaHora(v.fecha_ms)),
          esc(v.vendedor),
          esc(metodo),
          esc(ref),
          (v.total_centavos / 100).toFixed(2),
          (v.ganancia_bruta_centavos / 100).toFixed(2),
        ].join(',');
      }),
    ];
    const blob = new Blob([filas.join('\n')], { type: 'text/csv;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `mipventax-ventas-${app.localOperativo?.nombre.toLowerCase().replace(/\s+/g, '-') ?? 'local'}.csv`;
    a.click();
    URL.revokeObjectURL(url);
    app.notificar('exito', 'CSV exportado', `${ventasFiltradas.length} venta(s) exportada(s).`);
  }

  async function agregarCliente(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!app.localOperativoId) return;
    guardandoCli = true;
    try {
      const cli = await api.crearCliente({
        local_id: app.localOperativoId,
        nombre: cliNombre.trim(),
        ci: cliCi.trim(),
        telefono: cliTel.trim() || null,
      });
      cliNombre = '';
      cliCi = '';
      cliTel = '';
      await app.cargarDatosLocal();
      app.notificar('exito', 'Cliente fijo guardado', cli.nombre);
    } catch (err) {
      app.notificarError(err);
    } finally {
      guardandoCli = false;
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-registros">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_registros')}</h1>
      <p class="mvx-sub">
        Historial inmutable de ventas, directorio de clientes fijos (CI 11 dígitos) y auditoría.
      </p>
    </div>
    {#if tab === 'ventas' && ventasFiltradas.length > 0}
      <button type="button" class="mvx-btn" onclick={exportarCsv}>
        <Icono nombre="descargar" tamano={16} />
        Exportar CSV
      </button>
    {/if}
  </div>

  {#if app.esVistaConsolidada}
    <EstadoBanner
      tipo="info"
      titulo="Vista consolidada"
      mensaje="Selecciona un local específico en la cabecera para revisar su detalle de ventas y auditoría."
    />
  {:else}
    <div class="mvx-row" role="tablist" aria-label="Tipo de registro">
      <button
        type="button"
        role="tab"
        class="mvx-chip"
        aria-selected={tab === 'ventas'}
        onclick={() => (tab = 'ventas')}
      >
        Ventas ({app.ventas.length})
      </button>
      <button
        type="button"
        role="tab"
        class="mvx-chip"
        aria-selected={tab === 'clientes'}
        onclick={() => (tab = 'clientes')}
      >
        Clientes fijos ({app.clientes.length})
      </button>
      <button
        type="button"
        role="tab"
        class="mvx-chip"
        aria-selected={tab === 'auditoria'}
        onclick={() => (tab = 'auditoria')}
      >
        Auditoría ({app.auditoria.length})
      </button>
    </div>

    {#if tab === 'ventas'}
      <div class="mvx-card-compact mvx-between">
        <div class="mvx-row">
          <input
            type="search"
            class="mvx-input"
            style="width: 260px;"
            placeholder="Buscar producto, vendedor o ref…"
            bind:value={busqueda}
            aria-label="Buscar ventas"
          />
          <select class="mvx-select" style="width:auto;" bind:value={filtroMetodo} aria-label="Filtrar por método">
            <option value="todos">Todos los métodos</option>
            <option value="efectivo">Solo efectivo</option>
            <option value="transferencia">Solo transferencia</option>
          </select>
        </div>
        <div class="mvx-row mvx-pie mvx-numeral">
          <span>Total: <strong>{formatearCup(sumaFiltrada)}</strong></span>
          <span>·</span>
          <span>Ganancia bruta: <strong>{formatearCup(gananciaFiltrada)}</strong></span>
        </div>
      </div>

      {#if ventasFiltradas.length === 0}
        <EstadoVacio
          titulo="Sin ventas coincidentes"
          descripcion="Cambia los filtros o registra una venta nueva."
        />
      {:else}
        <div class="mvx-table-wrap">
          <table class="mvx-table">
            <thead>
              <tr>
                <th>Fecha</th>
                <th>Vendedor</th>
                <th>Método / Ref.</th>
                <th class="mvx-num-col">Líneas</th>
                <th class="mvx-num-col">Ganancia</th>
                <th class="mvx-num-col">Total</th>
                <th></th>
              </tr>
            </thead>
            <tbody>
              {#each ventasFiltradas as v (v.id)}
                <tr>
                  <td>{formatearFechaHora(v.fecha_ms)}</td>
                  <td>{v.vendedor}</td>
                  <td>
                    {#if v.metodo_pago === 'Efectivo'}
                      <span class="mvx-pill mvx-pill-neutro">Efectivo</span>
                    {:else}
                      <span class="mvx-pill mvx-pill-info">
                        {v.metodo_pago.Transferencia.canal ?? 'Transferencia'} · {v.metodo_pago.Transferencia.numero_transaccion}
                      </span>
                    {/if}
                  </td>
                  <td class="mvx-num-col">{v.detalles.length}</td>
                  <td class="mvx-num-col">{formatearCup(v.ganancia_bruta_centavos)}</td>
                  <td class="mvx-num-col"><strong>{formatearCup(v.total_centavos)}</strong></td>
                  <td class="mvx-num-col">
                    <button type="button" class="mvx-btn" onclick={() => (ventaDetalle = v)}>
                      Detalle
                    </button>
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    {:else if tab === 'clientes'}
      <form class="mvx-card mvx-stack" onsubmit={agregarCliente}>
        <h2 class="mvx-h3">Registrar cliente fijo</h2>
        <div class="mvx-form-grid">
          <div class="mvx-field">
            <label for="cl-nom">Nombre completo *</label>
            <input id="cl-nom" class="mvx-input" required placeholder="Ej. Laura Pérez" bind:value={cliNombre} />
          </div>
          <div class="mvx-field">
            <label for="cl-ci">{t('cliente_ci_etiqueta')} *</label>
            <input
              id="cl-ci"
              class="mvx-input mvx-mono"
              maxlength="11"
              required
              placeholder={t('cliente_ci_ejemplo')}
              bind:value={cliCi}
            />
          </div>
          <div class="mvx-field">
            <label for="cl-tel">Teléfono (opcional)</label>
            <input
              id="cl-tel"
              class="mvx-input mvx-mono"
              placeholder={t('cliente_telefono_ejemplo')}
              bind:value={cliTel}
            />
          </div>
          <button type="submit" class="mvx-btn mvx-btn-primario" disabled={guardandoCli}>
            {guardandoCli ? 'Guardando…' : t('accion_agregar')}
          </button>
        </div>
      </form>

      {#if app.clientes.length === 0}
        <EstadoVacio
          titulo="Sin clientes fijos"
          descripcion="Guarda clientes frecuentes con su carnet de identidad (validado en Rust)."
        />
      {:else}
        <div class="mvx-table-wrap">
          <table class="mvx-table">
            <thead>
              <tr>
                <th>Nombre</th>
                <th>CI</th>
                <th>Teléfono</th>
              </tr>
            </thead>
            <tbody>
              {#each app.clientes as c (c.id)}
                <tr>
                  <td><strong>{c.nombre}</strong></td>
                  <td class="mvx-mono">{c.ci}</td>
                  <td class="mvx-mono">{c.telefono ?? '—'}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    {:else if app.auditoria.length === 0}
      <EstadoVacio
        titulo="Sin eventos de auditoría aún"
        descripcion="Los cambios de precios, ventas, turnos y respaldos se registran automáticamente aquí."
      />
    {:else}
      <div class="mvx-table-wrap">
        <table class="mvx-table">
          <thead>
            <tr>
              <th>Fecha</th>
              <th>Entidad</th>
              <th>Acción</th>
              <th>Autor</th>
              <th>Referencia</th>
            </tr>
          </thead>
          <tbody>
            {#each app.auditoria as r (r.id)}
              <tr>
                <td>{formatearFechaHora(r.fecha_ms)}</td>
                <td><span class="mvx-pill mvx-pill-neutro">{r.entidad}</span></td>
                <td><strong>{r.accion}</strong></td>
                <td>{r.autor}</td>
                <td class="mvx-mono mvx-pie">{r.entidad_id.slice(0, 12)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}
</section>

{#if ventaDetalle}
  <div class="mvx-backdrop" role="presentation">
    <div class="mvx-modal" role="dialog" aria-modal="true" aria-labelledby="vdet-titulo">
      <div class="mvx-between">
        <h2 id="vdet-titulo" class="mvx-h2">Comprobante {ventaDetalle.id.slice(0, 8)}</h2>
        <button type="button" class="mvx-btn" onclick={() => (ventaDetalle = null)}>
          {t('accion_cerrar')}
        </button>
      </div>
      <p class="mvx-sub">
        {formatearFechaHora(ventaDetalle.fecha_ms)} · Atendió: {ventaDetalle.vendedor}
      </p>
      <div class="mvx-table-wrap">
        <table class="mvx-table">
          <thead>
            <tr>
              <th>Producto</th>
              <th class="mvx-num-col">Cant.</th>
              <th class="mvx-num-col">P. unit.</th>
              <th class="mvx-num-col">Subtotal</th>
            </tr>
          </thead>
          <tbody>
            {#each ventaDetalle.detalles as d (d.producto_id)}
              <tr>
                <td>{d.nombre}</td>
                <td class="mvx-num-col">{formatearCantidad(d.cantidad_milesimas)}</td>
                <td class="mvx-num-col">{formatearCup(d.precio_unitario_centavos)}</td>
                <td class="mvx-num-col"><strong>{formatearCup(d.subtotal_centavos)}</strong></td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <div class="mvx-between">
        <span class="mvx-pie">
          Ganancia bruta: <strong class="mvx-numeral">{formatearCup(ventaDetalle.ganancia_bruta_centavos)}</strong>
        </span>
        <strong class="mvx-h3 mvx-numeral">Total: {formatearCup(ventaDetalle.total_centavos)}</strong>
      </div>
    </div>
  </div>
{/if}
