<script lang="ts">
  // MOD-02 / UI-03 — Venta POS (split 68% catálogo / 32% carrito, tarjetas >=112px,
  // idempotencia `operacion_id`, efectivo con billetes rápidos + Transfermóvil/EnZona
  // con parser de SMS offline, órdenes retenidas, cliente fijo con CI y recibo imprimible).
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import {
    extraerDatosSmsCuba,
    formatearCantidad,
    formatearCup,
    formatearFechaHora,
    generarUuidV4,
    multiplicarCupPorMilesimas,
    parsearCupEntero,
  } from '@/lib/formato';
  import type { MetodoPagoDto, VentaDto } from '@/lib/tipos';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import EstadoVacio from '@/componentes/EstadoVacio.svelte';
  import Icono from '@/componentes/Icono.svelte';
  import QrLocal from '@/componentes/QrLocal.svelte';

  const STOCK_BAJO_UMBRAL = 5000;
  const billetesRapidos = [20, 50, 100, 200, 500, 1000];

  let busqueda = $state('');
  let categoriaSel = $state('Todas');
  let metodo = $state<'efectivo' | 'transferencia'>('efectivo');
  let efectivoRecibidoTexto = $state('');
  let canal = $state<'Transfermóvil' | 'EnZona'>('Transfermóvil');
  let numTransaccion = $state('');
  let telefonoOrigen = $state('');
  let smsPegado = $state('');
  let mostrarQr = $state(false);
  let cobrando = $state(false);
  let recibo = $state<VentaDto | null>(null);

  // Alta rápida de cliente fijo (CI 11 dígitos)
  let mostrandoNuevoCliente = $state(false);
  let cliNombre = $state('');
  let cliCi = $state('');
  let cliTel = $state('');

  let categorias = $derived.by(() => {
    const set = new Set<string>();
    for (const p of app.productos) {
      if (p.activo && p.categoria) set.add(p.categoria);
    }
    return ['Todas', ...Array.from(set).sort((a, b) => a.localeCompare(b, 'es'))];
  });

  let productosFiltrados = $derived.by(() => {
    const q = busqueda.trim().toLowerCase();
    return app.productos.filter((p) => {
      if (!p.activo) return false;
      if (categoriaSel !== 'Todas' && p.categoria !== categoriaSel) return false;
      if (!q) return true;
      return (
        p.nombre.toLowerCase().includes(q) ||
        p.categoria.toLowerCase().includes(q) ||
        (p.codigo_barras ?? '').toLowerCase().includes(q)
      );
    });
  });

  let totalCentavos = $derived(app.subtotalCarritoCentavos);

  let efectivoRecibidoCentavos = $derived.by(() => {
    if (metodo !== 'efectivo') return 0;
    const parsed = parsearCupEntero(efectivoRecibidoTexto);
    return parsed === null ? totalCentavos : parsed;
  });

  let vueltoCentavos = $derived(
    metodo === 'efectivo' ? Math.max(0, efectivoRecibidoCentavos - totalCentavos) : 0,
  );

  let faltanteEfectivo = $derived(
    metodo === 'efectivo' && efectivoRecibidoTexto.trim() !== ''
      ? Math.max(0, totalCentavos - efectivoRecibidoCentavos)
      : 0,
  );

  let puedeCobrar = $derived(
    !app.esVistaConsolidada &&
      !!app.localOperativoId &&
      !!app.turnoAbierto &&
      !app.licenciaBloqueada &&
      app.carrito.length > 0 &&
      faltanteEfectivo === 0,
  );

  let tarjetaActiva = $derived(app.tarjetas[0] ?? null);
  let telefonoActivo = $derived(app.telefonos[0] ?? null);

  function aplicarSms(): void {
    const res = extraerDatosSmsCuba(smsPegado);
    if (!res.numero && !res.canal && !res.telefono) {
      app.notificar(
        'advertencia',
        'No se detectó referencia en el SMS',
        'Pega un SMS de Transfermóvil o EnZona o escribe el número de transacción manualmente.',
      );
      return;
    }
    if (res.canal) canal = res.canal;
    if (res.numero) numTransaccion = res.numero;
    if (res.telefono) telefonoOrigen = res.telefono;
    app.notificar(
      'info',
      'SMS procesado sin conexión',
      `Canal: ${res.canal ?? canal}${res.numero ? ` · Ref: ${res.numero}` : ''}`,
    );
  }

  async function guardarCliente(): Promise<void> {
    if (!app.localOperativoId) return;
    if (!cliNombre.trim()) {
      app.notificar('error', 'Nombre requerido', 'Escribe el nombre completo del cliente.');
      return;
    }
    try {
      const creado = await api.crearCliente({
        local_id: app.localOperativoId,
        nombre: cliNombre.trim(),
        ci: cliCi.trim(),
        telefono: cliTel.trim() || null,
      });
      await app.cargarDatosLocal();
      app.clienteCarritoId = creado.id;
      cliNombre = '';
      cliCi = '';
      cliTel = '';
      mostrandoNuevoCliente = false;
      app.notificar('exito', 'Cliente fijo registrado', creado.nombre);
    } catch (e) {
      app.notificarError(e);
    }
  }

  async function cobrar(): Promise<void> {
    if (!app.localOperativoId || !app.turnoAbierto) {
      app.notificar('advertencia', 'Turno requerido', t('turno_requerido'));
      return;
    }
    if (app.carrito.length === 0) return;

    let metodoPago: MetodoPagoDto = 'Efectivo';
    if (metodo === 'transferencia') {
      if (!numTransaccion.trim()) {
        app.notificar(
          'advertencia',
          'Referencia obligatoria',
          t('error_transferencia_sin_referencia'),
        );
        return;
      }
      metodoPago = {
        Transferencia: {
          numero_transaccion: numTransaccion.trim(),
          canal,
          telefono_origen: telefonoOrigen.trim() || null,
        },
      };
    }

    const vendedor = app.perfil
      ? `${app.perfil.nombre} ${app.perfil.apellidos}`.trim() || 'Mostrador'
      : 'Mostrador';

    cobrando = true;
    try {
      const venta = await api.registrarVenta({
        operacion_id: generarUuidV4(),
        local_id: app.localOperativoId,
        turno_id: app.turnoAbierto.id,
        metodo_pago: metodoPago,
        lineas: app.carrito.map((item) => ({
          producto_id: item.producto_id,
          cantidad_milesimas: item.cantidad_milesimas,
          precio_unitario_centavos: item.precio_unitario_centavos,
        })),
        cliente_fijo_id: app.clienteCarritoId,
        vendedor,
      });
      recibo = venta;
      app.limpiarCarrito();
      efectivoRecibidoTexto = '';
      numTransaccion = '';
      telefonoOrigen = '';
      smsPegado = '';
      mostrarQr = false;
      await app.cargarDatosLocal();
      app.notificar(
        'exito',
        t('venta_registrada', { total: formatearCup(venta.total_centavos) }),
        venta.metodo_pago === 'Efectivo'
          ? 'Pago en efectivo · Inventario actualizado.'
          : `${venta.metodo_pago.Transferencia.canal ?? 'Transferencia'} · Ref ${venta.metodo_pago.Transferencia.numero_transaccion}`,
      );
    } catch (e) {
      app.notificarError(e);
    } finally {
      cobrando = false;
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-venta">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_venta')}</h1>
      <p class="mvx-sub">
        Mostrador táctil (68 % catálogo / 32 % carrito) · Descuento automático de existencias en Rust.
      </p>
    </div>

    {#if app.ordenesRetenidas.length > 0}
      <div class="mvx-row" aria-label="Órdenes retenidas">
        <span class="mvx-pie">Retenidas:</span>
        {#each app.ordenesRetenidas as ord (ord.id)}
          <span class="mvx-pill mvx-pill-info">
            <button
              type="button"
              class="link-btn"
              onclick={() => app.recuperarOrden(ord.id)}
            >
              {ord.etiqueta} ({ord.items.length})
            </button>
            <button
              type="button"
              class="link-btn"
              aria-label={`Descartar ${ord.etiqueta}`}
              onclick={() => app.eliminarOrdenRetenida(ord.id)}
            >
              ×
            </button>
          </span>
        {/each}
      </div>
    {/if}
  </div>

  {#if app.esVistaConsolidada}
    <EstadoBanner
      tipo="info"
      titulo="Vista consolidada activa"
      mensaje="Selecciona un local específico en la cabecera para registrar ventas."
    />
  {:else if !app.turnoAbierto}
    <EstadoBanner
      tipo="advertencia"
      titulo={t('turno_cerrado')}
      mensaje={t('turno_requerido')}
      accionTexto={t('accion_abrir_turno')}
      alAccionar={() => app.navegar('turno')}
    />
  {/if}

  <div class="mvx-pos-split">
    <!-- 68%: Catálogo -->
    <div class="mvx-stack">
      <div class="mvx-card-compact mvx-stack-sm">
        <label for="pos-buscar" class="sr-only">{t('accion_buscar')}</label>
        <input
          id="pos-buscar"
          type="search"
          class="mvx-input"
          placeholder="Buscar por nombre, categoría o escanear código de barras…"
          bind:value={busqueda}
          data-testid="pos-busqueda"
        />
        {#if categorias.length > 2}
          <div class="mvx-row" role="group" aria-label="Filtrar por categoría">
            {#each categorias as cat (cat)}
              <button
                type="button"
                class="mvx-chip"
                aria-pressed={categoriaSel === cat}
                onclick={() => (categoriaSel = cat)}
              >
                {cat}
              </button>
            {/each}
          </div>
        {/if}
      </div>

      {#if productosFiltrados.length === 0}
        <EstadoVacio
          titulo="No hay productos que coincidan"
          descripcion="Cambia el filtro de búsqueda o registra nuevos productos en el local."
          ctaTexto="Ir a Productos"
          alPulsar={() => app.navegar('productos')}
        />
      {:else}
        <div class="mvx-pos-grid" data-testid="pos-catalogo">
          {#each productosFiltrados as prod (prod.id)}
            {@const agotado = prod.cantidad_milesimas <= 0}
            {@const bajo = !agotado && prod.cantidad_milesimas <= STOCK_BAJO_UMBRAL}
            <button
              type="button"
              class="mvx-pos-tile"
              disabled={agotado || app.esVistaConsolidada}
              data-testid={`pos-prod-${prod.id}`}
              onclick={() => app.agregarProductoAlCarrito(prod)}
            >
              <div class="mvx-between" style="width:100%">
                <span class="mvx-pie">{prod.categoria}</span>
                <span
                  class={`mvx-pill ${agotado ? 'mvx-pill-error' : bajo ? 'mvx-pill-advertencia' : 'mvx-pill-exito'}`}
                >
                  {agotado ? t('inventario_sin_stock') : formatearCantidad(prod.cantidad_milesimas)}
                </span>
              </div>
              <strong class="tile-nombre">{prod.nombre}</strong>
              <div class="mvx-between" style="width:100%">
                <span class="tile-precio mvx-numeral">
                  {formatearCup(prod.precio_venta_centavos)}
                </span>
                {#if prod.codigo_barras}
                  <span class="mvx-pie mvx-mono">{prod.codigo_barras.slice(-6)}</span>
                {/if}
              </div>
            </button>
          {/each}
        </div>
      {/if}
    </div>

    <!-- 32%: Carrito sticky -->
    <aside class="mvx-pos-cart" aria-label="Carrito de venta" data-testid="pos-carrito">
      <div class="mvx-between">
        <h2 class="mvx-h3">Carrito ({app.carrito.length})</h2>
        {#if app.carrito.length > 0}
          <div class="mvx-row">
            <button
              type="button"
              class="mvx-btn"
              onclick={() => app.retenerOrdenActual()}
              data-testid="btn-retener-orden"
            >
              <Icono nombre="pausa" tamano={14} />
              {t('accion_retener')}
            </button>
            <button
              type="button"
              class="mvx-btn mvx-btn-icono"
              aria-label="Vaciar carrito"
              onclick={() => app.limpiarCarrito()}
            >
              <Icono nombre="basura" tamano={16} />
            </button>
          </div>
        {/if}
      </div>

      {#if app.carrito.length === 0}
        <div class="mvx-stack-sm" style="text-align:center; padding: var(--mvx-espacio-lg) 0;">
          <strong>{t('venta_carrito_vacio')}</strong>
          <p class="mvx-pie">{t('venta_carrito_ayuda')}</p>
        </div>
      {:else}
        <ul class="cart-list">
          {#each app.carrito as item (item.producto_id)}
            {@const sub = multiplicarCupPorMilesimas(
              item.precio_unitario_centavos,
              item.cantidad_milesimas,
            )}
            <li class="cart-item">
              <div class="mvx-between">
                <strong>{item.nombre}</strong>
                <strong class="mvx-numeral">{formatearCup(sub)}</strong>
              </div>
              <div class="mvx-between">
                <span class="mvx-pie mvx-numeral">
                  {formatearCup(item.precio_unitario_centavos)} c/u
                </span>
                <div class="qty-controls">
                  <button
                    type="button"
                    class="mvx-btn qty-btn"
                    aria-label={`Restar 1 ${item.nombre}`}
                    onclick={() =>
                      app.fijarCantidadCarrito(item.producto_id, item.cantidad_milesimas - 1000)}
                  >
                    <Icono nombre="menos" tamano={14} />
                  </button>
                  <span class="mvx-numeral qty-val">{formatearCantidad(item.cantidad_milesimas)}</span>
                  <button
                    type="button"
                    class="mvx-btn qty-btn"
                    aria-label={`Sumar 1 ${item.nombre}`}
                    onclick={() =>
                      app.fijarCantidadCarrito(item.producto_id, item.cantidad_milesimas + 1000)}
                  >
                    <Icono nombre="mas" tamano={14} />
                  </button>
                </div>
              </div>
            </li>
          {/each}
        </ul>

        <!-- Cliente fijo -->
        <div class="mvx-stack-sm">
          <div class="mvx-between">
            <label for="pos-cliente" class="mvx-pie">Cliente fijo (opcional)</label>
            <button
              type="button"
              class="link-btn mvx-pie"
              onclick={() => (mostrandoNuevoCliente = !mostrandoNuevoCliente)}
            >
              {mostrandoNuevoCliente ? t('accion_cancelar') : '+ Nuevo cliente'}
            </button>
          </div>
          {#if mostrandoNuevoCliente}
            <div class="mvx-stack-sm mvx-card-compact">
              <input class="mvx-input" placeholder="Nombre completo *" bind:value={cliNombre} />
              <input
                class="mvx-input mvx-mono"
                maxlength="11"
                placeholder={t('cliente_ci_ejemplo')}
                bind:value={cliCi}
              />
              <input
                class="mvx-input mvx-mono"
                placeholder={t('cliente_telefono_ejemplo')}
                bind:value={cliTel}
              />
              <button type="button" class="mvx-btn mvx-btn-tonal" onclick={guardarCliente}>
                Guardar cliente
              </button>
            </div>
          {:else}
            <select
              id="pos-cliente"
              class="mvx-select"
              value={app.clienteCarritoId ?? ''}
              onchange={(e) => {
                app.clienteCarritoId = (e.currentTarget as HTMLSelectElement).value || null;
              }}
            >
              <option value="">Mostrador (sin cliente fijo)</option>
              {#each app.clientes as c (c.id)}
                <option value={c.id}>{c.nombre} · CI {c.ci}</option>
              {/each}
            </select>
          {/if}
        </div>

        <!-- Totales -->
        <div class="totales-box">
          <div class="mvx-between mvx-pie">
            <span>{t('venta_subtotal')}</span>
            <span class="mvx-numeral">{formatearCup(totalCentavos)}</span>
          </div>
          <div class="mvx-between total-final">
            <span>{t('venta_total')}</span>
            <strong class="mvx-numeral" data-testid="pos-total">
              {formatearCup(totalCentavos)}
            </strong>
          </div>
        </div>

        <!-- Método de pago -->
        <div class="mvx-stack-sm">
          <div class="mvx-row" role="group" aria-label="Método de pago">
            <button
              type="button"
              class="mvx-chip"
              aria-pressed={metodo === 'efectivo'}
              onclick={() => (metodo = 'efectivo')}
              data-testid="pago-efectivo"
            >
              {t('venta_metodo_efectivo')}
            </button>
            <button
              type="button"
              class="mvx-chip"
              aria-pressed={metodo === 'transferencia'}
              onclick={() => (metodo = 'transferencia')}
              data-testid="pago-transferencia"
            >
              {t('venta_metodo_transferencia')}
            </button>
          </div>

          {#if metodo === 'efectivo'}
            <div class="mvx-field">
              <label for="pos-efectivo">Efectivo recibido (CUP)</label>
              <input
                id="pos-efectivo"
                class="mvx-input mvx-numeral"
                inputmode="decimal"
                placeholder={formatearCup(totalCentavos, false)}
                bind:value={efectivoRecibidoTexto}
                data-testid="pos-efectivo-recibido"
              />
            </div>
            <div class="mvx-row">
              {#each billetesRapidos as b (b)}
                <button
                  type="button"
                  class="billete-btn mvx-numeral"
                  onclick={() => {
                    const actual = parsearCupEntero(efectivoRecibidoTexto) ?? 0;
                    const nuevo = actual + b * 100;
                    efectivoRecibidoTexto = `${Math.floor(nuevo / 100)}.${String(nuevo % 100).padStart(2, '0')}`;
                  }}
                >
                  +{b}
                </button>
              {/each}
              <button
                type="button"
                class="billete-btn"
                onclick={() => (efectivoRecibidoTexto = '')}
              >
                Exacto
              </button>
            </div>
            {#if vueltoCentavos > 0}
              <div class="mvx-pill mvx-pill-exito" style="justify-content:space-between; width:100%;">
                <span>{t('venta_cambio')}</span>
                <strong class="mvx-numeral" data-testid="pos-vuelto">
                  {formatearCup(vueltoCentavos)}
                </strong>
              </div>
            {:else if faltanteEfectivo > 0}
              <div class="mvx-pill mvx-pill-advertencia" style="justify-content:space-between; width:100%;">
                <span>Falta por recibir</span>
                <strong class="mvx-numeral">{formatearCup(faltanteEfectivo)}</strong>
              </div>
            {/if}
          {:else}
            <div class="mvx-stack-sm mvx-card-compact">
              <div class="mvx-field">
                <label for="pos-canal">Canal</label>
                <select id="pos-canal" class="mvx-select" bind:value={canal}>
                  <option value="Transfermóvil">Transfermóvil</option>
                  <option value="EnZona">EnZona</option>
                </select>
              </div>
              <div class="mvx-field">
                <label for="pos-ref">{t('venta_numero_transaccion')} *</label>
                <input
                  id="pos-ref"
                  class="mvx-input mvx-mono"
                  placeholder={t('venta_numero_transaccion_ejemplo')}
                  bind:value={numTransaccion}
                  data-testid="pos-num-transaccion"
                />
              </div>
              <div class="mvx-field">
                <label for="pos-tel">Teléfono origen (opcional)</label>
                <input
                  id="pos-tel"
                  class="mvx-input mvx-mono"
                  placeholder="51234567"
                  bind:value={telefonoOrigen}
                />
              </div>
              <div class="mvx-field">
                <label for="pos-sms">Pegar SMS bancario (offline)</label>
                <textarea
                  id="pos-sms"
                  class="mvx-textarea"
                  placeholder="Ej. Pago Transfermóvil Ref: TM241206001234 desde +53 51234567"
                  bind:value={smsPegado}
                ></textarea>
                <div class="mvx-row">
                  <button type="button" class="mvx-btn" onclick={aplicarSms}>
                    Extraer del SMS
                  </button>
                  {#if tarjetaActiva || telefonoActivo}
                    <button
                      type="button"
                      class="mvx-btn"
                      onclick={() => (mostrarQr = !mostrarQr)}
                    >
                      <Icono nombre="qr" tamano={15} />
                      {mostrarQr ? 'Ocultar QR' : 'Ver QR'}
                    </button>
                  {/if}
                </div>
              </div>
              {#if mostrarQr && (tarjetaActiva || telefonoActivo)}
                <div style="display:flex; justify-content:center;">
                  <QrLocal
                    contenido={`${canal}|${tarjetaActiva?.numero_enmascarado ?? ''}|${telefonoActivo?.numero ?? ''}|${totalCentavos}`}
                    etiqueta={`${tarjetaActiva?.etiqueta ?? telefonoActivo?.etiqueta ?? canal} · ${formatearCup(totalCentavos)}`}
                    tamano={144}
                  />
                </div>
              {/if}
            </div>
          {/if}
        </div>

        <button
          type="button"
          class="mvx-btn mvx-btn-primario btn-cobrar"
          disabled={!puedeCobrar || cobrando}
          onclick={cobrar}
          data-testid="btn-cobrar"
        >
          <Icono nombre="check" tamano={18} />
          {cobrando ? 'Registrando…' : `${t('accion_cobrar')} ${formatearCup(totalCentavos)}`}
        </button>
      {/if}
    </aside>
  </div>
</section>

<!-- Comprobante post-venta -->
{#if recibo}
  <div class="mvx-backdrop" role="presentation">
    <div
      class="mvx-modal"
      role="dialog"
      aria-modal="true"
      aria-labelledby="recibo-titulo"
      data-testid="modal-recibo"
    >
      <div class="mvx-between">
        <span class="mvx-pill mvx-pill-exito">
          <Icono nombre="check" tamano={14} />
          Venta confirmada
        </span>
        <button
          type="button"
          class="mvx-btn mvx-btn-icono"
          aria-label={t('accion_cerrar')}
          onclick={() => (recibo = null)}
        >
          <Icono nombre="cerrar" tamano={16} />
        </button>
      </div>

      <div class="mvx-stack-sm" style="text-align:center;">
        <h2 id="recibo-titulo" class="mvx-h2">
          {app.perfil?.nombre_negocio ?? t('app_nombre')}
        </h2>
        <p class="mvx-pie mvx-mono">
          ID {recibo.id.slice(0, 8)} · {formatearFechaHora(recibo.fecha_ms)}
        </p>
        {#if app.localOperativo}
          <p class="mvx-pie">{app.localOperativo.nombre} · Atendió: {recibo.vendedor}</p>
        {/if}
      </div>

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
            {#each recibo.detalles as det (det.producto_id)}
              <tr>
                <td>{det.nombre}</td>
                <td class="mvx-num-col">{formatearCantidad(det.cantidad_milesimas)}</td>
                <td class="mvx-num-col">{formatearCup(det.precio_unitario_centavos)}</td>
                <td class="mvx-num-col">{formatearCup(det.subtotal_centavos)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>

      <div class="mvx-stack-sm">
        <div class="mvx-between total-final">
          <span>Total cobrado</span>
          <strong class="mvx-numeral">{formatearCup(recibo.total_centavos)}</strong>
        </div>
        <div class="mvx-between mvx-pie">
          <span>Método</span>
          <span>
            {recibo.metodo_pago === 'Efectivo'
              ? 'Efectivo (CUP)'
              : `${recibo.metodo_pago.Transferencia.canal ?? 'Transferencia'} · Ref ${recibo.metodo_pago.Transferencia.numero_transaccion}`}
          </span>
        </div>
      </div>

      <div class="mvx-between">
        <button type="button" class="mvx-btn" onclick={() => window.print()}>
          Imprimir comprobante
        </button>
        <button type="button" class="mvx-btn mvx-btn-primario" onclick={() => (recibo = null)}>
          Nueva venta
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .tile-nombre {
    font-size: var(--mvx-texto-cuerpo-tamano);
    line-height: 1.25;
  }
  .tile-precio {
    font-size: var(--mvx-texto-titulo-tamano);
    font-weight: 700;
    color: var(--mvx-color-acento);
  }
  .cart-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--mvx-espacio-sm);
    max-height: 280px;
    overflow-y: auto;
  }
  .cart-item {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-bottom: var(--mvx-espacio-sm);
    border-bottom: 1px solid var(--mvx-color-borde-sutil);
  }
  .qty-controls {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .qty-btn {
    min-height: 36px;
    min-width: 36px;
    padding: 4px;
  }
  .qty-val {
    min-width: 28px;
    text-align: center;
    font-weight: 600;
  }
  .totales-box {
    padding: var(--mvx-espacio-sm) 0;
    border-top: 1px solid var(--mvx-color-borde-sutil);
    border-bottom: 1px solid var(--mvx-color-borde-sutil);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .total-final {
    font-size: var(--mvx-texto-h3-tamano);
    font-weight: 700;
    padding-top: 4px;
  }
  .billete-btn {
    min-height: 34px;
    padding: 4px 10px;
    border-radius: var(--mvx-radio-xs);
    border: 1px solid var(--mvx-color-borde-sutil);
    background-color: var(--mvx-color-superficie);
    font-size: var(--mvx-texto-etiqueta-tamano);
    font-weight: 600;
  }
  .billete-btn:hover {
    border-color: var(--mvx-color-acento);
  }
  .btn-cobrar {
    width: 100%;
    min-height: 48px;
    font-size: var(--mvx-texto-titulo-tamano);
  }
  .link-btn {
    border: none;
    background: transparent;
    padding: 0 2px;
    color: inherit;
    font-weight: 600;
    text-decoration: underline;
  }
</style>
