<script lang="ts">
  // MOD-14 — Sincronización cifrada (SYN-01..15, ARQ-17, USR-08, SEC-04, SEC-11).
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import { formatearFechaHora } from '@/lib/formato';
  import QrLocal from '@/componentes/QrLocal.svelte';
  import Icono from '@/componentes/Icono.svelte';
  import type {
    AnuncioPrincipalDto,
    ConfigHotspotDto,
    ModoTransporteDto,
    PoliticaConflictoDto,
    QrVinculacionDto,
    ResolucionConflictoDto,
    ResultadoSyncDto,
  } from '@/lib/tipos';

  let transporte = $state<ModoTransporteDto>(
    app.estadoSync?.transporte_preferido ?? 'WifiMdns',
  );
  let politica = $state<PoliticaConflictoDto>(
    app.estadoSync?.politica_conflicto ?? 'PrincipalDecide',
  );
  let relayUrl = $state<string>(app.estadoSync?.relay_url ?? '');
  let relaySala = $state<string>(app.estadoSync?.relay_sala ?? '');

  let localQrId = $state<string>(
    app.localOperativoId ?? app.locales.find((l) => l.activo)?.id ?? '',
  );
  let qrGenerado = $state<QrVinculacionDto | null>(null);
  let hotspotInfo = $state<ConfigHotspotDto | null>(null);
  let ssidCustom = $state<string>('');

  let qrEntrada = $state<string>('');
  let nombreCaja = $state<string>('');
  let direccionManual = $state<string>('');
  let anuncios = $state<AnuncioPrincipalDto[]>([]);
  let ultimoResultado = $state<ResultadoSyncDto | null>(null);
  let ocupado = $state<boolean>(false);

  let localesActivos = $derived(app.locales.filter((l) => l.activo));
  let turnosPendientes = $derived(
    app.turnos.filter((tu) => tu.estado === 'PendienteConfirmacionCierre'),
  );
  let esMultiusuario = $derived(app.info?.modo_uso === 'Multiusuario');

  $effect(() => {
    if (!localQrId && localesActivos.length > 0) {
      localQrId = localesActivos[0]!.id;
    }
  });

  $effect(() => {
    const s = app.estadoSync;
    if (s) {
      transporte = s.transporte_preferido;
      politica = s.politica_conflicto;
      relayUrl = s.relay_url ?? '';
      relaySala = s.relay_sala ?? '';
    }
  });

  function textoAviso(): string {
    const s = app.estadoSync;
    if (!s) return t('sync_estado_sin_conexion');
    switch (s.aviso) {
      case 'EsperandoPares':
        return t('sync_estado_esperando');
      case 'Conectando':
        return t('sync_estado_conectando');
      case 'Sincronizando':
        return t('sync_estado_sincronizando');
      case 'AlDia':
        return t('sync_estado_al_dia');
      case 'ConConflictos':
        return t('sync_estado_con_conflictos');
      case 'Error':
        return t('sync_estado_error');
      case 'Revocado':
        return t('sync_estado_revocado');
      default:
        return t('sync_estado_sin_conexion');
    }
  }

  async function migrarMulti(): Promise<void> {
    ocupado = true;
    try {
      await api.migrarAMultiusuario();
      await app.cargarTodo();
      app.notificar('exito', 'Modo varios dispositivos activado', 'Ya puedes vincular secundarias.');
    } catch (e) {
      app.notificarError(e);
    } finally {
      ocupado = false;
    }
  }

  async function guardarConfig(): Promise<void> {
    ocupado = true;
    try {
      await api.configurarSync({
        transporte_preferido: transporte,
        politica_conflicto: politica,
        relay_url: relayUrl.trim() || null,
        relay_sala: relaySala.trim() || null,
      });
      await app.cargarSync();
      app.notificar('exito', 'Preferencias guardadas', 'Transporte y política actualizados.');
    } catch (e) {
      app.notificarError(e);
    } finally {
      ocupado = false;
    }
  }

  async function alternarServidor(): Promise<void> {
    ocupado = true;
    try {
      if (app.estadoSync?.servidor_activo) {
        await api.detenerServidorSync();
        app.notificar('info', 'Receptor detenido', 'El equipo dejó de aceptar conexiones LAN.');
      } else {
        const st = await api.iniciarServidorSync(47832, 47831);
        app.notificar(
          'exito',
          'Receptor LAN activo',
          st.direccion_servidor ? `Escuchando en ${st.direccion_servidor}` : 'Listo para pares.',
        );
      }
      await app.cargarSync();
    } catch (e) {
      app.notificarError(e);
    } finally {
      ocupado = false;
    }
  }

  async function generarQr(): Promise<void> {
    if (!localQrId) return;
    ocupado = true;
    try {
      qrGenerado = await api.generarQrVinculacion(localQrId, 900);
      app.notificar('exito', 'QR efímero generado', 'Válido durante 15 minutos.');
    } catch (e) {
      app.notificarError(e);
    } finally {
      ocupado = false;
    }
  }

  async function prepararHotspot(): Promise<void> {
    ocupado = true;
    try {
      hotspotInfo = await api.prepararHotspotSync(ssidCustom.trim() || null);
      app.notificar('info', 'Guía de hotspot lista', `SSID sugerido: ${hotspotInfo.ssid}`);
    } catch (e) {
      app.notificarError(e);
    } finally {
      ocupado = false;
    }
  }

  async function vincularQr(): Promise<void> {
    if (!qrEntrada.trim()) return;
    ocupado = true;
    try {
      await api.vincularConQr(qrEntrada.trim(), nombreCaja.trim() || null);
      qrEntrada = '';
      await app.cargarTodo();
      app.notificar('exito', 'Dispositivo emparejado', 'Pulsa sincronizar para bajar la copia.');
    } catch (e) {
      app.notificarError(e);
    } finally {
      ocupado = false;
    }
  }

  async function descubrir(): Promise<void> {
    ocupado = true;
    try {
      anuncios = await api.descubrirPrincipalesSync(47831, 600);
      if (anuncios.length === 0) {
        app.notificar('info', 'Sin resultados en red', 'Asegúrate de compartir Wi-Fi o hotspot.');
      }
    } catch (e) {
      app.notificarError(e);
    } finally {
      ocupado = false;
    }
  }

  async function sincronizar(forzarCopia: boolean): Promise<void> {
    ocupado = true;
    try {
      ultimoResultado = await api.sincronizarAhora(
        direccionManual.trim() || null,
        forzarCopia,
      );
      await app.cargarTodo();
      if (ultimoResultado.cierre_remoto_aplicado) {
        app.notificar('error', t('sync_estado_revocado'), t('error_sync_cierre_remoto'));
      } else {
        app.notificar(
          'exito',
          'Sincronización completada',
          `Enviados: ${ultimoResultado.enviados_aplicados} · Recibidos: ${ultimoResultado.recibidos_aplicados}`,
        );
      }
    } catch (e) {
      app.notificarError(e);
    } finally {
      ocupado = false;
    }
  }

  async function resolverConflicto(
    conflictoId: string,
    resolucion: ResolucionConflictoDto,
  ): Promise<void> {
    ocupado = true;
    try {
      await api.resolverConflictoSync(
        conflictoId,
        resolucion,
        app.perfil?.nombre || 'Principal',
      );
      await app.cargarTodo();
      app.notificar('exito', 'Conflicto resuelto', 'Decisión registrada en auditoría.');
    } catch (e) {
      app.notificarError(e);
    } finally {
      ocupado = false;
    }
  }

  async function confirmarCierre(localId: string, turnoId: string): Promise<void> {
    ocupado = true;
    try {
      await api.confirmarCierreTurno(localId, turnoId, app.perfil?.nombre || 'Principal');
      await app.cargarTodo();
      app.notificar('exito', 'Turno cerrado', 'Confirmación encolada para la secundaria.');
    } catch (e) {
      app.notificarError(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<section class="mvx-section" data-testid="vista-sincronizacion">
  <header class="mvx-page-head">
    <div>
      <h1>{t('nav_sincronizacion')}</h1>
      <p class="mvx-muted">{t('sync_subtitulo')}</p>
    </div>
    <span class="mvx-pill mvx-pill-info" data-testid="sync-aviso-actual">
      <Icono nombre="sync" tamano={14} />
      {textoAviso()}
    </span>
  </header>

  <!-- Resumen de contadores (`SYN-12`: OperacionesEnCurso) -->
  <div class="mvx-kpi-grid sync-kpis">
    <article class="mvx-card">
      <span class="mvx-muted">Pendientes</span>
      <strong class="mvx-kpi-val" data-testid="kpi-sync-pendientes">
        {app.estadoSync?.pendientes ?? 0}
      </strong>
    </article>
    <article class="mvx-card">
      <span class="mvx-muted">Aplicados</span>
      <strong class="mvx-kpi-val">{app.estadoSync?.aplicados ?? 0}</strong>
    </article>
    <article class="mvx-card">
      <span class="mvx-muted">Conflictos</span>
      <strong class="mvx-kpi-val">{app.estadoSync?.conflictos_pendientes ?? 0}</strong>
    </article>
    <article class="mvx-card">
      <span class="mvx-muted">Cierres por confirmar</span>
      <strong class="mvx-kpi-val">{app.estadoSync?.turnos_por_confirmar ?? 0}</strong>
    </article>
  </div>

  {#if app.estadoSync?.ultimo_sync_en_ms}
    <p class="mvx-muted sync-meta">
      Última sincronización: {formatearFechaHora(app.estadoSync.ultimo_sync_en_ms)}
      · Clave pública local (64 hex): <code>{app.estadoSync.clave_publica_local_hex.slice(0, 16)}…</code>
    </p>
  {:else if app.estadoSync}
    <p class="mvx-muted sync-meta">
      Sin sincronizaciones previas · Clave pública local (64 hex):
      <code>{app.estadoSync.clave_publica_local_hex.slice(0, 16)}…</code>
    </p>
  {/if}

  {#if app.esPrincipal && !esMultiusuario}
    <article class="mvx-card sync-card" data-testid="card-sync-migrar">
      <h2>Activa el modo varios dispositivos</h2>
      <p class="mvx-muted">
        Tu negocio funciona hoy en un solo dispositivo. Activa el modo multiusuario sin perder
        datos para sincronizar cajas secundarias por hotspot, Wi-Fi o relay cifrado extremo a
        extremo.
      </p>
      <button
        type="button"
        class="mvx-btn mvx-btn-primario"
        disabled={ocupado}
        onclick={migrarMulti}
        data-testid="btn-sync-migrar-multi"
      >
        Activar modo varios dispositivos
      </button>
    </article>
  {/if}

  <!-- Transporte y política de conflictos (`SYN-01..04`, `SYN-13`) -->
  <article class="mvx-card sync-card">
    <h2>Transporte y política de conflictos</h2>
    <div class="sync-form-grid">
      <label class="mvx-field">
        <span>Transporte preferido</span>
        <select
          class="mvx-select"
          bind:value={transporte}
          data-testid="select-sync-transporte"
        >
          <option value="Hotspot">{t('sync_transporte_hotspot')}</option>
          <option value="WifiMdns">{t('sync_transporte_wifi')}</option>
          <option value="RelayE2ee">{t('sync_transporte_relay')}</option>
        </select>
      </label>

      <label class="mvx-field">
        <span>Conflictos en campos mutables</span>
        <select
          class="mvx-select"
          bind:value={politica}
          data-testid="select-sync-politica"
        >
          <option value="PrincipalDecide">{t('sync_politica_principal')}</option>
          <option value="LastWriteWins">{t('sync_politica_lww')}</option>
        </select>
      </label>

      {#if transporte === 'RelayE2ee'}
        <label class="mvx-field">
          <span>Servidor relay (host:puerto, cifrado extremo a extremo)</span>
          <input
            type="text"
            class="mvx-input"
            bind:value={relayUrl}
            placeholder="192.168.1.10:47890"
            data-testid="input-sync-relay-url"
          />
        </label>
        <label class="mvx-field">
          <span>Sala opaca (64 hex, opcional)</span>
          <input
            type="text"
            class="mvx-input"
            bind:value={relaySala}
            placeholder="Se genera automáticamente si se deja vacía"
          />
        </label>
      {/if}
    </div>
    <p class="mvx-muted">
      Las ventas, movimientos de stock y movimientos de caja son inmutables (append-only) y nunca
      se sobrescriben.
    </p>
    <div class="sync-actions">
      <button
        type="button"
        class="mvx-btn mvx-btn-primario"
        disabled={ocupado}
        onclick={guardarConfig}
        data-testid="btn-sync-guardar-config"
      >
        {t('accion_guardar')}
      </button>
    </div>
  </article>

  {#if app.esPrincipal && esMultiusuario}
    <!-- Panel del Principal: receptor LAN + QR + Hotspot (`SYN-01..06`, `ARQ-17`) -->
    <article class="mvx-card sync-card" data-testid="panel-sync-principal">
      <h2>Receptor y vinculación por QR (Principal)</h2>
      <div class="sync-actions">
        <button
          type="button"
          class={app.estadoSync?.servidor_activo ? 'mvx-btn' : 'mvx-btn mvx-btn-primario'}
          disabled={ocupado}
          onclick={alternarServidor}
          data-testid="btn-sync-servidor"
        >
          {app.estadoSync?.servidor_activo
            ? t('sync_accion_detener_servidor')
            : t('sync_accion_iniciar_servidor')}
        </button>
        {#if app.estadoSync?.direccion_servidor}
          <span class="mvx-pill mvx-pill-exito" data-testid="sync-dir-servidor">
            {app.estadoSync.direccion_servidor}
          </span>
        {/if}
      </div>

      <div class="sync-form-grid">
        <label class="mvx-field">
          <span>Local asignado para el QR</span>
          <select class="mvx-select" bind:value={localQrId} data-testid="select-sync-local-qr">
            {#each localesActivos as loc (loc.id)}
              <option value={loc.id}>{loc.nombre}</option>
            {/each}
          </select>
        </label>
        <div class="sync-actions align-end">
          <button
            type="button"
            class="mvx-btn"
            disabled={ocupado || !localQrId}
            onclick={generarQr}
            data-testid="btn-sync-generar-qr"
          >
            {t('sync_accion_generar_qr')}
          </button>
        </div>
      </div>

      {#if qrGenerado}
        <div class="sync-qr-box" data-testid="box-sync-qr">
          <QrLocal
            contenido={qrGenerado.qr_texto}
            etiqueta={`QR de vinculación para ${qrGenerado.local_nombre}`}
            tamano={172}
          />
          <div class="sync-qr-info">
            <strong>{qrGenerado.local_nombre}</strong>
            <p class="mvx-muted">
              Token efímero: <code>{qrGenerado.token_resumen}</code> · Expira:
              {formatearFechaHora(qrGenerado.expira_en_ms)}
            </p>
            <textarea
              class="mvx-input sync-qr-text"
              readonly
              rows={3}
              aria-label="Texto del código QR de vinculación"
              value={qrGenerado.qr_texto}
            ></textarea>
          </div>
        </div>
      {/if}

      <hr class="sync-sep" />
      <h3>{t('sync_accion_preparar_hotspot')}</h3>
      <div class="sync-form-grid">
        <label class="mvx-field">
          <span>Nombre de red (SSID, opcional)</span>
          <input
            type="text"
            class="mvx-input"
            bind:value={ssidCustom}
            placeholder="MIPVentaX-MiNegocio"
          />
        </label>
        <div class="sync-actions align-end">
          <button
            type="button"
            class="mvx-btn"
            disabled={ocupado}
            onclick={prepararHotspot}
            data-testid="btn-sync-hotspot"
          >
            {t('sync_accion_preparar_hotspot')}
          </button>
        </div>
      </div>
      {#if hotspotInfo}
        <div class="sync-hotspot-box" data-testid="box-sync-hotspot">
          <p>
            <strong>SSID:</strong> <code>{hotspotInfo.ssid}</code> ·
            <strong>Clave WPA2:</strong> <code>{hotspotInfo.clave_wpa2}</code>
          </p>
          <p class="mvx-muted">
            Plataforma: {hotspotInfo.plataforma} · {hotspotInfo.mecanismo}
          </p>
          <ol class="sync-pasos">
            {#each hotspotInfo.pasos as paso (paso)}
              <li>{paso}</li>
            {/each}
          </ol>
        </div>
      {/if}
    </article>
  {/if}

  {#if !app.esPrincipal}
    <!-- Panel de Secundaria: emparejar QR, descubrir y sincronizar (`SYN-05..10`) -->
    <article class="mvx-card sync-card" data-testid="panel-sync-secundaria">
      <h2>Conexión con el dispositivo Principal</h2>
      <div class="sync-form-grid">
        <label class="mvx-field">
          <span>Dirección manual (host:puerto, opcional)</span>
          <input
            type="text"
            class="mvx-input"
            bind:value={direccionManual}
            placeholder={app.estadoSync?.direccion_remota ?? '192.168.43.1:47832'}
          />
        </label>
        <div class="sync-actions align-end">
          <button
            type="button"
            class="mvx-btn mvx-btn-primario"
            disabled={ocupado}
            onclick={() => sincronizar(false)}
            data-testid="btn-sync-ahora"
          >
            {t('sync_accion_sincronizar')}
          </button>
          <button
            type="button"
            class="mvx-btn"
            disabled={ocupado}
            onclick={() => sincronizar(true)}
          >
            {t('sync_copia_inicial')}
          </button>
          <button type="button" class="mvx-btn" disabled={ocupado} onclick={descubrir}>
            {t('sync_accion_descubrir')}
          </button>
        </div>
      </div>

      {#if anuncios.length > 0}
        <ul class="sync-list">
          {#each anuncios as a (a.principal_device_id)}
            <li class="sync-list-item">
              <span><strong>{a.negocio_nombre}</strong> · <code>{a.endpoint}</code></span>
              <button
                type="button"
                class="mvx-btn"
                onclick={() => (direccionManual = a.endpoint)}
              >
                Usar
              </button>
            </li>
          {/each}
        </ul>
      {/if}

      <hr class="sync-sep" />
      <h3>{t('sync_accion_emparejar_qr')}</h3>
      <div class="sync-form-grid">
        <label class="mvx-field">
          <span>Código QR (MVXSYNC1:…)</span>
          <textarea
            class="mvx-input"
            rows={2}
            bind:value={qrEntrada}
            placeholder="MVXSYNC1:..."
          ></textarea>
        </label>
        <label class="mvx-field">
          <span>Nombre de esta caja / empleado</span>
          <input type="text" class="mvx-input" bind:value={nombreCaja} placeholder="Caja 1" />
        </label>
      </div>
      <div class="sync-actions">
        <button
          type="button"
          class="mvx-btn"
          disabled={ocupado || !qrEntrada.trim()}
          onclick={vincularQr}
        >
          {t('sync_accion_emparejar_qr')}
        </button>
      </div>
    </article>
  {/if}

  {#if app.esPrincipal && turnosPendientes.length > 0}
    <!-- Confirmación de cierres de turno offline (`USR-08`) -->
    <article class="mvx-card sync-card" data-testid="panel-sync-turnos-pendientes">
      <h2>{t('sync_turnos_pendientes_titulo')}</h2>
      <ul class="sync-list">
        {#each turnosPendientes as tu (tu.id)}
          <li class="sync-list-item">
            <div>
              <strong>Turno #{tu.id.slice(0, 8)}</strong>
              <span class="mvx-muted">
                · Abierto por {tu.abierto_por} · Cierre solicitado por
                {tu.cerrado_por ?? tu.abierto_por}
              </span>
            </div>
            <button
              type="button"
              class="mvx-btn mvx-btn-primario"
              disabled={ocupado}
              onclick={() => confirmarCierre(tu.local_id, tu.id)}
            >
              {t('sync_accion_confirmar_cierre')}
            </button>
          </li>
        {/each}
      </ul>
    </article>
  {/if}

  <!-- Conflictos mutables pendientes (`SYN-13`) -->
  <article class="mvx-card sync-card">
    <h2>{t('sync_conflictos_titulo')}</h2>
    {#if app.conflictosSync.length === 0}
      <p class="mvx-muted">{t('sync_conflictos_vacio')}</p>
    {:else}
      <ul class="sync-list">
        {#each app.conflictosSync as c (c.id)}
          <li class="sync-list-item sync-conf-item">
            <div>
              <strong>{c.descripcion}</strong> ({c.tipo_entidad})
              <p class="mvx-muted">Origen: {c.origen_dispositivo_id}</p>
            </div>
            {#if app.esPrincipal}
              <div class="sync-actions">
                <button
                  type="button"
                  class="mvx-btn"
                  disabled={ocupado}
                  onclick={() => resolverConflicto(c.id, 'ConservarPrincipal')}
                >
                  {t('sync_conservar_principal')}
                </button>
                <button
                  type="button"
                  class="mvx-btn mvx-btn-primario"
                  disabled={ocupado}
                  onclick={() => resolverConflicto(c.id, 'AplicarSecundaria')}
                >
                  {t('sync_aplicar_secundaria')}
                </button>
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  </article>

  <!-- Bandeja persistente de comandos (`SYN-07`, `SYN-15`) -->
  <article class="mvx-card sync-card" data-testid="panel-sync-bandeja">
    <h2>{t('sync_bandeja_titulo')}</h2>
    {#if app.bandejaSync.length === 0}
      <p class="mvx-muted">{t('sync_bandeja_vacia')}</p>
    {:else}
      <div class="mvx-table-wrap">
        <table class="mvx-table">
          <thead>
            <tr>
              <th>Tipo</th>
              <th>Huella</th>
              <th>Origen</th>
              <th>Estado</th>
              <th>Intentos</th>
            </tr>
          </thead>
          <tbody>
            {#each app.bandejaSync as cmd (cmd.id)}
              <tr>
                <td>{cmd.tipo_comando}</td>
                <td><code>{cmd.huella.slice(0, 12)}…</code></td>
                <td>{cmd.origen.slice(0, 14)}</td>
                <td>{cmd.estado}</td>
                <td>{cmd.intentos}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </article>
</section>

<style>
  .sync-kpis {
    margin-bottom: 0.75rem;
  }
  .sync-meta {
    margin-bottom: 1rem;
    font-size: 0.875rem;
    word-break: break-word;
  }
  .sync-card {
    margin-bottom: 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }
  .sync-form-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 0.75rem;
  }
  .sync-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: center;
  }
  .align-end {
    align-items: flex-end;
  }
  .sync-qr-box {
    display: flex;
    flex-wrap: wrap;
    gap: 1rem;
    align-items: flex-start;
    padding: 0.75rem;
    border-radius: 10px;
    border: 1px solid var(--mvx-borde, #d4d8df);
  }
  .sync-qr-info {
    flex: 1 1 240px;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  .sync-qr-text {
    font-family: monospace;
    font-size: 0.75rem;
  }
  .sync-sep {
    border: none;
    border-top: 1px solid var(--mvx-borde, #d4d8df);
    margin: 0.25rem 0;
  }
  .sync-hotspot-box {
    padding: 0.75rem;
    border-radius: 10px;
    border: 1px solid var(--mvx-borde, #d4d8df);
  }
  .sync-pasos {
    margin: 0.5rem 0 0 1.25rem;
  }
  .sync-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  .sync-list-item {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 0;
    border-bottom: 1px solid var(--mvx-borde, #d4d8df);
  }
  .sync-conf-item:last-child,
  .sync-list-item:last-child {
    border-bottom: none;
  }
</style>
