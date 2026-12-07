<script lang="ts">
  // UI-05 / BKP-* — Respaldo cifrado `.mipventax` (exportación e importación atómica).
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import { formatearBytes } from '@/lib/formato';
  import type { ResultadoRespaldoDto } from '@/lib/tipos';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import Icono from '@/componentes/Icono.svelte';

  const fechaIso = new Date().toISOString().slice(0, 10);
  let rutaExport = $state(`mipventax-respaldo-${fechaIso}.mipventax`);
  let passExport = $state('');
  let passConfirm = $state('');
  let exportando = $state(false);
  let etapaExport = $state('');
  let ultimoExport = $state<ResultadoRespaldoDto | null>(null);

  let rutaImport = $state('');
  let passImport = $state('');
  let importando = $state(false);
  let ultimoImport = $state<ResultadoRespaldoDto | null>(null);

  async function exportar(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!rutaExport.trim()) {
      app.notificar('error', 'Ruta requerida', 'Indica el nombre o ruta del archivo destino.');
      return;
    }
    if (passExport.length < 8) {
      app.notificar(
        'error',
        'Contraseña demasiado corta',
        'Usa al menos 8 caracteres para cifrar el respaldo de forma segura.',
      );
      return;
    }
    if (passExport !== passConfirm) {
      app.notificar('error', 'Las contraseñas no coinciden', 'Verifica ambos campos.');
      return;
    }
    exportando = true;
    etapaExport = t('respaldo_etapa', { actual: 1, total: 3, detalle: 'Validando base SQLCipher…' });
    try {
      etapaExport = t('respaldo_etapa', { actual: 2, total: 3, detalle: 'Cifrando archivo .mipventax…' });
      const res = await api.exportarRespaldo(rutaExport.trim(), passExport);
      etapaExport = t('respaldo_etapa', { actual: 3, total: 3, detalle: 'Respaldo completado.' });
      ultimoExport = res;
      passExport = '';
      passConfirm = '';
      app.notificar(
        'exito',
        t('respaldo_guardado', { archivo: res.nombre_archivo }),
        `${formatearBytes(res.bytes_totales)} · ${res.cantidad_locales} local(es)`,
      );
    } catch (err) {
      app.notificarError(err, 'No se pudo exportar el respaldo');
    } finally {
      exportando = false;
      etapaExport = '';
    }
  }

  async function importar(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!rutaImport.trim()) {
      app.notificar('error', 'Archivo requerido', 'Indica la ruta del archivo .mipventax.');
      return;
    }
    importando = true;
    try {
      const res = await api.importarRespaldo(rutaImport.trim(), passImport || null);
      ultimoImport = res;
      passImport = '';
      await app.cargarTodo();
      app.notificar(
        'exito',
        t('respaldo_importado', { archivo: res.nombre_archivo }),
        `${res.cantidad_locales} local(es) restaurado(s).`,
      );
    } catch (err) {
      app.notificarError(err, 'No se pudo importar el respaldo');
    } finally {
      importando = false;
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-respaldo">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_respaldo')}</h1>
      <p class="mvx-sub">
        Copias de seguridad portables y cifradas (`Argon2id` + `XChaCha20-Poly1305`) con todos tus locales, ventas, turnos y catálogo.
      </p>
    </div>
  </div>

  {#if !app.esPrincipal}
    <EstadoBanner
      tipo="advertencia"
      titulo="Solo dispositivo principal"
      mensaje="Las cajas secundarias no pueden exportar ni restaurar respaldos globales."
      codigo="MVX-ROL-001"
    />
  {:else}
    <EstadoBanner
      tipo="info"
      titulo={t('respaldo_contrasena_obligatoria')}
      mensaje="Guarda una copia fuera de este equipo (memoria USB o disco externo) y recuerda tu contraseña: no puede recuperarse si se pierde."
    />

    <div class="mvx-grid-2">
      <!-- Exportar -->
      <form class="mvx-card-elevada mvx-stack" onsubmit={exportar} data-testid="form-exportar-respaldo">
        <div class="mvx-row">
          <Icono nombre="descargar" tamano={20} />
          <h2 class="mvx-h2">{t('accion_exportar_respaldo')}</h2>
        </div>

        <div class="mvx-field">
          <label for="bkp-ruta-out">Ruta / nombre del archivo destino *</label>
          <input id="bkp-ruta-out" class="mvx-input mvx-mono" required bind:value={rutaExport} />
        </div>
        <div class="mvx-field">
          <label for="bkp-pass-out">{t('respaldo_contrasena_etiqueta')} (mín. 8 caracteres) *</label>
          <input
            id="bkp-pass-out"
            type="password"
            class="mvx-input"
            minlength="8"
            required
            autocomplete="new-password"
            bind:value={passExport}
          />
        </div>
        <div class="mvx-field">
          <label for="bkp-pass-conf">Confirmar contraseña *</label>
          <input
            id="bkp-pass-conf"
            type="password"
            class="mvx-input"
            minlength="8"
            required
            autocomplete="new-password"
            bind:value={passConfirm}
          />
        </div>

        {#if etapaExport}
          <p class="mvx-pie" role="status">{etapaExport}</p>
        {/if}

        <button type="submit" class="mvx-btn mvx-btn-primario" disabled={exportando} data-testid="btn-exportar-respaldo">
          <Icono nombre="escudo" tamano={16} />
          {exportando ? 'Exportando…' : t('accion_exportar_respaldo')}
        </button>

        {#if ultimoExport}
          <div class="mvx-card-compact mvx-stack-sm" data-testid="resultado-export">
            <strong>{ultimoExport.nombre_archivo}</strong>
            <span class="mvx-pie mvx-numeral">
              {formatearBytes(ultimoExport.bytes_totales)} · {ultimoExport.cantidad_locales} local(es)
            </span>
            <span class="mvx-pie">{ultimoExport.mensaje}</span>
          </div>
        {/if}
      </form>

      <!-- Importar -->
      <form class="mvx-card mvx-stack" onsubmit={importar} data-testid="form-importar-respaldo">
        <div class="mvx-row">
          <Icono nombre="subir" tamano={20} />
          <h2 class="mvx-h2">{t('accion_importar_respaldo')}</h2>
        </div>
        <p class="mvx-sub">
          Antes de restaurar se valida la firma e integridad y se crea una copia previa automática de seguridad. Si algo falla, tus datos actuales quedan intactos.
        </p>

        <div class="mvx-field">
          <label for="bkp-ruta-in">Ruta del archivo `.mipventax` *</label>
          <input
            id="bkp-ruta-in"
            class="mvx-input mvx-mono"
            required
            placeholder="Ej. /ruta/mipventax-respaldo.mipventax"
            bind:value={rutaImport}
          />
        </div>
        <div class="mvx-field">
          <label for="bkp-pass-in">{t('respaldo_contrasena_etiqueta')}</label>
          <input
            id="bkp-pass-in"
            type="password"
            class="mvx-input"
            autocomplete="current-password"
            placeholder="Contraseña con la que se creó el archivo"
            bind:value={passImport}
          />
        </div>

        <button type="submit" class="mvx-btn" disabled={importando}>
          <Icono nombre="subir" tamano={16} />
          {importando ? 'Restaurando…' : t('accion_importar_respaldo')}
        </button>

        {#if ultimoImport}
          <div class="mvx-card-compact mvx-stack-sm">
            <strong>{ultimoImport.nombre_archivo}</strong>
            <span class="mvx-pie">{ultimoImport.mensaje}</span>
            {#if ultimoImport.advertencias.length > 0}
              <span class="mvx-pie">Avisos: {ultimoImport.advertencias.join(' · ')}</span>
            {/if}
          </div>
        {/if}
      </form>
    </div>
  {/if}
</section>
