// Estado reactivo global (Svelte 5 runes). Cero lógica de negocio persistente:
// cada mutación invoca a `api.*` (`mipventax-tauri` -> `MIPVentaXCore`).

import { api, esEntornoTauri, normalizarError, suscribirEvento } from './ipc';
import { generarUuidV4 } from './formato';
import {
  EVENTOS_TAURI,
  type ClienteFijoDto,
  type ComandoSyncDto,
  type ConflictoSyncDto,
  type ConsolidadoDto,
  type ErrorComando,
  type EstadoLicenciaDto,
  type EstadoSyncDto,
  type InfoNucleoDto,
  type InsumoDto,
  type LocalActivoDto,
  type LocalDto,
  type NivelToast,
  type OrdenRetenida,
  type PerfilDto,
  type PreferenciaTema,
  type ProductoDto,
  type RegistroAuditoriaDto,
  type ResumenLocalDto,
  type RutaApp,
  type ServicioDto,
  type TarjetaCobroDto,
  type TelefonoCobroDto,
  type ToastItem,
  type TurnoDto,
  type VentaDto,
  type VinculacionDto,
} from './tipos';

const RANGO_INICIO_MS = 0;
const RANGO_FIN_MS = 4_102_444_800_000; // 2100-01-01T00:00:00Z

class AlmacenApp {
  ruta = $state<RutaApp>('inicio');
  tema = $state<PreferenciaTema>('claro');
  proteccionPantalla = $state<boolean>(true);
  proteccionNativaAplicada = $state<boolean>(true);
  ventanaOculta = $state<boolean>(false);
  sinConexion = $state<boolean>(true);
  enTauri = $state<boolean>(esEntornoTauri());
  cargando = $state<boolean>(true);
  errorFatal = $state<ErrorComando | null>(null);
  onboardingAbierto = $state<boolean>(false);
  anuncioA11y = $state<string>('');
  periodoDias = $state<1 | 7 | 30 | 365>(30);

  info = $state<InfoNucleoDto | null>(null);
  licencia = $state<EstadoLicenciaDto | null>(null);
  estadoSync = $state<EstadoSyncDto | null>(null);
  bandejaSync = $state<ComandoSyncDto[]>([]);
  conflictosSync = $state<ConflictoSyncDto[]>([]);
  locales = $state<LocalDto[]>([]);
  vinculaciones = $state<VinculacionDto[]>([]);
  localActivo = $state<LocalActivoDto>('TodosLosLocales');
  resumen = $state<ResumenLocalDto | null>(null);
  consolidado = $state<ConsolidadoDto | null>(null);
  turnoAbierto = $state<TurnoDto | null>(null);
  turnos = $state<TurnoDto[]>([]);
  productos = $state<ProductoDto[]>([]);
  insumos = $state<InsumoDto[]>([]);
  servicios = $state<ServicioDto[]>([]);
  ventas = $state<VentaDto[]>([]);
  clientes = $state<ClienteFijoDto[]>([]);
  tarjetas = $state<TarjetaCobroDto[]>([]);
  telefonos = $state<TelefonoCobroDto[]>([]);
  perfil = $state<PerfilDto | null>(null);
  auditoria = $state<RegistroAuditoriaDto[]>([]);

  toasts = $state<ToastItem[]>([]);
  ordenesRetenidas = $state<OrdenRetenida[]>([]);
  carrito = $state<import('./tipos').ItemCarrito[]>([]);
  clienteCarritoId = $state<string | null>(null);

  private unlisteners: Array<() => void> = [];

  subtotalCarritoCentavos = $derived.by<number>(() => {
    let total = 0n;
    for (const it of this.carrito) {
      const prod = BigInt(Math.trunc(it.precio_unitario_centavos)) * BigInt(Math.trunc(it.cantidad_milesimas));
      total += (prod + 500n) / 1000n;
    }
    return Number(total);
  });

