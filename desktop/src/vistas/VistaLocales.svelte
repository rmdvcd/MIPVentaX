<script lang="ts">
  // MOD-16 / UI-06 — Gestión de locales (crear, editar, desactivar; solo Principal).
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import { formatearFecha } from '@/lib/formato';
  import type { LocalDto } from '@/lib/tipos';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import Icono from '@/componentes/Icono.svelte';

  let nombre = $state('');
  let direccion = $state('');
  let guardando = $state(false);
  let editando = $state<LocalDto | null>(null);
  let editNombre = $state('');
  let editDir = $state('');
  let confirmDesactivar = $state<LocalDto | null>(null);

  async function crear(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!nombre.trim()) return;
    guardando = true;
    try {
      const creado = await api.crearLocal(nombre.trim(), direccion.trim() || null);
      nombre = '';
      direccion = '';
      await app.cargarTodo();
      app.notificar('exito', 'Local creado', creado.nombre);
    } catch (err) {
      app.notificarError(err);
    } finally {
      guardando = false;
    }
  }

  function iniciarEdicion(loc: LocalDto): void {
    editando = loc;
    editNombre = loc.nombre;
    editDir = loc.direccion ?? '';
  }

  async function guardarEdicion(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!editando || !editNombre.trim()) return;
    try {
      await api.editarLocal(editando.id, editNombre.trim(), editDir.trim() || null);
      editando = null;
      await app.cargarTodo();
      app.notificar('exito', 'Local actualizado', editNombre.trim());
    } catch (err) {
      app.notificarError(err);
    }
  }

  async function desactivar(loc: LocalDto): Promise<void> {
    try {
      await api.desactivarLocal(loc.id);
      confirmDesactivar = null;
      await app.cargarTodo();
      app.notificar('info', 'Local desactivado', `${loc.nombre} conserva su historial en solo lectura.`);
    } catch (err) {
      app.notificarError(err);
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-locales">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_locales')}</h1>
      <p class="mvx-sub">
        Cada local mantiene inventarios, precios, turnos y ventas estrictamente aislados (una sola licencia del dueño los cubre todos).
      </p>
    </div>
  </div>

  {#if !app.esPrincipal}
    <EstadoBanner
      tipo="advertencia"
      titulo="Solo dispositivo principal"
      mensaje={t('error_permiso_denegado', { rol: 'Secundaria' })}
      codigo="MVX-ROL-001"
    />
  {:else}
    <form class="mvx-card mvx-stack" onsubmit={crear} data-testid="form-crear-local">
      <h2 class="mvx-h3">Agregar nuevo local</h2>
      <div class="mvx-form-grid">
        <div class="mvx-field">
          <label for="loc-nom">Nombre del local *</label>
          <input id="loc-nom" class="mvx-input" required placeholder="Ej. Punto de venta Miramar" bind:value={nombre} />
        </div>
        <div class="mvx-field">
          <label for="loc-dir">Dirección (opcional)</label>
          <input id="loc-dir" class="mvx-input" placeholder="Ej. 5ta Ave #4204" bind:value={direccion} />
        </div>
        <button type="submit" class="mvx-btn mvx-btn-primario" disabled={guardando} data-testid="btn-crear-local">
          <Icono nombre="mas" tamano={16} />
          {guardando ? 'Creando…' : 'Crear local'}
        </button>
      </div>
    </form>

    <div class="mvx-table-wrap">
      <table class="mvx-table">
        <thead>
          <tr>
            <th>Local</th>
            <th>Dirección</th>
            <th>Estado</th>
            <th>Creado</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each app.locales as loc (loc.id)}
            <tr>
              <td><strong>{loc.nombre}</strong></td>
              <td>{loc.direccion ?? '—'}</td>
              <td>
                <span class={`mvx-pill ${loc.activo ? 'mvx-pill-exito' : 'mvx-pill-neutro'}`}>
                  {loc.activo ? 'Activo' : 'Inactivo'}
                </span>
              </td>
              <td>{formatearFecha(loc.creado_en_ms)}</td>
              <td class="mvx-num-col">
                <div class="mvx-row" style="justify-content:flex-end;">
                  {#if loc.activo}
                    <button
                      type="button"
                      class="mvx-btn mvx-btn-tonal"
                      onclick={() => app.seleccionarLocal(loc.id)}
                    >
                      Activar vista
                    </button>
                    <button type="button" class="mvx-btn" onclick={() => iniciarEdicion(loc)}>
                      {t('accion_editar')}
                    </button>
                    <button
                      type="button"
                      class="mvx-btn mvx-btn-peligro"
                      onclick={() => (confirmDesactivar = loc)}
                    >
                      Desactivar
                    </button>
                  {/if}
                </div>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</section>

{#if editando}
  <div class="mvx-backdrop" role="presentation">
    <form class="mvx-modal" onsubmit={guardarEdicion}>
      <h2 class="mvx-h2">Editar local</h2>
      <div class="mvx-field">
        <label for="ed-nom">Nombre *</label>
        <input id="ed-nom" class="mvx-input" required bind:value={editNombre} />
      </div>
      <div class="mvx-field">
        <label for="ed-dir">Dirección</label>
        <input id="ed-dir" class="mvx-input" bind:value={editDir} />
      </div>
      <div class="mvx-between">
        <button type="button" class="mvx-btn" onclick={() => (editando = null)}>
          {t('accion_cancelar')}
        </button>
        <button type="submit" class="mvx-btn mvx-btn-primario">{t('accion_guardar')}</button>
      </div>
    </form>
  </div>
{/if}

{#if confirmDesactivar}
  <div class="mvx-backdrop" role="presentation">
    <div class="mvx-modal" role="dialog" aria-modal="true">
      <h2 class="mvx-h2">¿Desactivar «{confirmDesactivar.nombre}»?</h2>
      <p class="mvx-sub">
        Es una desactivación lógica: no se borra el historial de ventas ni turnos, pero no admitirá nuevas operaciones.
      </p>
      <div class="mvx-between">
        <button type="button" class="mvx-btn" onclick={() => (confirmDesactivar = null)}>
          {t('accion_cancelar')}
        </button>
        <button
          type="button"
          class="mvx-btn mvx-btn-peligro"
          onclick={() => confirmDesactivar && desactivar(confirmDesactivar)}
        >
          Sí, desactivar
        </button>
      </div>
    </div>
  </div>
{/if}
