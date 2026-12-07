<script lang="ts">
  // MOD-05 — Productos (catálogo, alta con advertencias del dominio, margen en CUP exacto).
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import {
    formatearCantidad,
    formatearCup,
    parsearCantidadMilesimas,
    parsearCupEntero,
  } from '@/lib/formato';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import EstadoVacio from '@/componentes/EstadoVacio.svelte';
  import Icono from '@/componentes/Icono.svelte';

  let mostrandoForm = $state(false);
  let busqueda = $state('');
  let nombre = $state('');
  let categoria = $state('General');
  let codigoBarras = $state('');
  let precioTexto = $state('');
  let costoTexto = $state('');
  let cantidadTexto = $state('10');
  let guardando = $state(false);

  let lista = $derived.by(() => {
    const q = busqueda.trim().toLowerCase();
    return app.productos.filter(
      (p) =>
        !q ||
        p.nombre.toLowerCase().includes(q) ||
        p.categoria.toLowerCase().includes(q) ||
        (p.codigo_barras ?? '').toLowerCase().includes(q),
    );
  });

  let avisoMargenBajo = $derived.by(() => {
    const pv = parsearCupEntero(precioTexto);
    const pc = parsearCupEntero(costoTexto);
    if (pv !== null && pc !== null && pv < pc) {
      return t('venta_aviso_precio_menor_costo', { costo: formatearCup(pc) });
    }
    return '';
  });

  function margenTexto(venta: number, costo: number): string {
    const ganancia = venta - costo;
    if (venta <= 0) return '—';
    const pct = Math.round((ganancia * 100) / venta);
    return `${formatearCup(ganancia)} (${pct} %)`;
  }

  async function crear(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!app.localOperativoId) return;
    const precio = parsearCupEntero(precioTexto);
    const costo = parsearCupEntero(costoTexto);
    const cantidad = parsearCantidadMilesimas(cantidadTexto);

    if (!nombre.trim()) {
      app.notificar('error', 'Nombre requerido', t('error_campo_vacio', { campo: 'nombre' }));
      return;
    }
    if (precio === null || costo === null) {
      app.notificar('error', 'Importe inválido', t('error_importe_invalido'));
      return;
    }
    if (cantidad === null) {
      app.notificar('error', 'Cantidad inválida', t('error_cantidad_invalida'));
      return;
    }

    guardando = true;
    try {
      const res = await api.crearProducto({
        local_id: app.localOperativoId,
        categoria: categoria.trim() || 'General',
        nombre: nombre.trim(),
        codigo_barras: codigoBarras.trim() || null,
        precio_costo_centavos: costo,
        precio_venta_centavos: precio,
        cantidad_milesimas: cantidad,
      });
      nombre = '';
      codigoBarras = '';
      precioTexto = '';
      costoTexto = '';
      cantidadTexto = '10';
      mostrandoForm = false;
      await app.cargarDatosLocal();
      if (res.advertencias.length > 0) {
        app.notificar('advertencia', `Producto creado: ${res.producto.nombre}`, res.advertencias.join(' · '));
      } else {
        app.notificar('exito', 'Producto creado', `${res.producto.nombre} · ${formatearCup(res.producto.precio_venta_centavos)}`);
      }
    } catch (err) {
      app.notificarError(err);
    } finally {
      guardando = false;
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-productos">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_productos')}</h1>
      <p class="mvx-sub">
        Catálogo físico del local con código de barras, costo, precio de venta en CUP y margen exacto.
      </p>
    </div>
    {#if !app.esVistaConsolidada}
      <button
        type="button"
        class="mvx-btn mvx-btn-primario"
        onclick={() => (mostrandoForm = !mostrandoForm)}
        data-testid="btn-nuevo-producto"
      >
        <Icono nombre={mostrandoForm ? 'cerrar' : 'mas'} tamano={16} />
        {mostrandoForm ? t('accion_cancelar') : 'Nuevo producto'}
      </button>
    {/if}
  </div>

  {#if app.esVistaConsolidada}
    <EstadoBanner
      tipo="info"
      titulo="Vista consolidada"
      mensaje="Selecciona un local específico en la cabecera para administrar sus productos."
    />
  {:else}
    {#if mostrandoForm}
      <form class="mvx-card-elevada mvx-stack" onsubmit={crear} data-testid="form-producto">
        <h2 class="mvx-h3">Registrar producto</h2>
        <div class="mvx-form-grid">
          <div class="mvx-field">
            <label for="pr-nombre">Nombre *</label>
            <input id="pr-nombre" class="mvx-input" required placeholder="Ej. Café expreso" bind:value={nombre} />
          </div>
          <div class="mvx-field">
            <label for="pr-cat">Categoría</label>
            <input id="pr-cat" class="mvx-input" placeholder="Bebidas" bind:value={categoria} />
          </div>
          <div class="mvx-field">
            <label for="pr-cod">Código de barras</label>
            <input id="pr-cod" class="mvx-input mvx-mono" placeholder="Opcional" bind:value={codigoBarras} />
          </div>
          <div class="mvx-field">
            <label for="pr-costo">Costo unitario (CUP) *</label>
            <input id="pr-costo" class="mvx-input mvx-numeral" inputmode="decimal" required placeholder="80.00" bind:value={costoTexto} />
          </div>
          <div class="mvx-field">
            <label for="pr-precio">Precio venta (CUP) *</label>
            <input id="pr-precio" class="mvx-input mvx-numeral" inputmode="decimal" required placeholder="150.00" bind:value={precioTexto} />
          </div>
          <div class="mvx-field">
            <label for="pr-cant">Existencia inicial</label>
            <input id="pr-cant" class="mvx-input mvx-numeral" inputmode="decimal" bind:value={cantidadTexto} />
          </div>
        </div>
        {#if avisoMargenBajo}
          <EstadoBanner tipo="advertencia" titulo="Margen negativo" mensaje={avisoMargenBajo} />
        {/if}
        <div class="mvx-row" style="justify-content:flex-end;">
          <button type="submit" class="mvx-btn mvx-btn-primario" disabled={guardando} data-testid="btn-guardar-producto">
            {guardando ? 'Guardando…' : t('accion_guardar')}
          </button>
        </div>
      </form>
    {/if}

    <div class="mvx-card-compact mvx-between">
      <input
        type="search"
        class="mvx-input"
        style="max-width: 340px;"
        placeholder="Buscar por nombre, categoría o código…"
        bind:value={busqueda}
        aria-label="Buscar productos"
      />
      <span class="mvx-pie mvx-numeral">{lista.length} producto(s)</span>
    </div>

    {#if lista.length === 0}
      <EstadoVacio
        titulo="No hay productos registrados"
        descripcion="Agrega productos para venderlos en el mostrador y llevar su inventario exacto."
        ctaTexto="Nuevo producto"
        alPulsar={() => (mostrandoForm = true)}
      />
    {:else}
      <div class="mvx-table-wrap">
        <table class="mvx-table">
          <thead>
            <tr>
              <th>Producto</th>
              <th>Categoría</th>
              <th>Código</th>
              <th class="mvx-num-col">Costo</th>
              <th class="mvx-num-col">Precio venta</th>
              <th class="mvx-num-col">Margen</th>
              <th class="mvx-num-col">Existencia</th>
            </tr>
          </thead>
          <tbody>
            {#each lista as p (p.id)}
              <tr>
                <td><strong>{p.nombre}</strong></td>
                <td>{p.categoria}</td>
                <td class="mvx-mono mvx-pie">{p.codigo_barras ?? '—'}</td>
                <td class="mvx-num-col">{formatearCup(p.precio_costo_centavos)}</td>
                <td class="mvx-num-col"><strong>{formatearCup(p.precio_venta_centavos)}</strong></td>
                <td class="mvx-num-col">{margenTexto(p.precio_venta_centavos, p.precio_costo_centavos)}</td>
                <td class="mvx-num-col">{formatearCantidad(p.cantidad_milesimas)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}
</section>