  agregarProductoAlCarrito(prod: ProductoDto, deltaMilesimas = 1000): void {
    const idx = this.carrito.findIndex((i) => i.producto_id === prod.id);
    if (idx >= 0) {
      const actual = this.carrito[idx];
      const nueva = actual.cantidad_milesimas + deltaMilesimas;
      if (nueva <= 0) {
        this.carrito = this.carrito.filter((i) => i.producto_id !== prod.id);
      } else {
        this.carrito = this.carrito.map((i, k) =>
          k === idx ? { ...i, cantidad_milesimas: nueva } : i,
        );
      }
      return;
    }
    if (deltaMilesimas <= 0) return;
    this.carrito = [
      ...this.carrito,
      {
        producto_id: prod.id,
        nombre: prod.nombre,
        categoria: prod.categoria,
        precio_unitario_centavos: prod.precio_venta_centavos,
        precio_costo_centavos: prod.precio_costo_centavos,
        cantidad_milesimas: deltaMilesimas,
        stock_disponible_milesimas: prod.cantidad_milesimas,
      },
    ];
  }

  fijarCantidadCarrito(productoId: string, cantidadMilesimas: number): void {
    if (cantidadMilesimas <= 0) {
      this.carrito = this.carrito.filter((i) => i.producto_id !== productoId);
      return;
    }
    this.carrito = this.carrito.map((i) =>
      i.producto_id === productoId ? { ...i, cantidad_milesimas: cantidadMilesimas } : i,
    );
  }

  limpiarCarrito(): void {
    this.carrito = [];
    this.clienteCarritoId = null;
  }

  retenerOrdenActual(etiqueta?: string): void {
    if (this.carrito.length === 0 || !this.localOperativoId) return;
    const numero = this.ordenesRetenidas.length + 1;
    const nueva: OrdenRetenida = {
      id: generarUuidV4(),
      etiqueta: etiqueta?.trim() || `Orden #${numero}`,
      creada_ms: Date.now(),
      local_id: this.localOperativoId,
      items: this.carrito.map((i) => ({ ...i })),
      cliente_fijo_id: this.clienteCarritoId,
    };
    this.ordenesRetenidas = [nueva, ...this.ordenesRetenidas];
    this.limpiarCarrito();
    this.notificar('info', 'Orden retenida', `${nueva.etiqueta} guardada en espera.`);
  }

  recuperarOrden(ordenId: string): void {
    const found = this.ordenesRetenidas.find((o) => o.id === ordenId);
    if (!found) return;
    this.carrito = found.items.map((i) => ({ ...i }));
    this.clienteCarritoId = found.cliente_fijo_id;
    this.ordenesRetenidas = this.ordenesRetenidas.filter((o) => o.id !== ordenId);
    this.notificar('info', 'Orden recuperada', found.etiqueta);
  }

  eliminarOrdenRetenida(ordenId: string): void {
    this.ordenesRetenidas = this.ordenesRetenidas.filter((o) => o.id !== ordenId);
  }

  esPrincipal = $derived(this.info?.rol === 'Principal');

  esMultiusuario = $derived(this.info?.modo_uso === 'Multiusuario');

  accesoRevocado = $derived(
    this.info?.rol === 'Secundaria' && Boolean(this.info?.acceso_revocado),
  );

  esVistaConsolidada = $derived(this.localActivo === 'TodosLosLocales' && this.esPrincipal);

  localOperativoId = $derived.by<string | null>(() => {
    if (this.localActivo !== 'TodosLosLocales') {
      return this.localActivo.Unico.local_id;
    }
    const primero = this.locales.find((l) => l.activo);
    return primero ? primero.id : null;
  });

  localOperativo = $derived.by<LocalDto | null>(() => {
    const id = this.localOperativoId;
    if (!id) return null;
    return this.locales.find((l) => l.id === id) ?? null;
  });

  nombreLocalCabecera = $derived.by<string>(() => {
    if (this.esVistaConsolidada) return 'Todos los locales';
    return this.localOperativo?.nombre ?? 'Sin local';
  });

