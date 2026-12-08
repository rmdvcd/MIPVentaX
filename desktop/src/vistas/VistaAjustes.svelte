<script lang="ts">
  // UI-07, UI-14, SEC-05 — Ajustes: tema, protección de pantalla, modo/rol y diagnóstico del núcleo.
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import type { ModoUsoDto, PreferenciaTema, RolDto } from '@/lib/tipos';
  import Icono from '@/componentes/Icono.svelte';

  let modo = $state<ModoUsoDto>(app.info?.modo_uso ?? 'MonoUsuario');
  let rol = $state<RolDto>(app.info?.rol ?? 'Principal');
  let localAsigId = $state<string>(app.locales.find((l) => l.activo)?.id ?? '');
  let confirmarRevincular = $state(false);
  let cambiandoRol = $state(false);
  let migrando = $state(false);
  let diagPanic = $state('');

  const requiereRevincular = $derived(
    Boolean(
      app.info?.rol_persistido &&
        (app.info.rol !== rol ||
          (app.info.rol === 'Secundaria' &&
            ((app.info.local_asignado_id ?? '') !== localAsigId || modo !== 'Multiusuario')) ||
          app.info.acceso_revocado),
    ),
  );

  $effect(() => {
    if (app.info) {
      modo = app.info.modo_uso;
      rol = app.info.rol;
      if (app.info.local_asignado_id) {
        localAsigId = app.info.local_asignado_id;
      }
    }
    if (!localAsigId && app.locales.length > 0) {
      localAsigId = app.locales.find((l) => l.activo)?.id ?? '';
    }
  });

  const temas: Array<{ valor: PreferenciaTema; etiqueta: string }> = [
    { valor: 'claro', etiqueta: 'Claro' },
    { valor: 'oscuro', etiqueta: 'Oscuro' },
    { valor: 'sistema', etiqueta: 'Seguir sistema' },
  ];

  async function migrarAMulti(): Promise<void> {
    migrando = true;
    try {
      await api.migrarAMultiusuario();
      await app.cargarTodo();
      app.notificar(
        'exito',
        'Migrado a varios dispositivos',
        'Todos tus locales, ventas, productos, turnos y clientes siguen intactos.',
      );
    } catch (e) {
      app.notificarError(e);
    } finally {
      migrando = false;
    }
  }

  async function aplicarModoYRol(): Promise<void> {
    cambiandoRol = true;
    try {
      const destino = rol === 'Secundaria' ? localAsigId || null : null;
      if (requiereRevincular) {
        await api.revincularDispositivo({
          nuevo_modo: modo,
          nuevo_rol: rol,
          local_asignado_id: destino,
          nombre_local_inicial: null,
          confirmar_cambio_rol: confirmarRevincular,
        });
      } else {
        await api.cambiarRolYModo(modo, rol, destino);
      }
      confirmarRevincular = false;
      await app.cargarTodo();
      app.navegar('inicio');
      app.notificar(
        'exito',
        'Modo y rol persistidos',
        `${modo === 'MonoUsuario' ? t('modo_monousuario') : t('modo_multiusuario')} · ${rol === 'Principal' ? t('rol_principal') : t('rol_secundaria')}`,
      );
    } catch (e) {
      app.notificarError(e);
    } finally {
      cambiandoRol = false;
    }
  }

  async function simularRevocacionLocal(): Promise<void> {
    try {
      await api.aplicarRevocacionLocal('Revocación aplicada desde diagnóstico local');
      await app.cargarTodo();
      app.navegar('inicio');
      app.notificar(
        'advertencia',
        t('acceso_revocado_titulo'),
        t('licencia_acceso_revocado'),
        'MVX-ROL-003',
      );
    } catch (e) {
      app.notificarError(e);
    }
  }

  async function probarPanicSafety(): Promise<void> {
    try {
      const ok = await api.verificarPanicSafety(false);
      diagPanic = `OK: ${ok}`;
      app.notificar('exito', 'Verificación IPC correcta', ok);
    } catch (e) {
      app.notificarError(e);
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-ajustes">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_ajustes')}</h1>
      <p class="mvx-sub">
        Apariencia, privacidad en pantalla (SEC-05), rol del dispositivo y diagnóstico local.
      </p>
    </div>
    <button type="button" class="mvx-btn" onclick={() => (app.onboardingAbierto = true)}>
      Abrir asistente de bienvenida
    </button>
  </div>

  <div class="mvx-grid-2">
    <!-- Apariencia UI-14 -->
    <section class="mvx-card mvx-stack">
      <h2 class="mvx-h3">Apariencia y tema</h2>
      <p class="mvx-sub">
        Paleta <em>Claridad de mostrador</em> con contraste WCAG AA y soporte para movimiento reducido.
      </p>
      <div class="mvx-row" role="group" aria-label="Elegir tema">
        {#each temas as item (item.valor)}
          <button
            type="button"
            class="mvx-chip"
            aria-pressed={app.tema === item.valor}
            onclick={() => app.aplicarTema(item.valor)}
            data-testid={`tema-${item.valor}`}
          >
            {item.etiqueta}
          </button>
        {/each}
      </div>
    </section>

    <!-- Privacidad SEC-05 -->
    <section class="mvx-card mvx-stack">
      <h2 class="mvx-h3">Protección de pantalla (SEC-05)</h2>
      <p class="mvx-sub">
        Bloquea capturas nativas cuando el sistema lo admite (macOS, Windows, X11) y activa un velo automático cuando la ventana pierde foco.
      </p>
      <div class="mvx-between">
        <span class={`mvx-pill ${app.proteccionPantalla ? 'mvx-pill-exito' : 'mvx-pill-neutro'}`}>
          <Icono nombre="escudo" tamano={14} />
          {app.proteccionPantalla ? 'Activa' : 'Desactivada'}
        </span>
        <div class="mvx-row">
          <button
            type="button"
            class="mvx-btn"
            onclick={() => app.cambiarProteccionPantalla(!app.proteccionPantalla)}
            data-testid="toggle-proteccion-pantalla"
          >
            {app.proteccionPantalla ? 'Desactivar' : 'Activar'}
          </button>
          <button type="button" class="mvx-btn mvx-btn-tonal" onclick={() => (app.ventanaOculta = true)}>
            Ocultar ahora
          </button>
        </div>
      </div>
    </section>
  </div>

  <!-- Modo y Rol (ARQ-12, ARQ-13, USR-01..07) -->
  <section class="mvx-card mvx-stack" data-testid="card-modo-rol">
    <div class="mvx-between">
      <div class="mvx-stack-sm">
        <h2 class="mvx-h3">Modo de uso y rol del dispositivo</h2>
        <p class="mvx-sub">{t('revincular_advertencia')}</p>
      </div>
      <div class="mvx-row">
        <span class="mvx-pill mvx-pill-info">
          {app.esMultiusuario ? t('modo_multiusuario') : t('modo_monousuario')}
        </span>
        <span class={`mvx-pill ${app.accesoRevocado ? 'mvx-pill-error' : 'mvx-pill-exito'}`}>
          {app.accesoRevocado
            ? t('acceso_revocado_titulo')
            : app.esPrincipal
              ? t('rol_principal')
              : t('rol_secundaria')}
        </span>
      </div>
    </div>

    {#if app.esPrincipal && !app.esMultiusuario}
      <div class="mvx-card-compact mvx-between" data-testid="banner-migrar-ajustes">
        <div class="mvx-stack-sm">
          <strong>{t('empleados_requiere_multi_titulo')}</strong>
          <span class="mvx-pie">{t('empleados_requiere_multi_descripcion')}</span>
        </div>
        <button
          type="button"
          class="mvx-btn mvx-btn-primario"
          disabled={migrando}
          data-testid="btn-migrar-multi-ajustes"
          onclick={migrarAMulti}
        >
          {migrando ? 'Migrando…' : t('accion_migrar_multiusuario')}
        </button>
      </div>
    {/if}

    <div class="mvx-form-grid">
      <div class="mvx-field">
        <label for="aj-modo">Modo</label>
        <select
          id="aj-modo"
          class="mvx-select"
          bind:value={modo}
          onchange={() => {
            if (modo === 'MonoUsuario') rol = 'Principal';
          }}
        >
          <option value="MonoUsuario">{t('modo_monousuario')}</option>
          <option value="Multiusuario">{t('modo_multiusuario')}</option>
        </select>
      </div>
      <div class="mvx-field">
        <label for="aj-rol">Rol</label>
        <select
          id="aj-rol"
          class="mvx-select"
          disabled={modo === 'MonoUsuario'}
          bind:value={rol}
          data-testid="select-rol"
        >
          <option value="Principal">{t('rol_principal')}</option>
          <option value="Secundaria">{t('rol_secundaria')}</option>
        </select>
      </div>
      {#if rol === 'Secundaria'}
        <div class="mvx-field">
          <label for="aj-local">Local asignado</label>
          <select id="aj-local" class="mvx-select" bind:value={localAsigId}>
            {#each app.locales.filter((l) => l.activo) as loc (loc.id)}
              <option value={loc.id}>{loc.nombre}</option>
            {/each}
          </select>
        </div>
      {/if}
    </div>

    {#if requiereRevincular}
      <label class="mvx-row mvx-pie" data-testid="label-confirmar-revincular">
        <input
          type="checkbox"
          bind:checked={confirmarRevincular}
          data-testid="chk-confirmar-revincular"
        />
        Confirmo la re-vinculación explícita de este dispositivo y el cambio de rol persistido.
      </label>
    {/if}

    <div class="mvx-row">
      <button
        type="button"
        class="mvx-btn mvx-btn-primario"
        disabled={cambiandoRol || (requiereRevincular && !confirmarRevincular)}
        onclick={aplicarModoYRol}
        data-testid="btn-aplicar-rol"
      >
        {cambiandoRol
          ? 'Aplicando…'
          : requiereRevincular
            ? t('accion_revincular')
            : 'Aplicar modo / rol'}
      </button>
      {#if app.esPrincipal && app.esMultiusuario}
        <button type="button" class="mvx-btn" onclick={() => app.navegar('empleados')}>
          {t('nav_empleados')}
        </button>
      {/if}
      {#if !app.esPrincipal && !app.accesoRevocado}
        <button
          type="button"
          class="mvx-btn mvx-btn-peligro"
          data-testid="btn-simular-revocacion"
          onclick={simularRevocacionLocal}
        >
          Simular acceso revocado
        </button>
      {/if}
    </div>
  </section>

  <!-- Diagnóstico del núcleo -->
  <section class="mvx-card mvx-stack">
    <div class="mvx-between">
      <h2 class="mvx-h3">Información del núcleo Rust</h2>
      <button type="button" class="mvx-btn" onclick={probarPanicSafety}>
        Verificar puente IPC
      </button>
    </div>
    <dl class="diag-grid">
      <div>
        <dt class="mvx-pie">Versión</dt>
        <dd class="mvx-mono">v{app.info?.version ?? '—'}</dd>
      </div>
      <div>
        <dt class="mvx-pie">Esquema SQLite</dt>
        <dd class="mvx-mono">v{app.info?.version_esquema ?? '—'}</dd>
      </div>
      <div>
        <dt class="mvx-pie">Zona horaria</dt>
        <dd class="mvx-mono">{app.info?.zona_horaria ?? 'America/Havana'}</dd>
      </div>
      <div>
        <dt class="mvx-pie">Entorno</dt>
        <dd class="mvx-mono">{app.enTauri ? 'Tauri 2 nativo' : 'Simulador en memoria (web)'}</dd>
      </div>
    </dl>
    {#if diagPanic}
      <p class="mvx-pie mvx-mono">{diagPanic}</p>
    {/if}
  </section>
</section>

<style>
  .diag-grid {
    margin: 0;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    gap: var(--mvx-espacio-md);
  }
  .diag-grid dd {
    margin: 2px 0 0;
    font-weight: 600;
  }
</style>
