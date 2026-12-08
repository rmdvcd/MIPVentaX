<script lang="ts">
  // MOD-03 / UI-04 — Turno IPV y arqueo de caja por denominaciones CUP exactas.
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import { formatearCup, formatearFechaHora, parsearCupEntero } from '@/lib/formato';
  import { DENOMINACIONES_CUP, type DenominacionConteoDto } from '@/lib/tipos';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';
  import EstadoVacio from '@/componentes/EstadoVacio.svelte';
  import Icono from '@/componentes/Icono.svelte';

  let fondoInicialTexto = $state('2000');
  let responsable = $state('');
  let monedasTexto = $state('0');
  let abriendo = $state(false);
  let cerrando = $state(false);
  let conteoBilletes = $state<Record<number, number>>(
    Object.fromEntries(DENOMINACIONES_CUP.map((d) => [d, 0])),
  );

  let autorDefault = $derived(
    responsable.trim() ||
      (app.perfil ? `${app.perfil.nombre} ${app.perfil.apellidos}`.trim() : '') ||
      'Cajero principal',
  );

  let monedasCentavos = $derived(parsearCupEntero(monedasTexto) ?? 0);

  let totalBilletesCentavos = $derived(
    DENOMINACIONES_CUP.reduce(
      (acc, d) => acc + Math.max(0, Math.trunc(conteoBilletes[d] ?? 0)) * d * 100,
      0,
    ),
  );

  let totalContadoCentavos = $derived(totalBilletesCentavos + monedasCentavos);

  let ventasDelTurno = $derived(
    app.turnoAbierto ? app.ventas.filter((v) => v.turno_id === app.turnoAbierto?.id) : [],
  );

  let efectivoVentasCentavos = $derived(
    ventasDelTurno
      .filter((v) => v.metodo_pago === 'Efectivo')
      .reduce((acc, v) => acc + v.total_centavos, 0),
  );

  let transfVentasCentavos = $derived(
    ventasDelTurno
      .filter((v) => v.metodo_pago !== 'Efectivo')
      .reduce((acc, v) => acc + v.total_centavos, 0),
  );

  let efectivoEsperadoCentavos = $derived(
    (app.turnoAbierto?.fondo_inicial_centavos ?? 0) + efectivoVentasCentavos,
  );

  let descuadreCentavos = $derived(totalContadoCentavos - efectivoEsperadoCentavos);

  function limpiarConteo(): void {
    conteoBilletes = Object.fromEntries(DENOMINACIONES_CUP.map((d) => [d, 0]));
    monedasTexto = '0';
  }

  function sugerirConteoCuadrado(): void {
    let restoPesos = Math.floor(efectivoEsperadoCentavos / 100);
    const restoCent = efectivoEsperadoCentavos % 100;
    const nuevo: Record<number, number> = {};
    for (const d of DENOMINACIONES_CUP) {
      const q = Math.floor(restoPesos / d);
      nuevo[d] = q;
      restoPesos -= q * d;
    }
    conteoBilletes = nuevo;
    monedasTexto = restoCent > 0 ? `0.${String(restoCent).padStart(2, '0')}` : '0';
  }

  async function abrirTurno(): Promise<void> {
    if (!app.localOperativoId) return;
    const fondo = parsearCupEntero(fondoInicialTexto);
    if (fondo === null || fondo < 0) {
      app.notificar('error', 'Fondo inválido', t('error_importe_invalido'));
      return;
    }
    abriendo = true;
    try {
      await api.abrirTurno({
        local_id: app.localOperativoId,
        abierto_por: autorDefault,
        fondo_inicial_centavos: fondo,
      });
      await app.cargarDatosLocal();
      app.notificar('exito', t('turno_abierto'), `Fondo inicial: ${formatearCup(fondo)}`);
    } catch (e) {
      app.notificarError(e);
    } finally {
      abriendo = false;
    }
  }

  async function cerrarTurno(): Promise<void> {
    if (!app.localOperativoId || !app.turnoAbierto) return;
    const billetes: DenominacionConteoDto[] = DENOMINACIONES_CUP.map((pesos) => ({
      pesos,
      cantidad: Math.max(0, Math.trunc(conteoBilletes[pesos] ?? 0)),
    })).filter((b) => b.cantidad > 0);

    cerrando = true;
    try {
      const cerrado = await api.cerrarTurno({
        local_id: app.localOperativoId,
        turno_id: app.turnoAbierto.id,
        cerrado_por: autorDefault,
        billetes,
        monedas_centavos: monedasCentavos,
      });
      limpiarConteo();
      await app.cargarDatosLocal();
      const pendiente = cerrado.estado === 'PendienteConfirmacionCierre';
      const diff =
        (cerrado.total_contado_centavos ?? 0) - (cerrado.efectivo_esperado_centavos ?? 0);
      app.notificar(
        pendiente ? 'info' : 'exito',
        pendiente ? 'Cierre pendiente de confirmación' : t('turno_cerrado'),
        pendiente
          ? 'El dispositivo principal confirmará este cierre al sincronizar.'
          : diff === 0
            ? t('turno_cuadrado')
            : diff > 0
              ? t('turno_diferencia_sobrante', { importe: formatearCup(diff) })
              : t('turno_diferencia_faltante', { importe: formatearCup(Math.abs(diff)) }),
      );
    } catch (e) {
      app.notificarError(e);
    } finally {
      cerrando = false;
    }
  }

  async function confirmarCierreTurno(turnoId: string): Promise<void> {
    if (!app.localOperativo) return;
    try {
      await api.confirmarCierreTurno(
        app.localOperativo.id,
        turnoId,
        app.perfil?.nombre || 'Principal',
      );
      await app.cargarTodo();
      app.notificar('exito', t('turno_cerrado'), 'Cierre de caja secundaria confirmado.');
    } catch (e) {
      app.notificarError(e);
    }
  }
