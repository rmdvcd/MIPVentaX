<script lang="ts">
  // UI-11 / USR-02 / USR-05 / USR-06 / USR-07 — Gestión de empleados y dispositivos secundarios (solo Principal).
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import { formatearFecha } from '@/lib/formato';
  import type { VinculacionDto } from '@/lib/tipos';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import EstadoVacio from '@/componentes/EstadoVacio.svelte';
  import Icono from '@/componentes/Icono.svelte';

  let nombreEmpleado = $state('');
  let dispositivoId = $state('');
  let localId = $state('');
  let clavePublicaHex = $state('');
  let mostrarRevocadas = $state(true);
  let filtroLocalId = $state('');
  let guardando = $state(false);
  let migrando = $state(false);

  let reasignando = $state<VinculacionDto | null>(null);
  let nuevoLocalId = $state('');
  let confirmRevocar = $state<VinculacionDto | null>(null);

  const localesActivos = $derived(app.locales.filter((l) => l.activo));

  $effect(() => {
    if (!localId && localesActivos.length > 0) {
      localId = localesActivos[0].id;
    }
  });

  const listaFiltrada = $derived.by(() =>
    app.vinculaciones.filter((v) => {
      if (!mostrarRevocadas && !v.activa) return false;
      if (filtroLocalId && v.local_id !== filtroLocalId) return false;
      return true;
    }),
  );

  const totalActivas = $derived(app.vinculaciones.filter((v) => v.activa).length);
  const totalRevocadas = $derived(app.vinculaciones.filter((v) => !v.activa).length);

  async function migrarAMulti(): Promise<void> {
    migrando = true;
    try {
      await api.migrarAMultiusuario();
      await app.cargarTodo();
      app.notificar(
        'exito',
        'Modo varios dispositivos activado',
        'Todos tus locales, ventas, productos, turnos y clientes se conservaron íntegros.',
      );
    } catch (e) {
      app.notificarError(e);
    } finally {
      migrando = false;
    }
  }

  async function vincular(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!nombreEmpleado.trim() || !dispositivoId.trim() || !localId) return;
    guardando = true;
    try {
      const creada = await api.vincularSecundaria({
        nombre_empleado: nombreEmpleado.trim(),
        local_id: localId,
        dispositivo_id: dispositivoId.trim(),
        clave_publica_hex: clavePublicaHex.trim() || null,
      });
      nombreEmpleado = '';
      dispositivoId = '';
      clavePublicaHex = '';
      await app.cargarTodo();
      app.notificar(
        'exito',
        'Dispositivo secundario vinculado',
        `${creada.nombre_empleado} asignado a ${creada.local_nombre}.`,
      );
    } catch (err) {
      app.notificarError(err);
    } finally {
      guardando = false;
    }
  }

  function abrirReasignar(v: VinculacionDto): void {
    reasignando = v;
    nuevoLocalId = v.local_id;
  }

  async function confirmarReasignacion(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!reasignando || !nuevoLocalId) return;
    try {
      const act = await api.reasignarLocalSecundaria(reasignando.dispositivo_id, nuevoLocalId);
      reasignando = null;
      await app.cargarTodo();
      app.notificar(
        'exito',
        'Local reasignado',
        `${act.nombre_empleado} ahora opera en ${act.local_nombre}.`,
      );
    } catch (err) {
      app.notificarError(err);
    }
  }

  async function revocar(v: VinculacionDto): Promise<void> {
    try {
      await api.revocarSecundaria(v.local_id, v.dispositivo_id);
      confirmRevocar = null;
      await app.cargarTodo();
      app.notificar(
        'advertencia',
        'Acceso revocado',
        `${v.nombre_empleado} (${v.dispositivo_id}) ya no podrá operar al sincronizar.`,
      );
    } catch (err) {
      app.notificarError(err);
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-empleados">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_empleados')}</h1>
      <p class="mvx-sub">{t('empleados_subtitulo')}</p>
    </div>
    {#if app.esPrincipal && app.esMultiusuario}
      <div class="mvx-row">
        <span class="mvx-pill mvx-pill-exito">{totalActivas} activa(s)</span>
        {#if totalRevocadas > 0}
          <span class="mvx-pill mvx-pill-neutro">{totalRevocadas} revocada(s)</span>
        {/if}
      </div>
    {/if}
  </div>

  {#if !app.esPrincipal}
    <EstadoBanner
      tipo="advertencia"
      titulo="Solo dispositivo principal"
      mensaje={t('error_permiso_denegado', { rol: 'Secundaria' })}
      codigo="MVX-ROL-001"
    />
  {:else if !app.esMultiusuario}
    <section class="mvx-card mvx-stack" data-testid="card-migrar-multi">
      <div class="mvx-row">
        <span class="mvx-pill mvx-pill-info">{t('modo_monousuario')}</span>
      </div>
      <h2 class="mvx-h2">{t('empleados_requiere_multi_titulo')}</h2>
      <p class="mvx-sub">{t('empleados_requiere_multi_descripcion')}</p>
      <p class="mvx-pie">
        Tu licencia del dispositivo principal cubre todas las cajas secundarias vinculadas (sin costo adicional por equipo).
      </p>
      <div>
        <button
          type="button"
          class="mvx-btn mvx-btn-primario"
          disabled={migrando}
          data-testid="btn-migrar-multi"
          onclick={migrarAMulti}
        >
          <Icono nombre="empleados" tamano={16} />
          {migrando ? 'Migrando…' : t('accion_migrar_multiusuario')}
        </button>
      </div>
    </section>
  {:else}
    <form class="mvx-card mvx-stack" onsubmit={vincular} data-testid="form-vincular-empleado">
      <h2 class="mvx-h3">{t('accion_vincular_dispositivo')}</h2>
      <p class="mvx-pie">
        La secundaria quedará restringida al local elegido y heredará la licencia de este dispositivo principal.
      </p>
      <div class="mvx-form-grid">
        <div class="mvx-field">
          <label for="emp-nombre">Nombre del empleado *</label>
          <input
            id="emp-nombre"
            class="mvx-input"
            required
            maxlength={80}
            placeholder="Ej. Ana López (Caja 1)"
            bind:value={nombreEmpleado}
          />
        </div>
        <div class="mvx-field">
          <label for="emp-disp">ID del dispositivo *</label>
          <input
            id="emp-disp"
            class="mvx-input mvx-mono"
            required
            maxlength={64}
            pattern="[A-Za-z0-9_-]+"
            placeholder="Ej. android-ana-01"
            bind:value={dispositivoId}
          />
        </div>
        <div class="mvx-field">
          <label for="emp-local">Local asignado *</label>
          <select id="emp-local" class="mvx-select" required bind:value={localId}>
            {#each localesActivos as loc (loc.id)}
              <option value={loc.id}>{loc.nombre}</option>
            {/each}
          </select>
        </div>
        <div class="mvx-field">
          <label for="emp-pk">Clave pública (64 hex, opcional)</label>
          <input
            id="emp-pk"
            class="mvx-input mvx-mono"
            maxlength={64}
            placeholder="Vacío = generar huella provisional"
            bind:value={clavePublicaHex}
          />
        </div>
      </div>
      <div>
        <button
          type="submit"
          class="mvx-btn mvx-btn-primario"
          disabled={guardando || localesActivos.length === 0}
          data-testid="btn-vincular-empleado"
        >
          <Icono nombre="mas" tamano={16} />
          {guardando ? 'Vinculando…' : t('accion_vincular_dispositivo')}
        </button>
      </div>
    </form>

    <div class="mvx-between">
      <div class="mvx-row">
        <label for="emp-filtro-local" class="sr-only">Filtrar por local</label>
        <select id="emp-filtro-local" class="mvx-select" bind:value={filtroLocalId}>
          <option value="">{t('local_todos')}</option>
          {#each app.locales as loc (loc.id)}
            <option value={loc.id}>{loc.nombre}</option>
          {/each}
        </select>
        <label class="mvx-row mvx-pie">
          <input type="checkbox" bind:checked={mostrarRevocadas} />
          Mostrar revocadas
        </label>
      </div>
    </div>

    {#if listaFiltrada.length === 0}
      <EstadoVacio
        titulo={t('empleados_vacio_titulo')}
        descripcion={t('empleados_vacio_descripcion')}
      />
    {:else}
      <div class="mvx-table-wrap">
        <table class="mvx-table" data-testid="tabla-empleados">
          <thead>
            <tr>
              <th>Empleado</th>
              <th>Dispositivo</th>
              <th>Local asignado</th>
              <th>Estado</th>
              <th>Vinculado</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {#each listaFiltrada as v (v.id)}
              <tr data-testid={`fila-emp-${v.dispositivo_id}`}>
                <td>
                  <strong>{v.nombre_empleado}</strong>
                  <div class="mvx-pie mvx-mono">{v.clave_publica_hex.slice(0, 12)}…</div>
                </td>
                <td class="mvx-mono">{v.dispositivo_id}</td>
                <td>{v.local_nombre}</td>
                <td>
                  <span class={`mvx-pill ${v.activa ? 'mvx-pill-exito' : 'mvx-pill-error'}`}>
                    {v.activa ? t('empleados_estado_activo') : t('empleados_estado_revocado')}
                  </span>
                  {#if v.revocada_en_ms}
                    <div class="mvx-pie">{formatearFecha(v.revocada_en_ms)}</div>
                  {/if}
                </td>
                <td>{formatearFecha(v.creado_en_ms)}</td>
                <td>
                  {#if v.activa}
                    <div class="mvx-row">
                      <button
                        type="button"
                        class="mvx-btn"
                        data-testid={`btn-reasignar-${v.dispositivo_id}`}
                        onclick={() => abrirReasignar(v)}
                      >
                        {t('accion_reasignar_local')}
                      </button>
                      <button
                        type="button"
                        class="mvx-btn mvx-btn-peligro"
                        data-testid={`btn-revocar-${v.dispositivo_id}`}
                        onclick={() => (confirmRevocar = v)}
                      >
                        {t('accion_revocar_acceso')}
                      </button>
                    </div>
                  {:else}
                    <span class="mvx-pie">—</span>
                  {/if}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}
</section>

{#if reasignando}
  <div class="mvx-backdrop" role="presentation">
    <form
      class="mvx-modal mvx-stack"
      role="dialog"
      aria-modal="true"
      aria-labelledby="reasig-titulo"
      onsubmit={confirmarReasignacion}
    >
      <h2 id="reasig-titulo" class="mvx-h2">{t('accion_reasignar_local')}</h2>
      <p class="mvx-sub">
        Elige el nuevo local para <strong>{reasignando.nombre_empleado}</strong>
        (<span class="mvx-mono">{reasignando.dispositivo_id}</span>).
      </p>
      <div class="mvx-field">
        <label for="reasig-local">Nuevo local activo</label>
        <select id="reasig-local" class="mvx-select" bind:value={nuevoLocalId}>
          {#each localesActivos as loc (loc.id)}
            <option value={loc.id}>{loc.nombre}</option>
          {/each}
        </select>
      </div>
      <div class="mvx-row">
        <button type="button" class="mvx-btn" onclick={() => (reasignando = null)}>
          {t('accion_cancelar')}
        </button>
        <button
          type="submit"
          class="mvx-btn mvx-btn-primario"
          data-testid="btn-confirmar-reasignar"
        >
          {t('accion_guardar')}
        </button>
      </div>
    </form>
  </div>
{/if}

{#if confirmRevocar}
  <div class="mvx-backdrop" role="presentation">
    <div
      class="mvx-modal mvx-stack"
      role="dialog"
      aria-modal="true"
      aria-labelledby="rev-emp-titulo"
    >
      <h2 id="rev-emp-titulo" class="mvx-h2">¿Revocar acceso?</h2>
      <p class="mvx-sub">
        <strong>{confirmRevocar.nombre_empleado}</strong>
        (<span class="mvx-mono">{confirmRevocar.dispositivo_id}</span>) perderá acceso a
        <strong>{confirmRevocar.local_nombre}</strong> y verá el aviso «Acceso revocado».
      </p>
      <div class="mvx-row">
        <button type="button" class="mvx-btn" onclick={() => (confirmRevocar = null)}>
          {t('accion_cancelar')}
        </button>
        <button
          type="button"
          class="mvx-btn mvx-btn-peligro"
          data-testid="btn-confirmar-revocar"
          onclick={() => confirmRevocar && revocar(confirmRevocar)}
        >
          {t('accion_revocar_acceso')}
        </button>
      </div>
    </div>
  </div>
{/if}
