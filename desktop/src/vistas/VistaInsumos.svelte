<script lang="ts">
  // MOD-06 — Insumos y materias primas.
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import {
    formatearCantidad,
    formatearCup,
    multiplicarCupPorMilesimas,
    parsearCantidadMilesimas,
    parsearCupEntero,
  } from '@/lib/formato';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import EstadoVacio from '@/componentes/EstadoVacio.svelte';
  import Icono from '@/componentes/Icono.svelte';

  let mostrandoForm = $state(false);
  let nombre = $state('');
  let unidad = $state('kg');
  let costoTexto = $state('');
  let cantTexto = $state('1');
  let guardando = $state(false);

  async function crear(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!app.localOperativoId) return;
    const costo = parsearCupEntero(costoTexto);
    const cant = parsearCantidadMilesimas(cantTexto);
    if (!nombre.trim() || costo === null || cant === null) {
      app.notificar('error', 'Datos inválidos', 'Verifica el nombre, costo y cantidad (hasta 3 decimales).');
      return;
    }
    guardando = true;
    try {
      const ins = await api.crearInsumo({
        local_id: app.localOperativoId,
        nombre: nombre.trim(),
        unidad: unidad.trim() || 'kg',
        costo_centavos: costo,
        cantidad_milesimas: cant,
      });
      nombre = '';
      costoTexto = '';
      cantTexto = '1';
      mostrandoForm = false;
      await app.cargarDatosLocal();
      app.notificar('exito', 'Insumo creado', ins.nombre);
    } catch (err) {
      app.notificarError(err);
    } finally {
      guardando = false;
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-insumos">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_insumos')}</h1>
      <p class="mvx-sub">
        Control de materias primas y consumibles con cantidades exactas en milésimas.
      </p>
    </div>
    {#if !app.esVistaConsolidada}
      <button
        type="button"
        class="mvx-btn mvx-btn-primario"
        onclick={() => (mostrandoForm = !mostrandoForm)}
      >
        <Icono nombre={mostrandoForm ? 'cerrar' : 'mas'} tamano={16} />
        {mostrandoForm ? t('accion_cancelar') : 'Nuevo insumo'}
      </button>
    {/if}
  </div>

  {#if app.esVistaConsolidada}
    <EstadoBanner
      tipo="info"
      titulo="Vista consolidada"
      mensaje="Selecciona un local específico para gestionar sus insumos."
    />
  {:else}
    {#if mostrandoForm}
      <form class="mvx-card-elevada mvx-stack" onsubmit={crear}>
        <h2 class="mvx-h3">Registrar insumo</h2>
        <div class="mvx-form-grid">
          <div class="mvx-field">
            <label for="in-nombre">Nombre *</label>
            <input id="in-nombre" class="mvx-input" required placeholder="Ej. Café molido gourmet" bind:value={nombre} />
          </div>
          <div class="mvx-field">
            <label for="in-unidad">Unidad</label>
            <select id="in-unidad" class="mvx-select" bind:value={unidad}>
              <option value="kg">Kilogramo (kg)</option>
              <option value="lb">Libra (lb)</option>
              <option value="g">Gramo (g)</option>
              <option value="L">Litro (L)</option>
              <option value="u">Unidad (u)</option>
            </select>
          </div>
          <div class="mvx-field">
            <label for="in-costo">Costo unitario (CUP) *</label>
            <input id="in-costo" class="mvx-input mvx-numeral" inputmode="decimal" required placeholder="1200.00" bind:value={costoTexto} />
          </div>
          <div class="mvx-field">
            <label for="in-cant">Cantidad inicial</label>
            <input id="in-cant" class="mvx-input mvx-numeral" inputmode="decimal" bind:value={cantTexto} />
          </div>
        </div>
        <div class="mvx-row" style="justify-content:flex-end;">
          <button type="submit" class="mvx-btn mvx-btn-primario" disabled={guardando}>
            {guardando ? 'Guardando…' : t('accion_guardar')}
          </button>
        </div>
      </form>
    {/if}

    {#if app.insumos.length === 0}
      <EstadoVacio
        titulo="Sin insumos registrados"
        descripcion="Registra tus materias primas (harina, café, azúcar, envases) para llevar costos reales."
        ctaTexto="Nuevo insumo"
        alPulsar={() => (mostrandoForm = true)}
      />
    {:else}
      <div class="mvx-table-wrap">
        <table class="mvx-table">
          <thead>
            <tr>
              <th>Insumo</th>
              <th class="mvx-num-col">Existencia</th>
              <th class="mvx-num-col">Costo unitario</th>
              <th class="mvx-num-col">Valor total</th>
            </tr>
          </thead>
          <tbody>
            {#each app.insumos as ins (ins.id)}
              <tr>
                <td><strong>{ins.nombre}</strong></td>
                <td class="mvx-num-col">{formatearCantidad(ins.cantidad_milesimas)} {ins.unidad}</td>
                <td class="mvx-num-col">{formatearCup(ins.costo_centavos)}</td>
                <td class="mvx-num-col">
                  <strong>{formatearCup(multiplicarCupPorMilesimas(ins.costo_centavos, ins.cantidad_milesimas))}</strong>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}
</section>
