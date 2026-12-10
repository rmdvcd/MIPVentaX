<script lang="ts">
  // MOD-13 / MOD-15 / MOD-17 / MOD-18 / UI-08 / UI-09 — Ayuda local offline, onboarding, ficha técnica y centro de notificaciones.
  import { t } from '@/lib/i18n';
  import { app } from '@/lib/estado.svelte';

  const PASOS_ONBOARDING = [
    {
      modulo: 'Ventas / POS',
      detalle: 'Selecciona productos, aplica descuentos o impuestos y cobra en efectivo CUP o transferencia.',
    },
    {
      modulo: 'Turno y Caja',
      detalle: 'Abre el turno con fondo inicial, registra movimientos de caja y cierra con arqueo de billetes.',
    },
    {
      modulo: 'Inventario',
      detalle: 'Controla existencias por local, insumos, mermas y alertas de stock bajo.',
    },
    {
      modulo: 'Respaldo cifrado',
      detalle: 'Exporta copias cifradas con AEAD/Argon2id hacia USB o almacenamiento local.',
    },
    {
      modulo: 'Sincronización LAN',
      detalle: 'Conecta dispositivos secundarios al Principal sin internet mediante mDNS/QR y resuelve conflictos.',
    },
  ];

  // UI-09: etiqueta corta del estado de licencia (el DTO es una unión etiquetada).
  const etiquetaLicencia = $derived.by<string>(() => {
    const lic = app.licencia;
    if (!lic) return '—';
    if ('Trial' in lic) return `Prueba · ${lic.Trial.dias_restantes} d`;
    if ('TrialExpired' in lic) return 'Prueba vencida';
    if ('Active' in lic) return `Activa · ${lic.Active.tipo}`;
    if ('Perpetual' in lic) return 'Perpetua';
    if ('Expired' in lic) return 'Vencida';
    if ('Rejected' in lic) return 'Rechazada';
    return 'Sin licencia';
  });
</script>

