<script lang="ts">
  // Cabecera persistente: selector multi-local (UI-02), estado de turno,
  // estado offline (UI-16), badge licencia (UI-09), privacidad (SEC-05) y tema (UI-14).
  import { app } from '@/lib/estado.svelte';
  import { t } from '@/lib/i18n';
  import { formatearFecha } from '@/lib/formato';
  import Icono from './Icono.svelte';

  let valorSelector = $derived.by(() => {
    if (app.localActivo === 'TodosLosLocales') return 'TODOS';
    return app.localActivo.Unico.local_id;
  });

  async function alCambiarLocal(e: Event): Promise<void> {
    const val = (e.currentTarget as HTMLSelectElement).value;
    if (!val) return;
    await app.seleccionarLocal(val);
  }

  let etiquetaLicencia = $derived.by(() => {
    const lic = app.licencia;
    if (!lic) return { texto: 'Sin licencia', clase: 'mvx-pill-neutro' };
    if ('Perpetual' in lic) return { texto: 'Perpetua', clase: 'mvx-pill-exito' };
    if ('Active' in lic) {
      return {
        texto: `Activa · ${formatearFecha(lic.Active.vence_ms)}`,
        clase: 'mvx-pill-exito',
      };
    }
    if ('Trial' in lic) {
      return {
        texto: `Prueba · ${lic.Trial.dias_restantes} d`,
        clase: lic.Trial.dias_restantes <= 3 ? 'mvx-pill-advertencia' : 'mvx-pill-info',
      };
    }
    if ('TrialExpired' in lic || 'Expired' in lic || 'Rejected' in lic) {
      return { texto: 'Licencia vencida', clase: 'mvx-pill-error' };
    }
    return { texto: 'Sin activar', clase: 'mvx-pill-advertencia' };
  });

  let etiquetaSync = $derived.by(() => {
    const s = app.estadoSync;
    if (!s) return { texto: t('sync_estado_sin_conexion'), clase: 'mvx-pill-neutro' };
    switch (s.aviso) {
      case 'AlDia':
        return { texto: t('sync_estado_al_dia'), clase: 'mvx-pill-exito' };
      case 'EsperandoPares':
        return { texto: t('sync_estado_esperando'), clase: 'mvx-pill-info' };
      case 'Conectando':
        return { texto: t('sync_estado_conectando'), clase: 'mvx-pill-info' };
      case 'Sincronizando':
        return { texto: t('sync_estado_sincronizando'), clase: 'mvx-pill-info' };
      case 'ConConflictos':
        return {
          texto: `${t('sync_estado_con_conflictos')} (${s.conflictos_pendientes})`,
          clase: 'mvx-pill-advertencia',
        };
      case 'Error':
        return { texto: t('sync_estado_error'), clase: 'mvx-pill-error' };
      case 'Revocado':
        return { texto: t('sync_estado_revocado'), clase: 'mvx-pill-error' };
      default:
        return s.pendientes > 0
          ? { texto: `Pendientes: ${s.pendientes}`, clase: 'mvx-pill-advertencia' }
          : { texto: t('sync_estado_sin_conexion'), clase: 'mvx-pill-offline' };
    }
  });
</script>

