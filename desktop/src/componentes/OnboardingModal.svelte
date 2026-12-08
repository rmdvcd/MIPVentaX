<script lang="ts">
  // UI-08 — Asistente de bienvenida (onboarding básico + elección de modo/rol + primer local).
  import { app } from '@/lib/estado.svelte';
  import { api } from '@/lib/ipc';
  import { t } from '@/lib/i18n';
  import type { ModoUsoDto, RolDto } from '@/lib/tipos';
  import Icono from './Icono.svelte';

  let paso = $state<1 | 2 | 3>(1);
  let modo = $state<ModoUsoDto>(app.info?.modo_uso ?? 'MonoUsuario');
  let rol = $state<RolDto>(app.info?.rol ?? 'Principal');
  let localAsignadoId = $state<string>(app.locales[0]?.id ?? '');
  let nombreLocalSecundaria = $state('');
  let nombreLocal = $state('');
  let dirLocal = $state('');
  let guardando = $state(false);

  async function finalizar(): Promise<void> {
    guardando = true;
    try {
      const cambiaRolPersistido = Boolean(app.info?.rol_persistido && app.info.rol !== rol);
      if (rol === 'Principal') {
        if (cambiaRolPersistido) {
          await api.revincularDispositivo({
            nuevo_modo: modo,
            nuevo_rol: 'Principal',
            local_asignado_id: null,
            nombre_local_inicial: null,
            confirmar_cambio_rol: true,
          });
        } else {
          await api.cambiarRolYModo(modo, 'Principal', null);
        }
        if (nombreLocal.trim()) {
          const creado = await api.crearLocal(nombreLocal.trim(), dirLocal.trim() || null);
          await api.seleccionarLocalActivo({ Unico: { local_id: creado.id } });
        }
        if (app.licencia && 'None' in app.licencia) {
          await api.iniciarTrial();
        }
      } else {
        const destino = localAsignadoId || app.locales.find((l) => l.activo)?.id || null;
        const nomProv = destino ? null : nombreLocalSecundaria.trim() || 'Local asignado';
        await api.revincularDispositivo({
          nuevo_modo: 'Multiusuario',
          nuevo_rol: 'Secundaria',
          local_asignado_id: destino,
          nombre_local_inicial: nomProv,
          confirmar_cambio_rol: true,
        });
      }
      await app.cargarTodo();
      app.onboardingAbierto = false;
      app.notificar(
        'exito',
        'Configuración lista',
        'MIPVentaX está preparado para operar sin conexión.',
      );
    } catch (e) {
      app.notificarError(e);
    } finally {
      guardando = false;
    }
  }
</script>