</script>

<section class="mvx-stack" data-testid="vista-turno">
  <div class="mvx-page-head">
    <div class="mvx-stack-sm">
      <h1 class="mvx-h1">{t('nav_turno')}</h1>
      <p class="mvx-sub">
        Apertura de turno IPV, conteo de efectivo por denominaciones cubanas CUP y cierre exacto.
      </p>
    </div>
  </div>

  {#if app.esVistaConsolidada}
    <EstadoBanner
      tipo="info"
      titulo="Vista consolidada activa"
      mensaje="Selecciona un local específico en la cabecera para abrir o cerrar su turno."
    />
  {:else if !app.turnoAbierto}
    <section class="mvx-card-elevada mvx-stack" style="max-width: 560px;">
      <h2 class="mvx-h2">{t('accion_abrir_turno')}</h2>
      <p class="mvx-sub">
        Registra el efectivo inicial disponible en <strong>{app.localOperativo?.nombre}</strong>.
      </p>
      <div class="mvx-form-grid">
        <div class="mvx-field">
          <label for="turno-fondo">{t('turno_fondo_inicial')}</label>
          <input
            id="turno-fondo"
            class="mvx-input mvx-numeral"
            inputmode="decimal"
            bind:value={fondoInicialTexto}
            data-testid="input-fondo-inicial"
          />
        </div>
        <div class="mvx-field">
          <label for="turno-resp">Responsable</label>
          <input
            id="turno-resp"
            class="mvx-input"
            placeholder={autorDefault}
            bind:value={responsable}
          />
        </div>
      </div>
      <div class="mvx-row">
        <button
          type="button"
          class="mvx-btn mvx-btn-primario"
          disabled={abriendo}
          onclick={abrirTurno}
          data-testid="btn-abrir-turno"
        >
          <Icono nombre="check" tamano={18} />
          {abriendo ? 'Abriendo…' : t('accion_abrir_turno')}
        </button>
      </div>
    </section>
  {:else}
    <div class="mvx-grid-kpi">
      <article class="mvx-card-compact mvx-stack-sm">
        <span class="mvx-pie">Estado</span>
        <strong class="mvx-h3">{t('turno_abierto')}</strong>
        <span class="mvx-pie">
          {app.turnoAbierto.abierto_por} · {formatearFechaHora(app.turnoAbierto.abierto_en_ms)}
        </span>
      </article>
      <article class="mvx-card-compact mvx-stack-sm">
        <span class="mvx-pie">Fondo inicial</span>
        <strong class="mvx-h3 mvx-numeral">{formatearCup(app.turnoAbierto.fondo_inicial_centavos)}</strong>
        <span class="mvx-pie">Base de caja</span>
      </article>
      <article class="mvx-card-compact mvx-stack-sm">
        <span class="mvx-pie">Ventas en efectivo</span>
        <strong class="mvx-h3 mvx-numeral">{formatearCup(efectivoVentasCentavos)}</strong>
        <span class="mvx-pie mvx-numeral">{ventasDelTurno.length} ticket(s)</span>
      </article>
      <article class="mvx-card-compact mvx-stack-sm">
        <span class="mvx-pie">Transferencias</span>
        <strong class="mvx-h3 mvx-numeral">{formatearCup(transfVentasCentavos)}</strong>
        <span class="mvx-pie">Transfermóvil / EnZona</span>
      </article>
    </div>

    <section class="mvx-card-elevada mvx-stack">
      <div class="mvx-between">
        <div class="mvx-stack-sm">
          <h2 class="mvx-h2">{t('turno_conteo_billetes')}</h2>
          <p class="mvx-sub">
            Efectivo esperado en caja: <strong class="mvx-numeral">{formatearCup(efectivoEsperadoCentavos)}</strong>
          </p>
        </div>
        <div class="mvx-row">
          <button
            type="button"
            class="mvx-btn mvx-btn-tonal"
            onclick={sugerirConteoCuadrado}
            data-testid="btn-cuadrar-auto"
          >
            Distribuir monto esperado
          </button>
          <button type="button" class="mvx-btn" onclick={limpiarConteo}>
            Limpiar
          </button>
        </div>
      </div>

      {#if !app.esPrincipal}
        <EstadoBanner
          tipo="info"
          titulo="Cierre sin conexión en caja secundaria (USR-08)"
          mensaje="Este cierre quedará en estado «Pendiente de confirmación» hasta que el dispositivo principal lo apruebe."
        />
      {/if}

      <div class="billetes-grid">
        {#each DENOMINACIONES_CUP as denom (denom)}
          {@const cant = conteoBilletes[denom] ?? 0}
          <div class="billete-row mvx-card-compact">
            <div class="mvx-between">
              <strong class="mvx-numeral">{denom} CUP</strong>
              <span class="mvx-pie mvx-numeral">{formatearCup(cant * denom * 100)}</span>
            </div>
            <div class="mvx-row">
              <label for={`billete-${denom}`} class="sr-only">Billetes de {denom} CUP</label>
              <button
                type="button"
                class="mvx-btn mvx-btn-icono"
                aria-label={`Restar billete de ${denom} CUP`}
                onclick={() => (conteoBilletes[denom] = Math.max(0, cant - 1))}
              >
                <Icono nombre="menos" tamano={14} />
              </button>
              <input
                id={`billete-${denom}`}
                type="number"
                min="0"
                step="1"
                class="mvx-input mvx-numeral"
                style="text-align:center;"
                value={cant}
                oninput={(e) => {
                  const n = Number.parseInt((e.currentTarget as HTMLInputElement).value || '0', 10);
                  conteoBilletes[denom] = Number.isFinite(n) && n >= 0 ? n : 0;
                }}
              />
              <button
                type="button"
                class="mvx-btn mvx-btn-icono"
                aria-label={`Sumar billete de ${denom} CUP`}
                onclick={() => (conteoBilletes[denom] = cant + 1)}
              >
                <Icono nombre="mas" tamano={14} />
              </button>
            </div>
          </div>
        {/each}
      </div>

      <div class="mvx-form-grid">
        <div class="mvx-field">
          <label for="turno-monedas">Monedas / centavos sueltos (CUP)</label>
          <input
            id="turno-monedas"
            class="mvx-input mvx-numeral"
            inputmode="decimal"
            bind:value={monedasTexto}
          />
        </div>
        <div class="mvx-field">
          <label for="turno-cerrado-por">Cerrado por</label>
          <input
            id="turno-cerrado-por"
            class="mvx-input"
            placeholder={autorDefault}
            bind:value={responsable}
          />
        </div>
      </div>

      <div class="resumen-arqueo">
        <div>
          <span class="mvx-pie">Total contado</span>
          <strong class="mvx-h2 mvx-numeral">{formatearCup(totalContadoCentavos)}</strong>
        </div>
        <div>
          <span class="mvx-pie">Efectivo esperado</span>
          <strong class="mvx-h2 mvx-numeral">{formatearCup(efectivoEsperadoCentavos)}</strong>
        </div>
        <div>
          <span class="mvx-pie">Diferencia</span>
          <span
            class={`mvx-pill ${
              descuadreCentavos === 0
                ? 'mvx-pill-exito'
                : descuadreCentavos > 0
                  ? 'mvx-pill-info'
                  : 'mvx-pill-error'
            }`}
            style="align-self:flex-start;"
            data-testid="resultado-descuadre"
          >
            <Icono
              nombre={descuadreCentavos === 0 ? 'check' : descuadreCentavos > 0 ? 'info' : 'alerta'}
              tamano={14}
            />
            {#if descuadreCentavos === 0}
              {t('turno_cuadrado')}
            {:else if descuadreCentavos > 0}
              {t('turno_diferencia_sobrante', { importe: formatearCup(descuadreCentavos) })}
            {:else}
              {t('turno_diferencia_faltante', { importe: formatearCup(Math.abs(descuadreCentavos)) })}
            {/if}
          </span>
        </div>
      </div>

      <div class="mvx-row" style="justify-content:flex-end;">
        <button
          type="button"
          class="mvx-btn mvx-btn-primario"
          disabled={cerrando}
          onclick={cerrarTurno}
          data-testid="btn-cerrar-turno"
        >
          <Icono nombre="candado" tamano={16} />
          {cerrando ? 'Cerrando…' : t('accion_cerrar_turno')}
        </button>
      </div>
    </section>
  {/if}

  {#if !app.esVistaConsolidada}
    <section class="mvx-card mvx-stack">
      <h2 class="mvx-h2">Historial de turnos</h2>
      {#if app.turnos.length === 0}
        <EstadoVacio
          titulo="Sin turnos registrados"
          descripcion="Los turnos abiertos y cerrados de este local aparecerán aquí."
        />
      {:else}
        <div class="mvx-table-wrap">
          <table class="mvx-table">
            <thead>
              <tr>
                <th>Estado</th>
                <th>Apertura</th>
                <th>Abrió</th>
                <th class="mvx-num-col">Fondo</th>
                <th class="mvx-num-col">Esperado</th>
                <th class="mvx-num-col">Contado</th>
                <th class="mvx-num-col">Diferencia</th>
              </tr>
            </thead>
            <tbody>
              {#each app.turnos as tr (tr.id)}
                {@const diff =
                  tr.total_contado_centavos !== null && tr.efectivo_esperado_centavos !== null
                    ? tr.total_contado_centavos - tr.efectivo_esperado_centavos
                    : null}
                <tr>
                  <td>
                    {#if tr.estado === 'Abierto'}
                      <span class="mvx-pill mvx-pill-exito">Abierto</span>
                    {:else if tr.estado === 'PendienteConfirmacionCierre'}
                      <div class="mvx-row">
                        <span class="mvx-pill mvx-pill-advertencia">Pendiente</span>
                        {#if app.esPrincipal}
                          <button
                            type="button"
                            class="mvx-btn"
                            data-testid={`btn-confirmar-cierre-turno-${tr.id}`}
                            onclick={() => confirmarCierreTurno(tr.id)}
                          >
                            {t('sync_accion_confirmar_cierre')}
                          </button>
                        {/if}
                      </div>
                    {:else}
                      <span class="mvx-pill mvx-pill-neutro">Cerrado</span>
                    {/if}
                  </td>
                  <td>{formatearFechaHora(tr.abierto_en_ms)}</td>
                  <td>{tr.abierto_por}</td>
                  <td class="mvx-num-col">{formatearCup(tr.fondo_inicial_centavos)}</td>
                  <td class="mvx-num-col">
                    {tr.efectivo_esperado_centavos !== null
                      ? formatearCup(tr.efectivo_esperado_centavos)
                      : '—'}
                  </td>
                  <td class="mvx-num-col">
                    {tr.total_contado_centavos !== null
                      ? formatearCup(tr.total_contado_centavos)
                      : '—'}
                  </td>
                  <td class="mvx-num-col">
                    {#if diff !== null}
                      <span
                        class={`mvx-pill ${diff === 0 ? 'mvx-pill-exito' : diff > 0 ? 'mvx-pill-info' : 'mvx-pill-error'}`}
                      >
                        {diff > 0 ? '+' : ''}{formatearCup(diff)}
                      </span>
                    {:else}
                      —
                    {/if}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </section>
  {/if}
</section>

<style>
  .billetes-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(195px, 1fr));
    gap: var(--mvx-espacio-sm);
  }
  .billete-row {
    display: flex;
    flex-direction: column;
    gap: var(--mvx-espacio-xs);
  }
  .resumen-arqueo {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: var(--mvx-espacio-md);
    padding: var(--mvx-espacio-md);
    border-radius: var(--mvx-radio-md);
    background-color: var(--mvx-color-superficie-sutil);
  }
  .resumen-arqueo > div {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
</style>
