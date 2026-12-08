<script lang="ts">
  // MOD-11 — Pago electrónico (tarjetas enmascaradas, teléfonos de cobro, QR offline y parser SMS).
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import { extraerDatosSmsCuba } from '@/lib/formato';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import QrLocal from '@/componentes/QrLocal.svelte';

  let numTarjeta = $state('');
  let etqTarjeta = $state('');
  let numTel = $state('');
  let etqTel = $state('');
  let guardandoT = $state(false);
  let guardandoTel = $state(false);

  // Probador SMS bancario offline
  let smsMuestra = $state(
    'Transfermóvil: Pago recibido por 450.00 CUP. Transacción: TM202612069812 desde +53 52345678.',
  );
  let smsResultado = $derived(extraerDatosSmsCuba(smsMuestra));

  async function guardarTarjeta(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!app.localOperativoId) return;
    guardandoT = true;
    try {
      const card = await api.guardarTarjeta(
        app.localOperativoId,
        numTarjeta.trim(),
        etqTarjeta.trim() || 'Tarjeta principal',
      );
      numTarjeta = '';
      etqTarjeta = '';
      await app.cargarDatosLocal();
      app.notificar('exito', 'Tarjeta guardada', `${card.etiqueta} (${card.numero_enmascarado})`);
    } catch (err) {
      app.notificarError(err);
    } finally {
      guardandoT = false;
    }
  }

  async function guardarTelefono(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (!app.localOperativoId) return;
    guardandoTel = true;
    try {
      const tel = await api.guardarTelefono(
        app.localOperativoId,
        numTel.trim(),
        etqTel.trim() || 'Teléfono de cobro',
      );
      numTel = '';
      etqTel = '';
      await app.cargarDatosLocal();
      app.notificar('exito', 'Teléfono guardado', `${tel.etiqueta} (${tel.numero})`);
    } catch (err) {
      app.notificarError(err);
    } finally {
      guardandoTel = false;
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-pago-electronico">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_pago_electronico')}</h1>
      <p class="mvx-sub">
        Tarjetas y teléfonos de confirmación para Transfermóvil / EnZona, QR local y lector SMS sin conexión.
      </p>
    </div>
  </div>

  {#if app.esVistaConsolidada}
    <EstadoBanner
      tipo="info"
      titulo="Vista consolidada"
      mensaje="Selecciona un local específico para administrar sus medios de cobro electrónico."
    />
  {:else}
    {#if !app.esPrincipal}
      <EstadoBanner
        tipo="info"
        titulo="Solo lectura"
        mensaje={t('solo_lectura_secundaria')}
      />
    {/if}
    <div class="mvx-grid-2">
      <!-- Tarjetas -->
      <section class="mvx-card mvx-stack">
        <h2 class="mvx-h2">Tarjetas de cobro (enmascaradas)</h2>
        <p class="mvx-pie">
          El núcleo almacena la tarjeta cifrada y expone únicamente el número enmascarado a la interfaz.
        </p>
        {#if app.tarjetas.length > 0}
          <div class="mvx-stack-sm">
            {#each app.tarjetas as card (card.id)}
              <div class="mvx-card-compact mvx-between">
                <div>
                  <strong>{card.etiqueta}</strong>
                  <div class="mvx-mono mvx-pie">{card.numero_enmascarado}</div>
                </div>
                <QrLocal
                  contenido={`CUP|TARJETA|${card.numero_enmascarado}|${card.etiqueta}`}
                  etiqueta={card.etiqueta}
                  tamano={92}
                />
              </div>
            {/each}
          </div>
        {/if}
        {#if app.esPrincipal}
          <form class="mvx-stack-sm" onsubmit={guardarTarjeta} data-testid="form-guardar-tarjeta">
            <div class="mvx-field">
              <label for="pe-t-num">Número de tarjeta (16 dígitos)</label>
              <input
                id="pe-t-num"
                class="mvx-input mvx-mono"
                required
                placeholder="9205 1234 5678 9012"
                bind:value={numTarjeta}
              />
            </div>
            <div class="mvx-field">
              <label for="pe-t-etq">Etiqueta</label>
              <input
                id="pe-t-etq"
                class="mvx-input"
                placeholder="Ej. BPA Mostrador CUP"
                bind:value={etqTarjeta}
              />
            </div>
            <button type="submit" class="mvx-btn mvx-btn-primario" disabled={guardandoT}>
              {guardandoT ? 'Guardando…' : 'Guardar tarjeta'}
            </button>
          </form>
        {/if}
      </section>

      <!-- Teléfonos -->
      <section class="mvx-card mvx-stack">
        <h2 class="mvx-h2">Teléfonos de confirmación SMS</h2>
        <p class="mvx-pie">
          Números móviles cubanos asociados a tus cuentas para mostrar al cliente al pagar.
        </p>
        {#if app.telefonos.length > 0}
          <div class="mvx-stack-sm">
            {#each app.telefonos as tel (tel.id)}
              <div class="mvx-card-compact mvx-between">
                <div>
                  <strong>{tel.etiqueta}</strong>
                  <div class="mvx-mono mvx-pie">{tel.numero}</div>
                </div>
                <QrLocal
                  contenido={`CUP|TEL|${tel.numero}|${tel.etiqueta}`}
                  etiqueta={tel.numero}
                  tamano={92}
                />
              </div>
            {/each}
          </div>
        {/if}
        {#if app.esPrincipal}
          <form class="mvx-stack-sm" onsubmit={guardarTelefono} data-testid="form-guardar-telefono">
            <div class="mvx-field">
              <label for="pe-tel-num">Teléfono</label>
              <input
                id="pe-tel-num"
                class="mvx-input mvx-mono"
                required
                placeholder="+53 51234567"
                bind:value={numTel}
              />
            </div>
            <div class="mvx-field">
              <label for="pe-tel-etq">Etiqueta</label>
              <input
                id="pe-tel-etq"
                class="mvx-input"
                placeholder="Ej. Caja 1 Transfermóvil"
                bind:value={etqTel}
              />
            </div>
            <button type="submit" class="mvx-btn mvx-btn-primario" disabled={guardandoTel}>
              {guardandoTel ? 'Guardando…' : 'Guardar teléfono'}
            </button>
          </form>
        {/if}
      </section>
    </div>

    <!-- Verificador SMS offline -->
    <section class="mvx-card mvx-stack">
      <h2 class="mvx-h3">Extractor local de SMS bancarios (Transfermóvil / EnZona)</h2>
      <div class="mvx-field">
        <label for="pe-sms">Texto del SMS (procesado 100 % en este equipo)</label>
        <textarea id="pe-sms" class="mvx-textarea" bind:value={smsMuestra}></textarea>
      </div>
      <div class="mvx-row">
        <span class="mvx-pill mvx-pill-info">Canal: {smsResultado.canal ?? 'No detectado'}</span>
        <span class="mvx-pill mvx-pill-exito mvx-mono">
          Referencia: {smsResultado.numero ?? '—'}
        </span>
        <span class="mvx-pill mvx-pill-neutro mvx-mono">
          Teléfono: {smsResultado.telefono ?? '—'}
        </span>
      </div>
    </section>
  {/if}
</section>
