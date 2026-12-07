<script lang="ts">
  // MOD-13 / UI-13 — Ayuda local offline, atajos de teclado y guía de códigos MVX-*.
  import { t } from '@/lib/i18n';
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