  licenciaBloqueada = $derived.by<boolean>(() => {
    // LIC-17 / USR-09: la licencia del Principal cubre las secundarias vinculadas.
    if (!this.esPrincipal) return false;
    const lic = this.licencia;
    if (!lic) return false;
    if ('Trial' in lic) return lic.Trial.destino === 'Bloqueo';
    if ('Active' in lic) return lic.Active.destino === 'Bloqueo';
    if ('Perpetual' in lic) return lic.Perpetual.destino === 'Bloqueo';
    if ('TrialExpired' in lic) return lic.TrialExpired.destino === 'Bloqueo';
    if ('Expired' in lic) return lic.Expired.destino === 'Bloqueo';
    if ('Rejected' in lic) return lic.Rejected.destino === 'Bloqueo';
    return lic.None.destino === 'Bloqueo';
  });

  aplicarTema(pref: PreferenciaTema): void {
    this.tema = pref;
    if (typeof document === 'undefined') return;
    const root = document.documentElement;
    if (pref === 'sistema') {
      root.removeAttribute('data-tema');
    } else {
      root.setAttribute('data-tema', pref);
    }
  }

  alternarTemaRapido(): void {
    this.aplicarTema(this.tema === 'oscuro' ? 'claro' : 'oscuro');
    this.anunciar(`Tema cambiado a ${this.tema}`);
  }

  anunciar(texto: string): void {
    this.anuncioA11y = '';
    queueMicrotask(() => {
      this.anuncioA11y = texto;
    });
  }

  navegar(destino: RutaApp): void {
    if (
      !this.esPrincipal &&
      (destino === 'licencia' ||
        destino === 'respaldo' ||
        destino === 'locales' ||
        destino === 'empleados')
    ) {
      this.notificar(
        'advertencia',
        'Acceso solo para dispositivo principal',
        'Tu rol actual (Secundaria) no tiene permiso para abrir este módulo.',
        'MVX-ROL-001',
      );
      return;
    }
    this.ruta = destino;
  }

  notificar(
    nivel: NivelToast,
    titulo: string,
    detalle?: string,
    codigo?: string,
    accionTexto?: string,
    accion?: () => void,
  ): string {
    const id = generarUuidV4();
    const persistente = nivel === 'error' || nivel === 'advertencia';
    const item: ToastItem = { id, nivel, titulo, detalle, codigo, persistente, accionTexto, accion };
    this.toasts = [item, ...this.toasts].slice(0, 6);
    return id;
  }

  notificarError(err: unknown, contexto?: string): void {
    const norm = normalizarError(err);
    this.notificar(
      'error',
      contexto ?? 'No pudimos completar la operación',
      norm.mensaje,
      norm.code,
    );
  }

  cerrarToast(id: string): void {
    this.toasts = this.toasts.filter((t) => t.id !== id);
  }

  async cambiarProteccionPantalla(habilitada: boolean): Promise<void> {
    this.proteccionPantalla = habilitada;
    try {
      const ok = await api.proteccionPantalla(habilitada);
      this.proteccionNativaAplicada = ok;
      this.notificar(
        'info',
        habilitada ? 'Protección de pantalla activada' : 'Protección de pantalla desactivada',
        ok
          ? 'Se aplicó bloqueo nativo contra capturas y velo al perder foco.'
          : 'Tu entorno gráfico no soporta bloqueo nativo; el velo al perder foco sigue disponible.',
      );
    } catch (e) {
      this.notificarError(e);
    }
  }

  async inicializar(): Promise<void> {
    this.cargando = true;
    this.errorFatal = null;
    this.aplicarTema(this.tema);
    if (typeof navigator !== 'undefined') {
      this.sinConexion = !navigator.onLine;
    }

    try {
      await this.cargarTodo();
      if (this.locales.length === 0 && this.esPrincipal) {
        this.onboardingAbierto = true;
      }
      await this.registrarEventosTauri();
    } catch (e) {
      this.errorFatal = normalizarError(e);
    } finally {
      this.cargando = false;
    }
  }

