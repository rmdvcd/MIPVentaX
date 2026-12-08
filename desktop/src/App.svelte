<script lang="ts">
  // ARQ-05 — Aplicación raíz MIPVentaX Desktop (Svelte 5 + Tauri 2).
  import { onMount } from 'svelte';
  import { app } from '@/lib/estado.svelte';
  import { t } from '@/lib/i18n';
  import BarraLateral from '@/componentes/BarraLateral.svelte';
  import Cabecera from '@/componentes/Cabecera.svelte';
  import ToastHost from '@/componentes/ToastHost.svelte';
  import VeloPrivacidad from '@/componentes/VeloPrivacidad.svelte';
  import OnboardingModal from '@/componentes/OnboardingModal.svelte';
  import BloqueoLicencia from '@/componentes/BloqueoLicencia.svelte';
  import BloqueoRevocado from '@/componentes/BloqueoRevocado.svelte';
  import BloqueoActualizacion from '@/componentes/BloqueoActualizacion.svelte';
  import EstadoBanner from '@/componentes/EstadoBanner.svelte';

  import VistaInicio from '@/vistas/VistaInicio.svelte';
  import VistaVenta from '@/vistas/VistaVenta.svelte';
  import VistaTurno from '@/vistas/VistaTurno.svelte';
  import VistaInventario from '@/vistas/VistaInventario.svelte';
  import VistaProductos from '@/vistas/VistaProductos.svelte';
  import VistaInsumos from '@/vistas/VistaInsumos.svelte';
  import VistaServicios from '@/vistas/VistaServicios.svelte';
  import VistaPrecios from '@/vistas/VistaPrecios.svelte';
  import VistaRegistros from '@/vistas/VistaRegistros.svelte';
  import VistaPagoElectronico from '@/vistas/VistaPagoElectronico.svelte';
  import VistaLocales from '@/vistas/VistaLocales.svelte';
  import VistaEmpleados from '@/vistas/VistaEmpleados.svelte';
  import VistaSincronizacion from '@/vistas/VistaSincronizacion.svelte';
  import VistaPerfil from '@/vistas/VistaPerfil.svelte';
  import VistaLicencia from '@/vistas/VistaLicencia.svelte';
  import VistaRespaldo from '@/vistas/VistaRespaldo.svelte';
  import VistaAjustes from '@/vistas/VistaAjustes.svelte';
  import VistaAyuda from '@/vistas/VistaAyuda.svelte';

  onMount(() => {
    void app.inicializar();

    const onOnline = () => {
      app.sinConexion = false;
    };
    const onOffline = () => {
      app.sinConexion = true;
    };
    const onVisibilidad = () => {
      if (document.hidden && app.proteccionPantalla) {
        app.ventanaOculta = true;
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && app.ventanaOculta) {
        app.ventanaOculta = false;
        return;
      }
      if (!e.altKey) return;
      if (e.key === '1') app.navegar('inicio');
      else if (e.key === '2') app.navegar('venta');
      else if (e.key === '3') app.navegar('turno');
      else if (e.key === '4') app.navegar('inventario');
      else if (e.key.toLowerCase() === 'l') app.ventanaOculta = true;
    };

    window.addEventListener('online', onOnline);
    window.addEventListener('offline', onOffline);
    document.addEventListener('visibilitychange', onVisibilidad);
    window.addEventListener('keydown', onKeyDown);

    return () => {
      window.removeEventListener('online', onOnline);
      window.removeEventListener('offline', onOffline);
      document.removeEventListener('visibilitychange', onVisibilidad);
      window.removeEventListener('keydown', onKeyDown);
      app.limpiarEventos();
    };
  });

  // UI-09: aun con licencia vencida se permiten Licencia, Respaldo, Registros (lectura), Ajustes y Ayuda.
  let rutaPermitidaEnBloqueo = $derived(
    app.ruta === 'licencia' ||
      app.ruta === 'respaldo' ||
      app.ruta === 'registros' ||
      app.ruta === 'ajustes' ||
      app.ruta === 'ayuda',
  );
</script>

<a class="skip-link" href="#contenido-principal">Saltar al contenido principal</a>

<!-- Región aria-live para lectores de pantalla (UI-13) -->
<div class="sr-only" aria-live="polite" aria-atomic="true">
  {app.anuncioA11y}
</div>

<div class="mvx-shell">
  <BarraLateral />

  <div class="mvx-main-wrap">
    <Cabecera />

    <main id="contenido-principal" class="mvx-content" tabindex="-1">
      {#if app.cargando}
        <section class="mvx-card mvx-stack" role="status">
          <h1 class="mvx-h2">{t('estado_cargando')}</h1>
          <p class="mvx-sub">Abriendo base de datos local cifrada…</p>
        </section>
      {:else if app.errorFatal}
        <EstadoBanner
          tipo="error"
          titulo={t('estado_error_titulo')}
          mensaje={app.errorFatal.mensaje}
          codigo={app.errorFatal.code}
          accionTexto={t('accion_reintentar')}
          alAccionar={() => void app.inicializar()}
        />
      {:else if app.accesoRevocado && app.ruta !== 'ajustes' && app.ruta !== 'ayuda'}
        <BloqueoRevocado />
        <BloqueoActualizacion />
      {:else if app.licenciaBloqueada && !rutaPermitidaEnBloqueo}
        <BloqueoLicencia />
      {:else if app.ruta === 'inicio'}
        <VistaInicio />
      {:else if app.ruta === 'venta'}
        <VistaVenta />
      {:else if app.ruta === 'turno'}
        <VistaTurno />
      {:else if app.ruta === 'inventario'}
        <VistaInventario />
      {:else if app.ruta === 'productos'}
        <VistaProductos />
      {:else if app.ruta === 'insumos'}
        <VistaInsumos />
      {:else if app.ruta === 'servicios'}
        <VistaServicios />
      {:else if app.ruta === 'precios'}
        <VistaPrecios />
      {:else if app.ruta === 'registros'}
        <VistaRegistros />
      {:else if app.ruta === 'pago-electronico'}
        <VistaPagoElectronico />
      {:else if app.ruta === 'locales'}
        <VistaLocales />
      {:else if app.ruta === 'empleados'}
        <VistaEmpleados />
      {:else if app.ruta === 'sincronizacion'}
        <VistaSincronizacion />
      {:else if app.ruta === 'perfil'}
        <VistaPerfil />
      {:else if app.ruta === 'licencia'}
        <VistaLicencia />
      {:else if app.ruta === 'respaldo'}
        <VistaRespaldo />
      {:else if app.ruta === 'ajustes'}
        <VistaAjustes />
      {:else if app.ruta === 'ayuda'}
        <VistaAyuda />
      {/if}
    </main>
  </div>
</div>

<OnboardingModal />
<VeloPrivacidad />
<ToastHost />
