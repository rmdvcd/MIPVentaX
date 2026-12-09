// FFI-04, RUST-10 — Contratos DTO TypeScript alineados 1:1 con `crates/mipventax-ffi/src/dto.rs`
// y `crates/mipventax-tauri/src/estado.rs`. Todos los importes viajan en centavos enteros (`i64`)
// y todas las cantidades en milésimas enteras (`escala 3`).

export type RolDto = 'Principal' | 'Secundaria';
export type ModoUsoDto = 'MonoUsuario' | 'Multiusuario';
export type DestinoRaizDto = 'Main' | 'Bloqueo';
export type TipoLicenciaDto = 'Mensual' | 'Trimestral' | 'Anual' | 'Perpetua';
export type EstadoTurnoDto = 'Abierto' | 'PendienteConfirmacionCierre' | 'Cerrado';
export type CategoriaError = 'validacion' | 'negocio' | 'seguridad' | 'infraestructura';

export interface ErrorComando {
  code: string;
  categoria: CategoriaError;
  mensaje: string;
  reintentable: boolean;
}

export interface InfoNucleoDto {
  version: string;
  version_esquema: number;
  rol: RolDto;
  modo_uso: ModoUsoDto;
  cerrado: boolean;
  zona_horaria: string;
  modo_desarrollo_disponible: boolean;
  resumen_dispositivo: string;
  local_asignado_id: string | null;
  rol_persistido: boolean;
  acceso_revocado: boolean;
  acceso_revocado_en_ms: number | null;
}

export interface RevincularEntrada {
  nuevo_modo: ModoUsoDto;
  nuevo_rol: RolDto;
  local_asignado_id: string | null;
  nombre_local_inicial: string | null;
  confirmar_cambio_rol: boolean;
}

export interface VincularSecundariaEntrada {
  nombre_empleado: string;
  local_id: string;
  dispositivo_id: string;
  clave_publica_hex: string | null;
}

export interface VinculacionDto {
  id: string;
  rol: RolDto;
  nombre_empleado: string;
  local_id: string;
  local_nombre: string;
  dispositivo_id: string;
  clave_publica_hex: string;
  creado_en_ms: number;
  revocada_en_ms: number | null;
  revocacion_confirmada_en_ms: number | null;
  activa: boolean;
}

export interface LocalDto {
  id: string;
  nombre: string;
  direccion: string | null;
  activo: boolean;
  creado_en_ms: number;
}

export type LocalActivoDto =
  | { Unico: { local_id: string } }
  | 'TodosLosLocales';

export interface ResumenLocalDto {
  local_id: string;
  nombre: string;
  activo: boolean;
  ventas_total_centavos: number;
  ventas_efectivo_centavos: number;
  ventas_transferencia_centavos: number;
  cantidad_ventas: number;
  productos_activos: number;
  stock_total_milesimas: number;
  valor_inventario_costo_centavos: number;
  valor_inventario_venta_centavos: number;
  tiene_turno_abierto: boolean;
}

export interface ConsolidadoDto {
  ventas_total_centavos: number;
  ventas_efectivo_centavos: number;
  ventas_transferencia_centavos: number;
  cantidad_ventas: number;
  productos_activos: number;
  stock_total_milesimas: number;
  valor_inventario_costo_centavos: number;
  valor_inventario_venta_centavos: number;
  turnos_abiertos: number;
  por_local: ResumenLocalDto[];
}

export interface ProductoDto {
  id: string;
  local_id: string;
  categoria: string;
  nombre: string;
  codigo_barras: string | null;
  precio_costo_centavos: number;
  precio_venta_centavos: number;
  cantidad_milesimas: number;
  activo: boolean;
  creado_en_ms: number;
}

export interface CrearProductoEntrada {
  local_id: string;
  categoria: string;
  nombre: string;
  codigo_barras: string | null;
  precio_costo_centavos: number;
  precio_venta_centavos: number;
  cantidad_milesimas: number;
}

export interface ResultadoProductoDto {
  producto: ProductoDto;
  advertencias: string[];
}

export interface InsumoDto {
  id: string;
  local_id: string;
  nombre: string;
  unidad: string;
  costo_centavos: number;
  cantidad_milesimas: number;
  activo: boolean;
}

export interface CrearInsumoEntrada {
  local_id: string;
  nombre: string;
  unidad: string;
  costo_centavos: number;
  cantidad_milesimas: number;
}

export interface ServicioDto {
  id: string;
  local_id: string;
  nombre: string;
  precio_centavos: number;
  activo: boolean;
}

export interface CrearServicioEntrada {
  local_id: string;
  nombre: string;
  precio_centavos: number;
}

export interface PrecioHistoricoDto {
  id: string;
  local_id: string;
  producto_id: string;
  precio_centavos: number;
  vigente_desde_ms: number;
}

export interface DenominacionConteoDto {
  pesos: number;
  cantidad: number;
}