  private async registrarEventosTauri(): Promise<void> {
    this.limpiarEventos();
    const recargar = () => {
      void this.cargarDatosLocal();
    };
    this.unlisteners.push(
      await suscribirEvento(EVENTOS_TAURI.LOCAL_ACTIVO, () => void this.cargarTodo()),
      await suscribirEvento(EVENTOS_TAURI.TURNO, recargar),
      await suscribirEvento(EVENTOS_TAURI.VENTA, recargar),
      await suscribirEvento(EVENTOS_TAURI.LICENCIA, async () => {
        this.licencia = await api.estadoLicencia();
      }),
      await suscribirEvento(EVENTOS_TAURI.RESPALDO, () => void this.cargarTodo()),
      await suscribirEvento(EVENTOS_TAURI.SYNC, () => void this.cargarSync()),
    );
  }

  limpiarEventos(): void {
    for (const fn of this.unlisteners) fn();
    this.unlisteners = [];
  }

  async cargarTodo(): Promise<void> {
    const [info, licencia, locales, perfil] = await Promise.all([
      api.infoNucleo(),
      api.estadoLicencia(),
      api.listarLocales(false),
      api.obtenerPerfil(),
    ]);
    this.info = info;
    this.licencia = licencia;
    this.locales = locales;
    this.perfil = perfil;

    try {
      this.localActivo = await api.obtenerLocalActivo();
    } catch {
      const primero = locales.find((l) => l.activo);
      this.localActivo = primero ? { Unico: { local_id: primero.id } } : 'TodosLosLocales';
    }

    if (
      this.localActivo !== 'TodosLosLocales' &&
      !locales.some((l) => l.id === (this.localActivo as { Unico: { local_id: string } }).Unico.local_id && l.activo)
    ) {
      const primero = locales.find((l) => l.activo);
      if (primero) {
        this.localActivo = { Unico: { local_id: primero.id } };
      }
    }

    await this.cargarDatosLocal();
  }

  async cargarDatosLocal(): Promise<void> {
    const ahora = Date.now();
    const desde = Math.max(0, ahora - this.periodoDias * 86_400_000);
    const hasta = RANGO_FIN_MS;

    if (this.info?.rol === 'Principal') {
      const [cons, vincs] = await Promise.all([
        api.consolidado(desde, hasta, true),
        api.listarVinculaciones(null, false),
      ]);
      this.consolidado = cons;
      this.vinculaciones = vincs;
    } else {
      this.consolidado = null;
      this.vinculaciones = [];
    }

    try {
      await this.cargarSync();
    } catch {
      // Estado de sync no bloquea el resto de la app offline.
    }

    const locId = this.localOperativoId;
    if (!locId || (this.info?.rol === 'Secundaria' && this.info.acceso_revocado)) {
      this.resumen = null;
      this.turnoAbierto = null;
      this.turnos = [];
      this.productos = [];
      this.insumos = [];
      this.servicios = [];
      this.ventas = [];
      this.clientes = [];
      this.tarjetas = [];
      this.telefonos = [];
      this.auditoria = [];
      return;
    }

    const [
      resumen,
      turnoAbierto,
      turnos,
      productos,
      insumos,
      servicios,
      ventas,
      clientes,
      tarjetas,
      telefonos,
      auditoria,
    ] = await Promise.all([
      api.resumenLocal(locId, desde, hasta),
      api.obtenerTurnoAbierto(locId),
      api.listarTurnos(locId),
      api.listarProductos(locId, true),
      api.listarInsumos(locId, true),
      api.listarServicios(locId, true),
      api.listarVentas(locId, RANGO_INICIO_MS, hasta),
      api.listarClientes(locId, true),
      api.listarTarjetas(locId),
      api.listarTelefonos(locId),
      api.listarAuditoria(locId),
    ]);

    this.resumen = resumen;
    this.turnoAbierto = turnoAbierto;
    this.turnos = turnos;
    this.productos = productos;
    this.insumos = insumos;
    this.servicios = servicios;
    this.ventas = ventas;
    this.clientes = clientes;
    this.tarjetas = tarjetas;
    this.telefonos = telefonos;
    this.auditoria = auditoria;
  }

