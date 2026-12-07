<script lang="ts">
  // UI-09 — Bloqueo claro cuando la licencia o prueba está vencida/rechazada.
  // LIC-08: nunca retiene datos; permite activar licencia o exportar respaldo cifrado.
  import { app } from '@/lib/estado.svelte';
  import { t } from '@/lib/i18n';
  import Icono from './Icono.svelte';

  let detalle = $derived.by(() => {
    const l = app.licencia;
    if (!l) return t('licencia_vencida');
    if ('TrialExpired' in l) return t('licencia_trial_vencida');
    if ('Expired' in l) return `${t('licencia_vencida')} (${l.Expired.tipo})`;
    if ('Rejected' in l) return `${t('licencia_rechazada')} ${l.Rejected.motivo}`;
    return 'Activa una licencia o inicia el período de prueba de 15 días para continuar.';
  });
</script>

<section
  class="mvx-card-elevada mvx-stack"
  role="alert"
  data-testid="bloqueo-licencia"
  style="max-width: 640px; margin: var(--mvx-espacio-xl) auto;"
>
  <span class="mvx-pill mvx-pill-error" style="align-self: flex-start;">
    <Icono nombre="candado" tamano={15} />
    Operaciones bloqueadas · Licencia requerida
  </span>
  <h1 class="mvx-h1">Tu licencia necesita atención</h1>
  <p class="mvx-sub">{detalle}</p>
  <p class="mvx-sub">
    Tus datos permanecen seguros y cifrados en este equipo. Puedes exportar un respaldo cifrado en cualquier momento o activar una nueva clave sin conexión.
  </p>
  <div class="mvx-row">
    {#if app.esPrincipal}
      <button
        type="button"
        class="mvx-btn mvx-btn-primario"
        onclick={() => app.navegar('licencia')}
      >
        <Icono nombre="licencia" tamano={16} />
        {t('accion_activar_licencia')}
      </button>
      <button
        type="button"
        class="mvx-btn"
        onclick={() => app.navegar('respaldo')}
      >
        <Icono nombre="respaldo" tamano={16} />
        {t('accion_exportar_respaldo')}
      </button>
    {:else}
      <span class="mvx-pie">
        Contacta al dispositivo principal del dueño para renovar la licencia del negocio.
      </span>
    {/if}
    <button type="button" class="mvx-btn" onclick={() => app.navegar('registros')}>
      Ver historial (solo lectura)
    </button>
  </div>
</section>
