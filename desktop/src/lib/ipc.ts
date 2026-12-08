// RUST-10, ARQ-02, FFI-08 — Pasarela tipada hacia los 44 `#[tauri::command]` de `mipventax-tauri`.
// En Tauri 2 llama directamente al binario Rust enlazado en proceso (`@tauri-apps/api`).
// Solo fuera de Tauri (vista previa web / Playwright `TST-08`) usa el adaptador en memoria.

import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { invocarSimulado } from './ipcSimulado';
import type {
  AbrirTurnoEntrada,
  AnuncioPrincipalDto,
  CerrarTurnoEntrada,
  ClienteFijoDto,
  ComandoSyncDto,
  ConfigHotspotDto,
  ConfigurarSyncEntrada,
  ConflictoSyncDto,
  ConsolidadoDto,
  CrearClienteEntrada,
  CrearInsumoEntrada,
  CrearProductoEntrada,
  CrearServicioEntrada,
  ErrorComando,
  EstadoComandoSyncDto,
  EstadoLicenciaDto,
  EstadoSyncDto,
  InfoNucleoDto,
  InsumoDto,
  LocalActivoDto,
  LocalDto,
  ModoUsoDto,
  PerfilDto,
  PrecioHistoricoDto,
  ProductoDto,
  QrVinculacionDto,
  RegistrarVentaEntrada,
  RegistroAuditoriaDto,
  ResolucionConflictoDto,
  ResultadoProductoDto,
  ResultadoRespaldoDto,
  ResultadoSyncDto,
  ResumenLocalDto,
  RevincularEntrada,
  RolDto,
  ServicioDto,
  TarjetaCobroDto,
  TelefonoCobroDto,
  TurnoDto,
  VentaDto,
  VinculacionDto,
  VincularSecundariaEntrada,
} from './tipos';

export function esEntornoTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export function normalizarError(err: unknown): ErrorComando {
  if (err && typeof err === 'object' && 'code' in err && 'mensaje' in err) {
    const obj = err as Partial<ErrorComando>;
    return {
      code: String(obj.code ?? 'MVX-INF-999'),
      categoria: obj.categoria ?? 'infraestructura',
      mensaje: String(obj.mensaje ?? 'Error inesperado.'),
      reintentable: Boolean(obj.reintentable),
    };
  }
  if (err instanceof Error) {
    return {
      code: 'MVX-INF-999',
      categoria: 'infraestructura',
      mensaje: err.message,
      reintentable: false,
    };
  }
  return {
    code: 'MVX-INF-999',
    categoria: 'infraestructura',
    mensaje: typeof err === 'string' ? err : 'No se pudo completar la operación.',
    reintentable: false,
  };
}

async function llamar<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  try {
    if (esEntornoTauri()) {
      return await invoke<T>(cmd, args);
    }
    return await invocarSimulado<T>(cmd, args);
  } catch (e) {
    throw normalizarError(e);
  }
}

export async function suscribirEvento<T>(
  nombre: string,
  handler: (payload: T) => void,
): Promise<UnlistenFn> {
  if (!esEntornoTauri()) {
    return () => {};
  }
  return listen<T>(nombre, (ev) => handler(ev.payload));
}

