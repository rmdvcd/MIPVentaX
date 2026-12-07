<script lang="ts">
  // MOD-13 / UI-09 — Licencia offline (solo Principal; la verificación criptográfica vive 100% en Rust).
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import { formatearFecha } from '@/lib/formato';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import Icono from '@/componentes/Icono.svelte';

  let claveEntrada = $state('');
  let activando = $state(false);
  let iniciandoTrial = $state(false);

  async function copiarHuella(): Promise<void> {
    const huella = app.info?.resumen_dispositivo ?? '';
    if (!huella) return;
    try {
      await navigator.clipboard.writeText(huella);
      app.notificar('exito', 'Identificador copiado', huella);
    } catch {
      app.notificar('info', 'Identificador del equipo', huella);
    }
  }

  async function iniciarTrial(): Promise<void> {
    iniciandoTrial = true;
    try {
      app.licencia = await api.iniciarTrial();
      app.notificar('exito', 'Prueba iniciada', 'Tienes 15 días completos sin conexión.');
    } catch (e) {
      app.notificarError(e);
    } finally {
      iniciandoTrial = false;
    }
  }

  async function activar(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!claveEntrada.trim()) return;
    activando = true;
    try {
      app.licencia = await api.activarLicencia(claveEntrada.trim());
      claveEntrada = '';
      app.notificar('exito', 'Licencia activada', 'Tu licencia fue verificada localmente.');
    } catch (err) {
      app.notificarError(err, 'No se pudo activar la licencia');
    } finally {
      activando = false;
    }
  }

  let resumenEstado = $derived.by(() => {
    const lic = app.licencia;
    if (!lic) {
      return { tipo: 'info' as const, titulo: 'Consultando licencia…', detalle: '' };
    }
    if ('Perpetual' in lic) {
      return {
        tipo: 'exito' as const,
        titulo: t('licencia_perpetua'),
        detalle: `ID: ${lic.Perpetual.lic_id} · Emisor: ${lic.Perpetual.huella_emisor}`,
      };
    }
    if ('Active' in lic) {
      return {
        tipo: 'exito' as const,
        titulo: t('licencia_activa', { fecha: formatearFecha(lic.Active.vence_ms) }),
        detalle: `Plan: ${lic.Active.tipo} · ID: ${lic.Active.lic_id} · Emisor: ${lic.Active.huella_emisor}`,
      };
    }
    if ('Trial' in lic) {
      return {
        tipo: lic.Trial.dias_restantes <= 3 ? ('advertencia' as const) : ('info' as const),
        titulo: t('licencia_trial_dias', { dias: lic.Trial.dias_restantes }),
        detalle: `Vence el ${formatearFecha(lic.Trial.vence_ms)}.`,
      };
    }
    if ('TrialExpired' in lic) {
      return {
        tipo: 'error' as const,
        titulo: 'Período de prueba vencido',
        detalle: t('licencia_trial_vencida'),
      };
    }
    if ('Expired' in lic) {
      return {
        tipo: 'error' as const,
        titulo: `Licencia ${lic.Expired.tipo} vencida`,
        detalle: `Venció el ${formatearFecha(lic.Expired.vencio_en_ms)}. ${t('licencia_vencida')}`,
      };
    }
    if ('Rejected' in lic) {
      return {
        tipo: 'error' as const,
        titulo: 'Licencia rechazada',
        detalle: lic.Rejected.motivo,
      };
    }
    return {
      tipo: 'advertencia' as const,
      titulo: 'Sin licencia activada',
      detalle: 'Puedes iniciar 15 días de prueba o pegar una clave emitida para este equipo.',
    };
  });
</script>

<section class="mvx-stack" data-testid="vista-licencia">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_licencia')}</h1>
      <p class="mvx-sub">
        Activación 100 % sin conexión. Una licencia en el dispositivo principal cubre todos tus locales y cajas secundarias.
      </p>
    </div>
  </div>

  {#if !app.esPrincipal}
    <EstadoBanner
      tipo="advertencia"
      titulo="Solo dispositivo principal"
      mensaje="La licencia se gestiona únicamente desde el equipo del dueño."
      codigo="MVX-ROL-001"
    />
  {:else}
    <EstadoBanner
      tipo={resumenEstado.tipo}
      titulo={resumenEstado.titulo}
      mensaje={resumenEstado.detalle}
    />

    <div class="mvx-grid-2">
      <section class="mvx-card mvx-stack">
        <h2 class="mvx-h3">1. Identificador de este equipo</h2>
        <p class="mvx-sub">
          Comparte este código resumido con el soporte de MIPVentaX cuando solicites una licencia (Mensual, Trimestral, Anual o Perpetua).
        </p>
        <div class="mvx-card-compact mvx-between">
          <code class="mvx-mono" style="word-break:break-all;" data-testid="huella-dispositivo">
            {app.info?.resumen_dispositivo ?? '—'}
          </code>
          <button type="button" class="mvx-btn" onclick={copiarHuella}>
            Copiar
          </button>
        </div>
        {#if app.licencia && 'None' in app.licencia}
          <button
            type="button"
            class="mvx-btn mvx-btn-tonal"
            disabled={iniciandoTrial}
            onclick={iniciarTrial}
          >
            {iniciandoTrial ? 'Iniciando…' : 'Iniciar prueba gratuita de 15 días'}
          </button>
        {/if}
      </section>

      <form class="mvx-card mvx-stack" onsubmit={activar} data-testid="form-licencia">
        <h2 class="mvx-h3">2. {t('accion_activar_licencia')}</h2>
        <p class="mvx-sub">
          Pega el paquete de licencia firmado (`MVX1-…` o JSON) recibido por correo, WhatsApp o archivo local.
        </p>
        <div class="mvx-field">
          <label for="lic-clave">Clave o archivo de licencia *</label>
          <textarea
            id="lic-clave"
            class="mvx-textarea mvx-mono"
            required
            placeholder="Pega aquí la licencia firmada…"
            bind:value={claveEntrada}
          ></textarea>
        </div>
        <div class="mvx-between">
          <span class="mvx-pie">Verificación local sin internet</span>
          <button type="submit" class="mvx-btn mvx-btn-primario" disabled={activando}>
            <Icono nombre="escudo" tamano={16} />
            {activando ? 'Verificando…' : t('accion_activar_licencia')}
          </button>
        </div>
      </form>
    </div>

    <div class="mvx-card-compact mvx-pie">
      Nota de transparencia: aunque una licencia venza, <strong>nunca bloqueamos tus respaldos</strong>. Siempre podrás exportar una copia cifrada completa desde el módulo Respaldo.
    </div>
  {/if}
</section>