<section class="mvx-stack" data-testid="vista-ayuda">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_ayuda')}</h1>
      <p class="mvx-sub">
        Documentación rápida incluida en la aplicación (disponible sin conexión a internet).
      </p>
    </div>
  </div>

  <div class="mvx-grid-2">
    <article class="mvx-card mvx-stack-sm">
      <h2 class="mvx-h3">Flujo diario recomendado</h2>
      <ol class="guia-lista">
        <li>Selecciona tu local en la cabecera superior.</li>
        <li>Ve a <strong>Turno y caja</strong> y abre el turno con el fondo inicial en CUP.</li>
        <li>Registra cobros en <strong>Venta</strong> (efectivo o transferencia con número de transacción).</li>
        <li>Al terminar la jornada, cuenta tus billetes CUP en <strong>Turno y caja</strong> y cierra el turno.</li>
        <li>Semanalmente (o a diario), exporta un respaldo cifrado en <strong>Respaldo</strong> y guárdalo en una memoria USB.</li>
      </ol>
    </article>

    <article class="mvx-card mvx-stack-sm">
      <h2 class="mvx-h3">Atajos de teclado (escritorio)</h2>
      <div class="mvx-table-wrap">
        <table class="mvx-table">
          <tbody>
            <tr>
              <td><kbd>Alt</kbd> + <kbd>1</kbd></td>
              <td>Ir a Inicio</td>
            </tr>
            <tr>
              <td><kbd>Alt</kbd> + <kbd>2</kbd></td>
              <td>Ir a Venta (mostrador POS)</td>
            </tr>
            <tr>
              <td><kbd>Alt</kbd> + <kbd>3</kbd></td>
              <td>Ir a Turno y caja</td>
            </tr>
            <tr>
              <td><kbd>Alt</kbd> + <kbd>4</kbd></td>
              <td>Ir a Inventario</td>
            </tr>
            <tr>
              <td><kbd>Alt</kbd> + <kbd>L</kbd></td>
              <td>Activar velo de privacidad (SEC-05)</td>
            </tr>
            <tr>
              <td><kbd>Esc</kbd></td>
              <td>Ocultar velo o cerrar notificación</td>
            </tr>
          </tbody>
        </table>
      </div>
    </article>
  </div>

  <article class="mvx-card mvx-stack-sm">
    <h2 class="mvx-h3">Significado de códigos de aviso (`MVX-*`)</h2>
    <div class="mvx-table-wrap">
      <table class="mvx-table">
        <thead>
          <tr>
            <th>Prefijo</th>
            <th>Significado</th>
            <th>Qué hacer</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td class="mvx-mono"><strong>MVX-TRN-*</strong></td>
            <td>Regla de turno de caja</td>
            <td>Abre un turno antes de vender o cierra el turno activo antes de abrir otro.</td>
          </tr>
          <tr>
            <td class="mvx-mono"><strong>MVX-LOC-*</strong></td>
            <td>Regla de local / aislamiento</td>
            <td>Verifica que el local esté activo y asignado a tu dispositivo.</td>
          </tr>
          <tr>
            <td class="mvx-mono"><strong>MVX-ROL-*</strong></td>
            <td>Permiso exclusivo de Principal</td>
            <td>Realiza esta acción desde el equipo principal del dueño.</td>
          </tr>
          <tr>
            <td class="mvx-mono"><strong>MVX-LIC-*</strong></td>
            <td>Validación de licencia offline</td>
            <td>Comprueba el identificador del equipo y pega la clave completa sin recortes.</td>
          </tr>
          <tr>
            <td class="mvx-mono"><strong>MVX-BKP-*</strong></td>
            <td>Respaldo o restauración cifrada</td>
            <td>Revisa la contraseña del archivo `.mipventax` y permisos de escritura.</td>
          </tr>
        </tbody>
      </table>
    </div>
  </article>
  <article class="mvx-card mvx-stack-sm" data-testid="onboarding-panel">
    <div class="mvx-row-between">
      <div>
        <h2 class="mvx-h3">{t('onboarding_titulo')}</h2>
        <p class="mvx-sub">{t('onboarding_subtitulo')}</p>
      </div>
      {#if app.onboardingCompletado}
        <span class="mvx-badge mvx-badge-exito" data-testid="onboarding-badge-completado">
          {t('onboarding_completado')}
        </span>
      {:else}
        <span class="mvx-badge mvx-badge-info">
          Paso {app.onboardingPaso + 1} / {PASOS_ONBOARDING.length}
        </span>
      {/if}
    </div>
    <p>
      <strong>{PASOS_ONBOARDING[app.onboardingPaso].modulo}:</strong>
      {PASOS_ONBOARDING[app.onboardingPaso].detalle}
    </p>
    <div class="mvx-row">
      {#if !app.onboardingCompletado}
        {#if app.onboardingPaso + 1 < PASOS_ONBOARDING.length}
          <button
            class="mvx-btn mvx-btn-primario"
            data-testid="btn-onboarding-siguiente"
            onclick={() => app.avanzarOnboarding(PASOS_ONBOARDING.length)}
          >
            {t('onboarding_btn_siguiente')}
          </button>
        {:else}
          <button
            class="mvx-btn mvx-btn-primario"
            data-testid="btn-onboarding-completar"
            onclick={() => app.completarOnboarding()}
          >
            {t('onboarding_btn_completar')}
          </button>
        {/if}
      {:else}
        <button
          class="mvx-btn mvx-btn-secundario"
          data-testid="btn-onboarding-reiniciar"
          onclick={() => app.reiniciarOnboarding()}
        >
          {t('onboarding_btn_iniciar')}
        </button>
      {/if}
    </div>
  </article>

  <div class="mvx-grid-2">
    <article class="mvx-card mvx-stack-sm" data-testid="ficha-tecnica-soporte">
      <h2 class="mvx-h3">{t('ayuda_ficha_tecnica')}</h2>
      <p class="mvx-sub">Versión: v{app.actualizacion.version_actual}</p>
      <p class="mvx-sub">Licencia: {etiquetaLicencia}</p>
      <p class="mvx-sub">Modo: Offline-first · SQLCipher + Argon2id</p>
    </article>

    <article class="mvx-card mvx-stack-sm" data-testid="centro-notificaciones">
      <div class="mvx-row-between">
        <h2 class="mvx-h3">{t('notificaciones_titulo')}</h2>
        {#if app.centroNotificaciones.length > 0}
          <button
            class="mvx-btn mvx-btn-secundario"
            data-testid="btn-limpiar-notificaciones"
            onclick={() => app.limpiarNotificacionesCentro()}
          >
            {t('notificaciones_limpiar')}
          </button>
        {/if}
      </div>
      {#if app.centroNotificaciones.length === 0}
        <p class="mvx-sub">{t('notificaciones_vacio')}</p>
      {:else}
        <ul class="guia-lista">
          {#each app.centroNotificaciones as notif (notif.id)}
            <li>
              <strong>[{notif.tipo}] {notif.titulo}:</strong> {notif.mensaje}
              {#if !notif.leida}
                <button
                  class="mvx-btn mvx-btn-secundario"
                  onclick={() => app.marcarNotificacionLeida(notif.id)}
                >
                  {t('notificaciones_marcar_leida')}
                </button>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    </article>
  </div>
</section>

<style>
  .guia-lista {
    margin: 0;
    padding-left: 1.25rem;
    display: flex;
    flex-direction: column;
    gap: var(--mvx-espacio-xs);
    color: var(--mvx-color-texto-secundario);
  }
  kbd {
    font-family: var(--mvx-fuente-mono);
    font-size: var(--mvx-texto-pie-tamano);
    padding: 2px 6px;
    border-radius: var(--mvx-radio-xs);
    border: 1px solid var(--mvx-color-borde);
    background-color: var(--mvx-color-superficie-sutil);
  }
</style>
