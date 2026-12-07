<script lang="ts">
  // MOD-07 — Servicios (tarifario de servicios del local sin inventario físico).
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import { formatearCup, parsearCupEntero } from '@/lib/formato';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import EstadoVacio from '@/componentes/EstadoVacio.svelte';
  import Icono from '@/componentes/Icono.svelte';

  let mostrandoForm = $state(false);
  let nombre = $state('');
  let precioTexto = $state('');
  let guardando = $state(false);

  async function crear(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!app.localOperativoId) return;
    const precio = parsearCupEntero(precioTexto);
    if (!nombre.trim() || precio === null || precio <= 0) {
      app.notificar('error', 'Datos inválidos', 'Indica un nombre y un precio mayor que cero en CUP.');
      return;
    }
    guardando = true;
    try {
      const serv = await api.crearServicio({
        local_id: app.localOperativoId,
        nombre: nombre.trim(),
        precio_centavos: precio,
      });
      nombre = '';
      precioTexto = '';
      mostrandoForm = false;
      await app.cargarDatosLocal();
      app.notificar('exito', 'Servicio creado', serv.nombre);
    } catch (err) {
      app.notificarError(err);
    } finally {
      guardando = false;
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-servicios">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_servicios')}</h1>
      <p class="mvx-sub">
        Servicios ofrecidos en el local (mensajería, reparación, impresión, envíos) sin control de stock.
      </p>
    </div>
    {#if !app.esVistaConsolidada}
      <button
        type="button"
        class="mvx-btn mvx-btn-primario"
        onclick={() => (mostrandoForm = !mostrandoForm)}
      >
        <Icono nombre={mostrandoForm ? 'cerrar' : 'mas'} tamano={16} />
        {mostrandoForm ? t('accion_cancelar') : 'Nuevo servicio'}
      </button>
    {/if}
  </div>

  {#if app.esVistaConsolidada}
    <EstadoBanner
      tipo="info"
      titulo="Vista consolidada"
      mensaje="Selecciona un local específico para administrar sus servicios."
    />
  {:else}
    {#if mostrandoForm}
      <form class="mvx-card-elevada mvx-stack" onsubmit={crear}>
        <h2 class="mvx-h3">Registrar servicio</h2>
        <div class="mvx-form-grid">
          <div class="mvx-field">
            <label for="sv-nombre">Nombre del servicio *</label>
            <input id="sv-nombre" class="mvx-input" required placeholder="Ej. Entrega a domicilio" bind:value={nombre} />
          </div>
          <div class="mvx-field">
            <label for="sv-precio">Tarifa (CUP) *</label>
            <input id="sv-precio" class="mvx-input mvx-numeral" inputmode="decimal" required placeholder="300.00" bind:value={precioTexto} />
          </div>
        </div>
        <div class="mvx-row" style="justify-content:flex-end;">
          <button type="submit" class="mvx-btn mvx-btn-primario" disabled={guardando}>
            {guardando ? 'Guardando…' : t('accion_guardar')}
          </button>
        </div>
      </form>
    {/if}

    {#if app.servicios.length === 0}
      <EstadoVacio
        titulo="Sin servicios registrados"
        descripcion="Registra tus servicios frecuentes con su tarifa oficial en CUP."
        ctaTexto="Nuevo servicio"
        alPulsar={() => (mostrandoForm = true)}
      />
    {:else}
      <div class="mvx-table-wrap">
        <table class="mvx-table">
          <thead>
            <tr>
              <th>Servicio</th>
              <th>Estado</th>
              <th class="mvx-num-col">Tarifa</th>
            </tr>
          </thead>
          <tbody>
            {#each app.servicios as s (s.id)}
              <tr>
                <td><strong>{s.nombre}</strong></td>
                <td><span class="mvx-pill mvx-pill-exito">Activo</span></td>
                <td class="mvx-num-col"><strong>{formatearCup(s.precio_centavos)}</strong></td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}
</section>