  async cargarSync(): Promise<void> {
    const [est, bandeja, conflictos] = await Promise.all([
      api.estadoSync(),
      api.listarBandejaSync(null, null),
      this.esPrincipal ? api.listarConflictosSync(true) : Promise.resolve([]),
    ]);
    this.estadoSync = est;
    this.bandejaSync = bandeja;
    this.conflictosSync = conflictos;
  }

  async seleccionarLocal(valor: string): Promise<void> {
    const sel: LocalActivoDto =
      valor === 'TODOS' ? 'TodosLosLocales' : { Unico: { local_id: valor } };
    try {
      await api.seleccionarLocalActivo(sel);
      this.localActivo = sel;
      await this.cargarDatosLocal();
      this.anunciar(`Local activo cambiado a ${this.nombreLocalCabecera}`);
    } catch (e) {
      this.notificarError(e);
    }
  }

  async cambiarPeriodo(dias: 1 | 7 | 30 | 365): Promise<void> {
    this.periodoDias = dias;
    await this.cargarDatosLocal();
  }

  actualizacion = $state<import('./tipos').InfoActualizacionDto>({
    version_actual: '0.1.0',
    version_disponible: null,
    obligatoria: false,
    notas_lanzamiento: null,
    estado: 'AlDia',
    progreso_pct: 0,
    respaldo_previo_ruta: null,
    requiere_reinicio: false,
  });

  centroNotificaciones = $state<import('./tipos').NotificacionCentro[]>([]);
  onboardingPaso = $state<number>(0);
  onboardingCompletado = $state<boolean>(false);

  async comprobarActualizacion(manifiestoJson?: string | null): Promise<void> {
    try {
      this.actualizacion = await api.comprobarActualizacion(manifiestoJson);
      this.anunciar(
        this.actualizacion.estado === 'AlDia'
          ? 'Tu aplicación está al día'
          : `Actualización ${this.actualizacion.version_disponible ?? ''} disponible`,
      );
    } catch (e) {
      this.notificarError(e);
    }
  }

  async instalarActualizacion(): Promise<void> {
    try {
      this.actualizacion = await api.instalarActualizacion();
      this.anunciar('Actualización instalada. Reinicia para aplicar.');
    } catch (e) {
      this.notificarError(e);
    }
  }

  async reiniciarTrasActualizar(): Promise<void> {
    try {
      this.actualizacion = await api.reiniciarTrasActualizar();
      this.anunciar(`Aplicación actualizada a v${this.actualizacion.version_actual}`);
    } catch (e) {
      this.notificarError(e);
    }
  }

  registrarNotificacionCentro(
    tipo: import('./tipos').TipoNotificacionCentro,
    titulo: string,
    mensaje: string,
  ): void {
    const item: import('./tipos').NotificacionCentro = {
      id: `notif-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
      tipo,
      titulo,
      mensaje,
      creado_en_ms: Date.now(),
      leida: false,
    };
    this.centroNotificaciones = [item, ...this.centroNotificaciones].slice(0, 50);
  }

  marcarNotificacionLeida(id: string): void {
    this.centroNotificaciones = this.centroNotificaciones.map((n) =>
      n.id === id ? { ...n, leida: true } : n,
    );
  }

  limpiarNotificacionesCentro(): void {
    this.centroNotificaciones = [];
  }

  avanzarOnboarding(totalPasos: number): void {
    if (this.onboardingPaso + 1 < totalPasos) {
      this.onboardingPaso += 1;
    } else {
      this.completarOnboarding();
    }
  }

  completarOnboarding(): void {
    this.onboardingCompletado = true;
    this.registrarNotificacionCentro(
      'operacion',
      'Onboarding completado',
      'Recorrido guiado por módulos finalizado.',
    );
  }

  reiniciarOnboarding(): void {
    this.onboardingPaso = 0;
    this.onboardingCompletado = false;
  }
}

export const app = new AlmacenApp();