<header class="mvx-topbar">
  <div class="mvx-topbar-left">
    {#if app.esPrincipal}
      <label for="selector-local-activo" class="sr-only">{t('local_selector_etiqueta')}</label>
      <select
        id="selector-local-activo"
        class="mvx-select selector-local"
        data-testid="selector-local"
        value={valorSelector}
        disabled={app.locales.filter((l) => l.activo).length === 0}
        aria-label={t('local_selector_etiqueta')}
        onchange={alCambiarLocal}
      >
        {#if app.locales.filter((l) => l.activo).length === 0}
          <option value="">Sin locales</option>
        {:else}
          {#each app.locales.filter((l) => l.activo) as loc (loc.id)}
            <option value={loc.id}>{loc.nombre}</option>
          {/each}
          <option value="TODOS">{t('local_todos')}</option>
        {/if}
      </select>
    {:else}
      <span
        class="mvx-pill mvx-pill-neutro"
        data-testid="badge-local-fijo"
        title="Local asignado por el dispositivo principal"
      >
        <Icono nombre="locales" tamano={14} />
        {app.nombreLocalCabecera}
      </span>
    {/if}

    {#if app.esVistaConsolidada}
      <span class="mvx-pill mvx-pill-info" data-testid="badge-consolidado">
        <Icono nombre="locales" tamano={14} />
        Consolidado
      </span>
    {:else if app.turnoAbierto}
      <button
        type="button"
        class="mvx-pill mvx-pill-exito pill-btn"
        onclick={() => app.navegar('turno')}
        data-testid="badge-turno"
      >
        <Icono nombre="check" tamano={14} />
        {t('turno_abierto')}
      </button>
    {:else}
      <button
        type="button"
        class="mvx-pill mvx-pill-advertencia pill-btn"
        onclick={() => app.navegar('turno')}
        data-testid="badge-turno"
      >
        <Icono nombre="reloj" tamano={14} />
        {t('turno_cerrado')}
      </button>
    {/if}
  </div>

  <div class="mvx-topbar-right">
    <button
      type="button"
      class={`mvx-pill pill-btn ${etiquetaSync.clase}`}
      onclick={() => app.navegar('sincronizacion')}
      title={t('sync_subtitulo')}
      data-testid="badge-sync"
    >
      <Icono nombre="sync" tamano={14} />
      {etiquetaSync.texto}
    </button>

    <span
      class={`mvx-pill ${app.sinConexion ? 'mvx-pill-advertencia' : 'mvx-pill-offline'}`}
      title={t('estado_sin_conexion_detalle')}
      data-testid="badge-red"
    >
      <Icono nombre={app.sinConexion ? 'offline' : 'escudo'} tamano={14} />
      {app.sinConexion ? t('estado_sin_conexion') : '100 % local'}
    </span>

    {#if app.esPrincipal}
      <button
        type="button"
        class={`mvx-pill pill-btn ${etiquetaLicencia.clase}`}
        onclick={() => app.navegar('licencia')}
        data-testid="badge-licencia"
      >
        <Icono nombre="licencia" tamano={14} />
        {etiquetaLicencia.texto}
      </button>
    {:else if app.accesoRevocado}
      <span class="mvx-pill mvx-pill-error" data-testid="badge-acceso-revocado">
        <Icono nombre="alerta" tamano={14} />
        {t('acceso_revocado_titulo')}
      </span>
    {:else}
      <span class="mvx-pill mvx-pill-info" data-testid="badge-secundaria-vinculada">
        <Icono nombre="escudo" tamano={14} />
        {t('rol_secundaria')}
      </span>
    {/if}

    <button
      type="button"
      class="mvx-btn mvx-btn-icono"
      title={app.proteccionPantalla
        ? 'Protección de pantalla activa (SEC-05). Pulsa para ocultar temporalmente.'
        : 'Ocultar pantalla por privacidad'}
      aria-label="Ocultar pantalla por privacidad"
      data-testid="btn-privacidad"
      onclick={() => (app.ventanaOculta = true)}
    >
      <Icono nombre="candado" tamano={16} />
    </button>

    <button
      type="button"
      class="mvx-btn mvx-btn-icono"
      title={app.tema === 'oscuro' ? 'Cambiar a tema claro' : 'Cambiar a tema oscuro'}
      aria-label={app.tema === 'oscuro' ? 'Cambiar a tema claro' : 'Cambiar a tema oscuro'}
      data-testid="btn-tema"
      onclick={() => app.alternarTemaRapido()}
    >
      <Icono nombre={app.tema === 'oscuro' ? 'sol' : 'luna'} tamano={18} />
    </button>
  </div>
</header>

<style>
  .selector-local {
    min-width: 210px;
    width: auto;
    font-weight: 600;
  }
  .pill-btn {
    border: 1px solid transparent;
    min-height: 34px;
  }
  .pill-btn:hover {
    border-color: currentColor;
  }
</style>