{#if app.onboardingAbierto}
  <div class="mvx-backdrop" role="presentation">
    <div
      class="mvx-modal"
      role="dialog"
      aria-modal="true"
      aria-labelledby="onb-titulo"
      data-testid="modal-onboarding"
    >
      <div class="mvx-between">
        <span class="mvx-pill mvx-pill-info">
          <Icono nombre="info" tamano={14} />
          Paso {paso} de 3
        </span>
        <button
          type="button"
          class="mvx-btn mvx-btn-icono"
          aria-label={t('accion_cerrar')}
          onclick={() => (app.onboardingAbierto = false)}
        >
          <Icono nombre="cerrar" tamano={16} />
        </button>
      </div>

      {#if paso === 1}
        <div class="mvx-stack">
          <h2 id="onb-titulo" class="mvx-h2">Bienvenido a MIPVentaX</h2>
          <p class="mvx-sub">
            Punto de venta e inventario diseñado para negocios en Cuba: funciona <strong>100 % sin conexión</strong>,
            calcula en <strong>CUP exactos</strong> (sin redondeos erróneos) y cifra tu base de datos en este equipo.
          </p>
          <div class="mvx-grid-3">
            <div class="mvx-card-compact mvx-stack-sm">
              <Icono nombre="offline" tamano={20} />
              <strong>Offline-first</strong>
              <span class="mvx-pie">Vende, cierra turno y respalda incluso en modo avión.</span>
            </div>
            <div class="mvx-card-compact mvx-stack-sm">
              <Icono nombre="escudo" tamano={20} />
              <strong>Base cifrada</strong>
              <span class="mvx-pie">SQLCipher AES-256 y respaldos .mipventax con contraseña.</span>
            </div>
            <div class="mvx-card-compact mvx-stack-sm">
              <Icono nombre="locales" tamano={20} />
              <strong>Multi-local</strong>
              <span class="mvx-pie">Inventarios y turnos aislados con vista consolidada.</span>
            </div>
          </div>
        </div>
      {:else if paso === 2}
        <div class="mvx-stack">
          <h2 id="onb-titulo" class="mvx-h2">¿Cómo usarás este equipo?</h2>
          <p class="mvx-sub">
            El mismo binario sirve para dueño y empleados; puedes cambiar esta elección luego desde Ajustes sin perder datos.
          </p>
          <div class="mvx-grid-2">
            <button
              type="button"
              class="opcion"
              aria-pressed={modo === 'MonoUsuario'}
              onclick={() => {
                modo = 'MonoUsuario';
                rol = 'Principal';
              }}
            >
              <strong>{t('modo_monousuario')}</strong>
              <span class="mvx-pie">Un único equipo lleva ventas, inventario, turnos y respaldos.</span>
            </button>
            <button
              type="button"
              class="opcion"
              aria-pressed={modo === 'Multiusuario'}
              onclick={() => (modo = 'Multiusuario')}
            >
              <strong>{t('modo_multiusuario')}</strong>
              <span class="mvx-pie">Un dispositivo principal del dueño y cajas secundarias por local.</span>
            </button>
          </div>
          {#if modo === 'Multiusuario'}
            <div class="mvx-grid-2">
              <button
                type="button"
                class="opcion"
                aria-pressed={rol === 'Principal'}
                onclick={() => (rol = 'Principal')}
              >
                <strong>{t('rol_principal')}</strong>
                <span class="mvx-pie">Acceso total: locales, precios, licencia, respaldo y consolidado.</span>
              </button>
              <button
                type="button"
                class="opcion"
                aria-pressed={rol === 'Secundaria'}
                onclick={() => (rol = 'Secundaria')}
              >
                <strong>{t('rol_secundaria')}</strong>
                <span class="mvx-pie">Limitado a su local asignado. Cubierto por la licencia del dueño.</span>
              </button>
            </div>
            {#if rol === 'Secundaria' && app.locales.filter((l) => l.activo).length > 0}
              <div class="mvx-field">
                <label for="onb-local-sel">Local asignado</label>
                <select id="onb-local-sel" class="mvx-select" bind:value={localAsignadoId}>
                  {#each app.locales.filter((l) => l.activo) as loc (loc.id)}
                    <option value={loc.id}>{loc.nombre}</option>
                  {/each}
                </select>
              </div>
            {:else if rol === 'Secundaria'}
              <div class="mvx-field">
                <label for="onb-local-sec">Nombre del local asignado</label>
                <input
                  id="onb-local-sec"
                  class="mvx-input"
                  placeholder="Ej. Caja Vedado"
                  bind:value={nombreLocalSecundaria}
                />
              </div>
            {/if}
          {/if}
        </div>
      {:else}
        <div class="mvx-stack">
          <h2 id="onb-titulo" class="mvx-h2">Listo para empezar</h2>
          {#if rol === 'Principal'}
            <p class="mvx-sub">
              {#if app.locales.length === 0}
                Crea tu primer local para comenzar a vender. Si no tienes licencia aún, activaremos los 15 días de prueba sin costo.
              {:else}
                Ya tienes {app.locales.length} local(es) registrado(s). Opcionalmente agrega otro ahora o entra directo a Inicio.
              {/if}
            </p>
            <div class="mvx-form-grid">
              <div class="mvx-field">
                <label for="onb-nombre">Nombre del local {app.locales.length > 0 ? '(opcional)' : ''}</label>
                <input
                  id="onb-nombre"
                  class="mvx-input"
                  placeholder="Ej. Cafetería Centro"
                  bind:value={nombreLocal}
                />
              </div>
              <div class="mvx-field">
                <label for="onb-dir">Dirección (opcional)</label>
                <input
                  id="onb-dir"
                  class="mvx-input"
                  placeholder="Ej. Calle 23 #412"
                  bind:value={dirLocal}
                />
              </div>
            </div>
          {:else}
            <p class="mvx-sub">
              Este equipo operará como <strong>Secundaria</strong>, aislado estrictamente a su local asignado.
              Los cierres de turno offline quedarán pendientes de confirmación del dispositivo principal.
            </p>
          {/if}
        </div>
      {/if}

      <div class="mvx-between">
        <div>
          {#if paso > 1}
            <button
              type="button"
              class="mvx-btn"
              onclick={() => (paso = paso === 3 ? 2 : 1)}
            >
              {t('accion_volver')}
            </button>
          {/if}
        </div>
        <div class="mvx-row">
          <button
            type="button"
            class="mvx-btn"
            onclick={() => (app.onboardingAbierto = false)}
          >
            Omitir por ahora
          </button>
          {#if paso < 3}
            <button
              type="button"
              class="mvx-btn mvx-btn-primario"
              onclick={() => (paso = paso === 1 ? 2 : 3)}
            >
              Continuar
            </button>
          {:else}
            <button
              type="button"
              class="mvx-btn mvx-btn-primario"
              disabled={guardando}
              onclick={finalizar}
            >
              {guardando ? t('estado_cargando') : 'Entrar a MIPVentaX'}
            </button>
          {/if}
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .opcion {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    padding: var(--mvx-espacio-md);
    border-radius: var(--mvx-radio-md);
    border: 1.5px solid var(--mvx-color-borde-sutil);
    background-color: var(--mvx-color-superficie);
    text-align: left;
  }
  .opcion[aria-pressed='true'] {
    border-color: var(--mvx-color-acento);
    background-color: var(--mvx-color-acento-contenedor);
    color: var(--mvx-color-sobre-acento-contenedor);
  }
</style>
