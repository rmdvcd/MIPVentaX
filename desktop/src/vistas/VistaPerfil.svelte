<script lang="ts">
  // MOD-12 / USR-04 — Perfil del negocio y del titular (solo editable por Principal).
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';

  let nombre = $state(app.perfil?.nombre ?? '');
  let apellidos = $state(app.perfil?.apellidos ?? '');
  let ci = $state(app.perfil?.ci ?? '');
  let telefono = $state(app.perfil?.telefono ?? '');
  let nombreNegocio = $state(app.perfil?.nombre_negocio ?? '');
  let tarjetaId = $state(app.perfil?.tarjeta_pago_id ?? '');
  let telefonoId = $state(app.perfil?.telefono_pago_id ?? '');
  let guardando = $state(false);

  $effect(() => {
    if (app.perfil) {
      nombre = app.perfil.nombre;
      apellidos = app.perfil.apellidos;
      ci = app.perfil.ci ?? '';
      telefono = app.perfil.telefono ?? '';
      nombreNegocio = app.perfil.nombre_negocio;
      tarjetaId = app.perfil.tarjeta_pago_id ?? '';
      telefonoId = app.perfil.telefono_pago_id ?? '';
    }
  });

  async function guardar(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!app.info) return;
    guardando = true;
    try {
      const actualizado = await api.guardarPerfil({
        nombre: nombre.trim(),
        apellidos: apellidos.trim(),
        ci: ci.trim() || null,
        telefono: telefono.trim() || null,
        nombre_negocio: nombreNegocio.trim(),
        logo_path: app.perfil?.logo_path ?? null,
        tarjeta_pago_id: tarjetaId || null,
        telefono_pago_id: telefonoId || null,
        rol: app.info.rol,
        modo_uso: app.info.modo_uso,
      });
      app.perfil = actualizado;
      app.notificar('exito', 'Perfil guardado', actualizado.nombre_negocio);
    } catch (err) {
      app.notificarError(err);
    } finally {
      guardando = false;
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-perfil">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_perfil')}</h1>
      <p class="mvx-sub">
        Datos del negocio y titular utilizados en comprobantes locales y en la cabecera de la barra lateral.
      </p>
    </div>
  </div>

  {#if !app.esPrincipal}
    <EstadoBanner
      tipo="info"
      titulo="Solo lectura"
      mensaje={t('solo_lectura_secundaria')}
    />
  {/if}

  <form class="mvx-card mvx-stack" style="max-width: 760px;" onsubmit={guardar}>
    <div class="mvx-form-grid">
      <div class="mvx-field">
        <label for="pf-neg">Nombre del negocio *</label>
        <input
          id="pf-neg"
          class="mvx-input"
          required
          disabled={!app.esPrincipal}
          bind:value={nombreNegocio}
        />
      </div>
      <div class="mvx-field">
        <label for="pf-nom">Nombre del titular *</label>
        <input
          id="pf-nom"
          class="mvx-input"
          required
          disabled={!app.esPrincipal}
          bind:value={nombre}
        />
      </div>
      <div class="mvx-field">
        <label for="pf-ape">Apellidos *</label>
        <input
          id="pf-ape"
          class="mvx-input"
          required
          disabled={!app.esPrincipal}
          bind:value={apellidos}
        />
      </div>
      <div class="mvx-field">
        <label for="pf-ci">{t('cliente_ci_etiqueta')}</label>
        <input
          id="pf-ci"
          class="mvx-input mvx-mono"
          maxlength="11"
          disabled={!app.esPrincipal}
          bind:value={ci}
        />
      </div>
      <div class="mvx-field">
        <label for="pf-tel">Teléfono de contacto</label>
        <input
          id="pf-tel"
          class="mvx-input mvx-mono"
          disabled={!app.esPrincipal}
          bind:value={telefono}
        />
      </div>
      <div class="mvx-field">
        <label for="pf-tarjeta">Tarjeta predeterminada</label>
        <select id="pf-tarjeta" class="mvx-select" disabled={!app.esPrincipal} bind:value={tarjetaId}>
          <option value="">Ninguna</option>
          {#each app.tarjetas as card (card.id)}
            <option value={card.id}>{card.etiqueta} ({card.numero_enmascarado})</option>
          {/each}
        </select>
      </div>
      <div class="mvx-field">
        <label for="pf-tel-pago">Teléfono de cobro predeterminado</label>
        <select
          id="pf-tel-pago"
          class="mvx-select"
          disabled={!app.esPrincipal}
          bind:value={telefonoId}
        >
          <option value="">Ninguno</option>
          {#each app.telefonos as tel (tel.id)}
            <option value={tel.id}>{tel.etiqueta} ({tel.numero})</option>
          {/each}
        </select>
      </div>
    </div>

    <div class="mvx-between">
      <span class="mvx-pie">
        Rol actual: <strong>{app.esPrincipal ? t('rol_principal') : t('rol_secundaria')}</strong>
      </span>
      {#if app.esPrincipal}
        <button
          type="submit"
          class="mvx-btn mvx-btn-primario"
          disabled={guardando}
          data-testid="btn-guardar-perfil"
        >
          {guardando ? 'Guardando…' : t('accion_guardar')}
        </button>
      {/if}
    </div>
  </form>

  <div class="mvx-tarjeta mvx-pila-sm" data-testid="tarjeta-actualizacion">
    <h2 class="mvx-h2">{t('actualizacion_titulo')}</h2>
    <p class="mvx-sub">
      {t('actualizacion_version_actual')}: <strong class="mvx-mono">v{app.actualizacion.version_actual}</strong>
      {#if app.actualizacion.version_disponible}
        · {t('actualizacion_version_disponible')}: <strong class="mvx-mono">v{app.actualizacion.version_disponible}</strong>
      {/if}
    </p>
    <p class="mvx-sub" data-testid="estado-actualizacion">
      {#if app.actualizacion.estado === 'AlDia'}
        {t('actualizacion_estado_al_dia')}
      {:else if app.actualizacion.estado === 'Disponible'}
        {t('actualizacion_estado_disponible')}
      {:else if app.actualizacion.estado === 'BloqueadaObligatoria'}
        {t('actualizacion_estado_obligatoria')}
      {:else}
        {t('actualizacion_listo_reiniciar')}
      {/if}
    </p>
    {#if app.actualizacion.respaldo_previo_ruta}
      <p class="mvx-insignia mvx-insignia-exito">
        {t('actualizacion_respaldo_previo')}: {app.actualizacion.respaldo_previo_ruta}
      </p>
    {/if}
    <div class="mvx-acciones-fila">
      <button
        type="button"
        class="mvx-btn mvx-btn-secundario"
        data-testid="btn-comprobar-actualizacion"
        onclick={() => void app.comprobarActualizacion()}
      >
        {t('actualizacion_btn_comprobar')}
      </button>
      {#if app.actualizacion.estado === 'Disponible' || app.actualizacion.estado === 'BloqueadaObligatoria'}
        <button
          type="button"
          class="mvx-btn mvx-btn-primario"
          data-testid="btn-instalar-actualizacion"
          onclick={() => void app.instalarActualizacion()}
        >
          {t('actualizacion_btn_descargar')}
        </button>
      {:else if app.actualizacion.estado === 'ListoParaReiniciar'}
        <button
          type="button"
          class="mvx-btn mvx-btn-primario"
          data-testid="btn-reiniciar-actualizacion"
          onclick={() => void app.reiniciarTrasActualizar()}
        >
          {t('actualizacion_btn_reiniciar')}
        </button>
      {/if}
    </div>
  </div>
</section>