export const api = {
  // Núcleo y utilidades
  infoNucleo: () => llamar<InfoNucleoDto>('cmd_info_nucleo'),
  rol: () => llamar<RolDto>('cmd_rol'),
  cerrar: () => llamar<void>('cmd_cerrar'),
  cambiarRolYModo: (
    nuevoModo: ModoUsoDto,
    nuevoRol: RolDto,
    localAsignadoId: string | null,
  ) =>
    llamar<InfoNucleoDto>('cmd_cambiar_rol_y_modo', {
      nuevoModo,
      nuevoRol,
      localAsignadoId,
    }),
  migrarAMultiusuario: () => llamar<InfoNucleoDto>('cmd_migrar_a_multiusuario'),
  revincularDispositivo: (entrada: RevincularEntrada) =>
    llamar<InfoNucleoDto>('cmd_revincular_dispositivo', { entrada }),
  vincularSecundaria: (entrada: VincularSecundariaEntrada) =>
    llamar<VinculacionDto>('cmd_vinculacion_crear', { entrada }),
  listarVinculaciones: (localId: string | null, soloActivas: boolean) =>
    llamar<VinculacionDto[]>('cmd_vinculaciones_listar', { localId, soloActivas }),
  reasignarLocalSecundaria: (dispositivoId: string, nuevoLocalId: string) =>
    llamar<VinculacionDto>('cmd_vinculacion_reasignar_local', {
      dispositivoId,
      nuevoLocalId,
    }),
  revocarSecundaria: (localId: string, dispositivoId: string) =>
    llamar<VinculacionDto>('cmd_vinculacion_revocar', { localId, dispositivoId }),
  aplicarRevocacionLocal: (motivo: string | null = null) =>
    llamar<InfoNucleoDto>('cmd_aplicar_revocacion_local', { motivo }),
  formatearCup: (centavos: number) => llamar<string>('cmd_formatear_cup', { centavos }),
  parsearCup: (entrada: string) => llamar<number>('cmd_parsear_cup', { entrada }),
  verificarPanicSafety: (detonar: boolean) =>
    llamar<string>('cmd_verificar_panic_safety', { detonar }),
  proteccionPantalla: (habilitada: boolean) =>
    llamar<boolean>('cmd_proteccion_pantalla', { habilitada }),

  // Locales y consolidado
  crearLocal: (nombre: string, direccion: string | null) =>
    llamar<LocalDto>('cmd_local_crear', { nombre, direccion }),
  editarLocal: (localId: string, nuevoNombre: string, nuevaDireccion: string | null) =>
    llamar<LocalDto>('cmd_local_editar', { localId, nuevoNombre, nuevaDireccion }),
  desactivarLocal: (localId: string) =>
    llamar<void>('cmd_local_desactivar', { localId }),
  listarLocales: (soloActivos: boolean) =>
    llamar<LocalDto[]>('cmd_locales_listar', { soloActivos }),
  obtenerLocalActivo: () => llamar<LocalActivoDto>('cmd_local_activo_obtener'),
  seleccionarLocalActivo: (seleccion: LocalActivoDto) =>
    llamar<void>('cmd_local_activo_seleccionar', { seleccion }),
  resumenLocal: (localId: string, desdeMs: number, hastaMs: number) =>
    llamar<ResumenLocalDto>('cmd_resumen_local', { localId, desdeMs, hastaMs }),
  consolidado: (desdeMs: number, hastaMs: number, soloActivos: boolean) =>
    llamar<ConsolidadoDto>('cmd_consolidado', { desdeMs, hastaMs, soloActivos }),

  // Catálogo y precios
  crearProducto: (entrada: CrearProductoEntrada) =>
    llamar<ResultadoProductoDto>('cmd_producto_crear', { entrada }),
  listarProductos: (localId: string, soloActivos: boolean) =>
    llamar<ProductoDto[]>('cmd_productos_listar', { localId, soloActivos }),
  cambiarPrecio: (localId: string, productoId: string, nuevoPrecioCentavos: number) =>
    llamar<ResultadoProductoDto>('cmd_precio_cambiar', {
      localId,
      productoId,
      nuevoPrecioCentavos,
    }),
  historialPrecios: (localId: string, productoId: string) =>
    llamar<PrecioHistoricoDto[]>('cmd_precios_historial', { localId, productoId }),
  crearInsumo: (entrada: CrearInsumoEntrada) =>
    llamar<InsumoDto>('cmd_insumo_crear', { entrada }),
  listarInsumos: (localId: string, soloActivos: boolean) =>
    llamar<InsumoDto[]>('cmd_insumos_listar', { localId, soloActivos }),
  crearServicio: (entrada: CrearServicioEntrada) =>
    llamar<ServicioDto>('cmd_servicio_crear', { entrada }),
  listarServicios: (localId: string, soloActivos: boolean) =>
    llamar<ServicioDto[]>('cmd_servicios_listar', { localId, soloActivos }),

  // Turnos y ventas
  abrirTurno: (entrada: AbrirTurnoEntrada) =>
    llamar<TurnoDto>('cmd_turno_abrir', { entrada }),
  obtenerTurnoAbierto: (localId: string) =>
    llamar<TurnoDto | null>('cmd_turno_obtener_abierto', { localId }),
  listarTurnos: (localId: string) =>
    llamar<TurnoDto[]>('cmd_turnos_listar', { localId }),
  cerrarTurno: (entrada: CerrarTurnoEntrada) =>
    llamar<TurnoDto>('cmd_turno_cerrar', { entrada }),
  registrarVenta: (entrada: RegistrarVentaEntrada) =>
    llamar<VentaDto>('cmd_venta_registrar', { entrada }),
  listarVentas: (localId: string, desdeMs: number, hastaMs: number) =>
    llamar<VentaDto[]>('cmd_ventas_listar', { localId, desdeMs, hastaMs }),

  // Clientes, perfil y pago electrónico
  crearCliente: (entrada: CrearClienteEntrada) =>
    llamar<ClienteFijoDto>('cmd_cliente_crear', { entrada }),
  listarClientes: (localId: string, soloActivos: boolean) =>
    llamar<ClienteFijoDto[]>('cmd_clientes_listar', { localId, soloActivos }),
  obtenerPerfil: () => llamar<PerfilDto | null>('cmd_perfil_obtener'),
  guardarPerfil: (entrada: PerfilDto) =>
    llamar<PerfilDto>('cmd_perfil_guardar', { entrada }),
  guardarTarjeta: (localId: string, numero: string, etiqueta: string) =>
    llamar<TarjetaCobroDto>('cmd_tarjeta_guardar', { localId, numero, etiqueta }),
  listarTarjetas: (localId: string) =>
    llamar<TarjetaCobroDto[]>('cmd_tarjetas_listar', { localId }),
  guardarTelefono: (localId: string, numero: string, etiqueta: string) =>
    llamar<TelefonoCobroDto>('cmd_telefono_guardar', { localId, numero, etiqueta }),
  listarTelefonos: (localId: string) =>
    llamar<TelefonoCobroDto[]>('cmd_telefonos_listar', { localId }),

  // Licencia, respaldo y auditoría
  estadoLicencia: () => llamar<EstadoLicenciaDto>('cmd_licencia_estado'),
  iniciarTrial: () => llamar<EstadoLicenciaDto>('cmd_licencia_iniciar_trial'),
  activarLicencia: (entrada: string) =>
    llamar<EstadoLicenciaDto>('cmd_licencia_activar', { entrada }),
  exportarRespaldo: (rutaDestino: string, contrasena: string) =>
    llamar<ResultadoRespaldoDto>('cmd_respaldo_exportar', { rutaDestino, contrasena }),
  importarRespaldo: (rutaOrigen: string, contrasena: string | null) =>
    llamar<ResultadoRespaldoDto>('cmd_respaldo_importar', { rutaOrigen, contrasena }),
  listarAuditoria: (localId: string) =>
    llamar<RegistroAuditoriaDto[]>('cmd_auditoria_listar', { localId }),

  // Sincronización (`MOD-14`, `SYN-01..15`, `USR-08`)
  confirmarCierreTurno: (localId: string, turnoId: string, confirmadoPor: string) =>
    llamar<TurnoDto>('cmd_turno_confirmar_cierre', { localId, turnoId, confirmadoPor }),
  estadoSync: () => llamar<EstadoSyncDto>('cmd_sync_estado'),
  configurarSync: (entrada: ConfigurarSyncEntrada) =>
    llamar<EstadoSyncDto>('cmd_sync_configurar', { entrada }),
  iniciarServidorSync: (puertoTcp = 47832, puertoUdp = 47831) =>
    llamar<EstadoSyncDto>('cmd_sync_iniciar_servidor', { puertoTcp, puertoUdp }),
  detenerServidorSync: () => llamar<EstadoSyncDto>('cmd_sync_detener_servidor'),
  generarQrVinculacion: (localId: string, ttlSegundos = 900) =>
    llamar<QrVinculacionDto>('cmd_sync_generar_qr', { localId, ttlSegundos }),
  vincularConQr: (qrTexto: string, nombreEmpleado: string | null) =>
    llamar<EstadoSyncDto>('cmd_sync_vincular_qr', { qrTexto, nombreEmpleado }),
  sincronizarAhora: (direccionOpcional: string | null = null, forzarCopiaBase = false) =>
    llamar<ResultadoSyncDto>('cmd_sync_sincronizar', { direccionOpcional, forzarCopiaBase }),
  atenderRelayUnaVez: (relayUrl: string, salaHex: string, timeoutMs = 10000) =>
    llamar<ResultadoSyncDto>('cmd_sync_atender_relay', { relayUrl, salaHex, timeoutMs }),
  descubrirPrincipalesSync: (puertoUdp = 47831, timeoutMs = 800) =>
    llamar<AnuncioPrincipalDto[]>('cmd_sync_descubrir', { puertoUdp, timeoutMs }),
  prepararHotspotSync: (ssidOpcional: string | null = null) =>
    llamar<ConfigHotspotDto>('cmd_sync_preparar_hotspot', { ssidOpcional }),
  listarBandejaSync: (
    localId: string | null = null,
    estadoFiltro: EstadoComandoSyncDto | null = null,
  ) => llamar<ComandoSyncDto[]>('cmd_sync_bandeja', { localId, estadoFiltro }),
  listarConflictosSync: (soloPendientes = true) =>
    llamar<ConflictoSyncDto[]>('cmd_sync_conflictos', { soloPendientes }),
  resolverConflictoSync: (
    conflictoId: string,
    resolucion: ResolucionConflictoDto,
    autor: string,
  ) =>
    llamar<ConflictoSyncDto>('cmd_sync_resolver_conflicto', {
      conflictoId,
      resolucion,
      autor,
    }),
  enviarCierreRemoto: (dispositivoId: string, motivo: string, revocarAcceso: boolean) =>
    llamar<void>('cmd_sync_cierre_remoto', { dispositivoId, motivo, revocarAcceso }),
  comprobarActualizacion: (manifiestoJson?: string | null) =>
    llamar<import('./tipos').InfoActualizacionDto>('cmd_actualizacion_comprobar', {
      manifiestoJson: manifiestoJson ?? null,
    }),
  instalarActualizacion: () =>
    llamar<import('./tipos').InfoActualizacionDto>('cmd_actualizacion_instalar'),
  reiniciarTrasActualizar: () =>
    llamar<import('./tipos').InfoActualizacionDto>('cmd_actualizacion_reiniciar'),
};