export interface AbrirTurnoEntrada {
  local_id: string;
  abierto_por: string;
  fondo_inicial_centavos: number;
}

export interface CerrarTurnoEntrada {
  local_id: string;
  turno_id: string;
  cerrado_por: string;
  billetes: DenominacionConteoDto[];
  monedas_centavos: number;
}

export interface TurnoDto {
  id: string;
  local_id: string;
  estado: EstadoTurnoDto;
  abierto_en_ms: number;
  abierto_por: string;
  cerrado_en_ms: number | null;
  cerrado_por: string | null;
  fondo_inicial_centavos: number;
  total_contado_centavos: number | null;
  efectivo_esperado_centavos: number | null;
}

export type MetodoPagoDto =
  | 'Efectivo'
  | {
      Transferencia: {
        numero_transaccion: string;
        canal: string | null;
        telefono_origen: string | null;
      };
    };

export interface LineaVentaEntrada {
  producto_id: string;
  cantidad_milesimas: number;
  precio_unitario_centavos: number | null;
}

export interface RegistrarVentaEntrada {
  operacion_id: string;
  local_id: string;
  turno_id: string;
  metodo_pago: MetodoPagoDto;
  lineas: LineaVentaEntrada[];
  cliente_fijo_id: string | null;
  vendedor: string;
}

export interface DetalleVentaDto {
  producto_id: string;
  nombre: string;
  categoria: string;
  cantidad_milesimas: number;
  precio_unitario_centavos: number;
  subtotal_centavos: number;
}

export interface VentaDto {
  id: string;
  operacion_id: string;
  local_id: string;
  turno_id: string;
  fecha_ms: number;
  metodo_pago: MetodoPagoDto;
  total_centavos: number;
  ganancia_bruta_centavos: number;
  cliente_fijo_id: string | null;
  vendedor: string;
  detalles: DetalleVentaDto[];
}

export interface ClienteFijoDto {
  id: string;
  local_id: string;
  nombre: string;
  ci: string;
  telefono: string | null;
  activo: boolean;
}

export interface CrearClienteEntrada {
  local_id: string;
  nombre: string;
  ci: string;
  telefono: string | null;
}

export interface PerfilDto {
  nombre: string;
  apellidos: string;
  ci: string | null;
  telefono: string | null;
  nombre_negocio: string;
  logo_path: string | null;
  tarjeta_pago_id: string | null;
  telefono_pago_id: string | null;
  rol: RolDto;
  modo_uso: ModoUsoDto;
}

export interface TarjetaCobroDto {
  id: string;
  local_id: string;
  numero_enmascarado: string;
  etiqueta: string;
}

export interface TelefonoCobroDto {
  id: string;
  local_id: string;
  numero: string;
  etiqueta: string;
}

export type EstadoLicenciaDto =
  | { Trial: { dias_restantes: number; vence_ms: number; destino: DestinoRaizDto } }
  | { TrialExpired: { vencio_en_ms: number; destino: DestinoRaizDto } }
  | {
      Active: {
        tipo: TipoLicenciaDto;
        vence_ms: number;
        lic_id: string;
        huella_emisor: string;
        destino: DestinoRaizDto;
      };
    }
  | {
      Expired: {
        tipo: TipoLicenciaDto;
        vencio_en_ms: number;
        lic_id: string;
        destino: DestinoRaizDto;
      };
    }
  | {
      Perpetual: {
        lic_id: string;
        huella_emisor: string;
        destino: DestinoRaizDto;
      };
    }
  | { Rejected: { motivo: string; destino: DestinoRaizDto } }
  | { None: { destino: DestinoRaizDto } };

export interface ResultadoRespaldoDto {
  nombre_archivo: string;
  mensaje: string;
  bytes_totales: number;
  cantidad_locales: number;
  advertencias: string[];
}

export interface RegistroAuditoriaDto {
  id: string;
  entidad: string;
  entidad_id: string;
  local_id: string;
  accion: string;
  antes_json: string | null;
  despues_json: string | null;
  fecha_ms: number;
  autor: string;
}

export type RutaApp =
  | 'inicio'
  | 'venta'
  | 'turno'
  | 'inventario'
  | 'productos'
  | 'insumos'
  | 'servicios'
  | 'precios'
  | 'registros'
  | 'pago-electronico'
  | 'perfil'
  | 'locales'
  | 'empleados'
  | 'sincronizacion'
  | 'licencia'
  | 'respaldo'
  | 'ajustes'
  | 'ayuda';

export type PreferenciaTema = 'sistema' | 'claro' | 'oscuro';
export type NivelToast = 'exito' | 'info' | 'advertencia' | 'error';

export interface ToastItem {
  id: string;
  nivel: NivelToast;
  titulo: string;
  detalle?: string;
  codigo?: string;
  persistente: boolean;
  accionTexto?: string;
  accion?: () => void;
}

export interface ItemCarrito {
  producto_id: string;
  nombre: string;
  categoria: string;
  precio_unitario_centavos: number;
  precio_costo_centavos: number;
  cantidad_milesimas: number;
  stock_disponible_milesimas: number;
}

export interface OrdenRetenida {
  id: string;
  etiqueta: string;
  creada_ms: number;
  local_id: string;
  items: ItemCarrito[];
  cliente_fijo_id: string | null;
}

export const DENOMINACIONES_CUP = [1000, 500, 200, 100, 50, 20, 10, 5, 3, 1] as const;

export const EVENTOS_TAURI = {
  LOCAL_ACTIVO: 'mipventax://local-activo-cambiado',
  TURNO: 'mipventax://turno-actualizado',
  VENTA: 'mipventax://venta-registrada',
  LICENCIA: 'mipventax://licencia-actualizada',
  RESPALDO: 'mipventax://respaldo-completado',
  SYNC: 'mipventax://sync-actualizada',
} as const;

export type ModoTransporteDto = 'Hotspot' | 'WifiMdns' | 'RelayE2ee';
export type PoliticaConflictoDto = 'PrincipalDecide' | 'LastWriteWins';
export type AvisoSyncDto =
  | 'SinConexion'
  | 'EsperandoPares'
  | 'Conectando'
  | 'Sincronizando'
  | 'AlDia'
  | 'ConConflictos'
  | 'Error'
  | 'Revocado';
export type EstadoComandoSyncDto = 'Pendiente' | 'Enviado' | 'Aplicado' | 'Rechazado';
export type ResolucionConflictoDto = 'ConservarPrincipal' | 'AplicarSecundaria';

export interface EstadoSyncDto {
  aviso: AvisoSyncDto;
  pendientes: number;
  enviados: number;
  aplicados: number;
  rechazados: number;
  conflictos_pendientes: number;
  turnos_por_confirmar: number;
  transporte_preferido: ModoTransporteDto;
  politica_conflicto: PoliticaConflictoDto;
  servidor_activo: boolean;
  direccion_servidor: string | null;
  direccion_remota: string | null;
  relay_url: string | null;
  relay_sala: string | null;
  clave_publica_local_hex: string;
  ultimo_sync_en_ms: number | null;
  ultimo_mensaje: string | null;
  emparejado: boolean;
}

export interface ConfigurarSyncEntrada {
  transporte_preferido: ModoTransporteDto;
  politica_conflicto: PoliticaConflictoDto;
  relay_url: string | null;
  relay_sala: string | null;
}

export interface QrVinculacionDto {
  qr_texto: string;
  local_id: string;
  local_nombre: string;
  token_resumen: string;
  endpoints: string[];
  relay_url: string | null;
  relay_sala: string | null;
  emitido_en_ms: number;
  expira_en_ms: number;
}

export interface ResultadoSyncDto {
  enviados_aplicados: number;
  enviados_duplicados: number;
  conflictos_detectados: number;
  enviados_rechazados: number;
  recibidos_aplicados: number;
  copia_base_aplicada: boolean;
  cierre_remoto_aplicado: boolean;
  peer_dispositivo_id: string;
  local_id: string;
  finalizado_en_ms: number;
}

export interface AnuncioPrincipalDto {
  negocio_nombre: string;
  principal_device_id: string;
  endpoint: string;
  transporte: ModoTransporteDto;
  emitido_en_ms: number;
}

export interface ConfigHotspotDto {
  plataforma: string;
  es_programatico: boolean;
  ssid: string;
  clave_wpa2: string;
  mecanismo: string;
  pasos: string[];
}

export interface ComandoSyncDto {
  id: string;
  huella: string;
  local_id: string;
  origen: string;
  tipo_comando: string;
  estado: EstadoComandoSyncDto;
  intentos: number;
  creado_en_ms: number;
}

export interface ConflictoSyncDto {
  id: string;
  local_id: string;
  huella_comando: string;
  tipo_entidad: string;
  entidad_id: string;
  descripcion: string;
  origen_dispositivo_id: string;
  valor_principal_json: string;
  valor_secundaria_json: string;
  detectado_en_ms: number;
  resolucion: ResolucionConflictoDto | null;
}

export type EstadoActualizacionDto =
  | 'AlDia'
  | 'Disponible'
  | 'BloqueadaObligatoria'
  | 'ListoParaReiniciar';

export interface InfoActualizacionDto {
  version_actual: string;
  version_disponible: string | null;
  obligatoria: boolean;
  notas_lanzamiento: string | null;
  estado: EstadoActualizacionDto;
  progreso_pct: number;
  respaldo_previo_ruta: string | null;
  requiere_reinicio: boolean;
}

export type TipoNotificacionCentro = 'sync' | 'turno' | 'operacion';

export interface NotificacionCentro {
  id: string;
  tipo: TipoNotificacionCentro;
  titulo: string;
  mensaje: string;
  creado_en_ms: number;
  leida: boolean;
}

