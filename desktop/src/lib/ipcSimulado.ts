// TST-08 — Adaptador efímero EN MEMORIA usado exclusivamente fuera de Tauri
// (vista previa en navegador y pruebas E2E Playwright). Nunca persiste datos en
// IndexedDB ni reemplaza a `MIPVentaXCore` dentro del binario desktop (`ARQ-04`).

import {
  formatearCup,
  generarUuidV4,
  multiplicarCupPorMilesimas,
  parsearCupEntero,
} from './formato';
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
  ModoTransporteDto,
  ModoUsoDto,
  PerfilDto,
  PoliticaConflictoDto,
  PrecioHistoricoDto,
  ProductoDto,
  QrVinculacionDto,
  RegistrarVentaEntrada,
  ResolucionConflictoDto,
  ResultadoSyncDto,
  RegistroAuditoriaDto,
  ResultadoProductoDto,
  ResultadoRespaldoDto,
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

function err(
  code: string,
  categoria: ErrorComando['categoria'],
  mensaje: string,
  reintentable = false,
): never {
  const e: ErrorComando = { code, categoria, mensaje, reintentable };
  throw e;
}

const HORA_MS = 3_600_000;
const DIA_MS = 86_400_000;

interface EstadoSim {
  cerrado: boolean;
  rol: RolDto;
  modo: ModoUsoDto;
  rolPersistido: boolean;
  localAsignadoId: string | null;
  accesoRevocadoEnMs: number | null;
  proteccionPantalla: boolean;
  licencia: EstadoLicenciaDto;
  localActivo: LocalActivoDto;
  locales: LocalDto[];
  vinculaciones: VinculacionDto[];
  productos: ProductoDto[];
  preciosHist: PrecioHistoricoDto[];
  insumos: InsumoDto[];
  servicios: ServicioDto[];
  turnos: TurnoDto[];
  ventas: VentaDto[];
  clientes: ClienteFijoDto[];
  tarjetas: TarjetaCobroDto[];
  telefonos: TelefonoCobroDto[];
  perfil: PerfilDto;
  auditoria: RegistroAuditoriaDto[];
  respaldos: Map<string, { bytes: number; locales: number; creado_ms: number; contrasena: string }>;
  syncTransporte: ModoTransporteDto;
  syncPolitica: PoliticaConflictoDto;
  syncServidorActivo: boolean;
  syncDireccionServidor: string | null;
  syncDireccionRemota: string | null;
  syncRelayUrl: string | null;
  syncRelaySala: string | null;
  syncEmparejado: boolean;
  syncUltimoMs: number | null;
  syncUltimoMensaje: string | null;
  syncBandeja: ComandoSyncDto[];
  syncConflictos: ConflictoSyncDto[];
}

function crearSemilla(): EstadoSim {
  const ahora = Date.now();
  const idVedado = '11111111-1111-4111-8111-111111111101';
  const idPlaya = '11111111-1111-4111-8111-111111111102';
  const idMiramar = '11111111-1111-4111-8111-111111111103';

  const locales: LocalDto[] = [
    {
      id: idVedado,
      nombre: 'Cafetería Vedado',
      direccion: 'Calle 23 esq. L, Plaza de la Revolución',
      activo: true,
      creado_en_ms: ahora - 30 * DIA_MS,
    },
    {
      id: idPlaya,
      nombre: 'Mercado Playa',
      direccion: '5ta Ave e/ 42 y 44, Playa',
      activo: true,
      creado_en_ms: ahora - 22 * DIA_MS,
    },
    {
      id: idMiramar,
      nombre: 'Bodega Miramar',
      direccion: '3ra Ave #1804, Miramar',
      activo: true,
      creado_en_ms: ahora - 14 * DIA_MS,
    },
  ];

  const productos: ProductoDto[] = [
    {
      id: 'p-ved-1',
      local_id: idVedado,
      categoria: 'Cafetería',
      nombre: 'Café Cubita expreso',
      codigo_barras: '850100100001',
      precio_costo_centavos: 4_500,
      precio_venta_centavos: 12_000,
      cantidad_milesimas: 48_000,
      activo: true,
      creado_en_ms: ahora - 20 * DIA_MS,
    },
    {
      id: 'p-ved-2',
      local_id: idVedado,
      categoria: 'Elaborados',
      nombre: 'Sándwich cubano',
      codigo_barras: '850100100002',
      precio_costo_centavos: 24_000,
      precio_venta_centavos: 45_000,
      cantidad_milesimas: 14_000,
      activo: true,
      creado_en_ms: ahora - 19 * DIA_MS,
    },
    {
      id: 'p-ved-3',
      local_id: idVedado,
      categoria: 'Bebidas',
      nombre: 'Refresco TuKola 1.5 L',
      codigo_barras: '850100100003',
      precio_costo_centavos: 18_000,
      precio_venta_centavos: 28_000,
      cantidad_milesimas: 3_000,
      activo: true,
      creado_en_ms: ahora - 18 * DIA_MS,
    },
    {
      id: 'p-ved-4',
      local_id: idVedado,
      categoria: 'Bebidas',
      nombre: 'Malta Bucanero lata',
      codigo_barras: '850100100004',
      precio_costo_centavos: 14_000,
      precio_venta_centavos: 22_000,
      cantidad_milesimas: 26_000,
      activo: true,
      creado_en_ms: ahora - 17 * DIA_MS,
    },
    {
      id: 'p-ved-5',
      local_id: idVedado,
      categoria: 'Elaborados',
      nombre: 'Croquetas de jamón (x6)',
      codigo_barras: '850100100005',
      precio_costo_centavos: 15_000,
      precio_venta_centavos: 30_000,
      cantidad_milesimas: 18_000,
      activo: true,
      creado_en_ms: ahora - 15 * DIA_MS,
    },
    {
      id: 'p-ved-6',
      local_id: idVedado,
      categoria: 'Panadería',
      nombre: 'Pan suave artesanal',
      codigo_barras: '850100100006',
      precio_costo_centavos: 3_000,
      precio_venta_centavos: 6_500,
      cantidad_milesimas: 0,
      activo: true,
      creado_en_ms: ahora - 14 * DIA_MS,
    },
    {
      id: 'p-pla-1',
      local_id: idPlaya,
      categoria: 'Bebidas',
      nombre: 'Agua Ciego Montero 500 mL',
      codigo_barras: '850200100001',
      precio_costo_centavos: 6_000,
      precio_venta_centavos: 11_000,
      cantidad_milesimas: 60_000,
      activo: true,
      creado_en_ms: ahora - 12 * DIA_MS,
    },
    {
      id: 'p-pla-2',
      local_id: idPlaya,
      categoria: 'Víveres',
      nombre: 'Arroz criollo (1 kg)',
      codigo_barras: '850200100002',
      precio_costo_centavos: 19_000,
      precio_venta_centavos: 29_500,
      cantidad_milesimas: 22_500,
      activo: true,
      creado_en_ms: ahora - 10 * DIA_MS,
    },
    {
      id: 'p-mir-1',
      local_id: idMiramar,
      categoria: 'Cafetería',
      nombre: 'Café Serrano molido 250 g',
      codigo_barras: '850300100001',
      precio_costo_centavos: 38_000,
      precio_venta_centavos: 56_000,
      cantidad_milesimas: 15_000,
      activo: true,
      creado_en_ms: ahora - 8 * DIA_MS,
    },
  ];

  const preciosHist: PrecioHistoricoDto[] = [
    {
      id: 'ph-1',
      local_id: idVedado,
      producto_id: 'p-ved-1',
      precio_centavos: 10_000,
      vigente_desde_ms: ahora - 20 * DIA_MS,
    },
    {
      id: 'ph-2',
      local_id: idVedado,
      producto_id: 'p-ved-1',
      precio_centavos: 12_000,
      vigente_desde_ms: ahora - 5 * DIA_MS,
    },
    {
      id: 'ph-3',
      local_id: idVedado,
      producto_id: 'p-ved-2',
      precio_centavos: 45_000,
      vigente_desde_ms: ahora - 19 * DIA_MS,
    },
  ];

  const insumos: InsumoDto[] = [
    {
      id: 'ins-1',
      local_id: idVedado,
      nombre: 'Café en grano tostado',
      unidad: 'kg',
      costo_centavos: 145_000,
      cantidad_milesimas: 6_500,
      activo: true,
    },
    {
      id: 'ins-2',
      local_id: idVedado,
      nombre: 'Azúcar refino',
      unidad: 'kg',
      costo_centavos: 32_000,
      cantidad_milesimas: 12_000,
      activo: true,
    },
    {
      id: 'ins-3',
      local_id: idVedado,
      nombre: 'Jamón vicky lonjeado',
      unidad: 'lb',
      costo_centavos: 48_000,
      cantidad_milesimas: 4_200,
      activo: true,
    },
    {
      id: 'ins-4',
      local_id: idPlaya,
      nombre: 'Bolsas biodegradables',
      unidad: 'u',
      costo_centavos: 800,
      cantidad_milesimas: 250_000,
      activo: true,
    },
  ];

  const servicios: ServicioDto[] = [
    {
      id: 'srv-1',
      local_id: idVedado,
      nombre: 'Envío a domicilio (Vedado)',
      precio_centavos: 15_000,
      activo: true,
    },
    {
      id: 'srv-2',
      local_id: idVedado,
      nombre: 'Empaque para regalo',
      precio_centavos: 5_000,
      activo: true,
    },
    {
      id: 'srv-3',
      local_id: idPlaya,
      nombre: 'Entrega express Playa',
      precio_centavos: 20_000,
      activo: true,
    },
  ];

  const turnos: TurnoDto[] = [
    {
      id: 'trn-ved-1',
      local_id: idVedado,
      estado: 'Abierto',
      abierto_en_ms: ahora - 3 * HORA_MS,
      abierto_por: 'Ana García',
      cerrado_en_ms: null,
      cerrado_por: null,
      fondo_inicial_centavos: 50_000,
      total_contado_centavos: null,
      efectivo_esperado_centavos: null,
    },
    {
      id: 'trn-ved-0',
      local_id: idVedado,
      estado: 'Cerrado',
      abierto_en_ms: ahora - DIA_MS - 6 * HORA_MS,
      abierto_por: 'Ana García',
      cerrado_en_ms: ahora - DIA_MS,
      cerrado_por: 'Ana García',
      fondo_inicial_centavos: 50_000,
      total_contado_centavos: 186_000,
      efectivo_esperado_centavos: 186_000,
    },
    {
      id: 'trn-pla-1',
      local_id: idPlaya,
      estado: 'Abierto',
      abierto_en_ms: ahora - 2 * HORA_MS,
      abierto_por: 'Carlos Pérez',
      cerrado_en_ms: null,
      cerrado_por: null,
      fondo_inicial_centavos: 40_000,
      total_contado_centavos: null,
      efectivo_esperado_centavos: null,
    },
  ];

  const ventas: VentaDto[] = [
    {
      id: 'vnt-1',
      operacion_id: 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa1',
      local_id: idVedado,
      turno_id: 'trn-ved-1',
      fecha_ms: ahora - 2 * HORA_MS,
      metodo_pago: 'Efectivo',
      total_centavos: 69_000,
      ganancia_bruta_centavos: 36_000,
      cliente_fijo_id: 'cli-1',
      vendedor: 'Ana García',
      detalles: [
        {
          producto_id: 'p-ved-1',
          nombre: 'Café Cubita expreso',
          categoria: 'Cafetería',
          cantidad_milesimas: 2_000,
          precio_unitario_centavos: 12_000,
          subtotal_centavos: 24_000,
        },
        {
          producto_id: 'p-ved-2',
          nombre: 'Sándwich cubano',
          categoria: 'Elaborados',
          cantidad_milesimas: 1_000,
          precio_unitario_centavos: 45_000,
          subtotal_centavos: 45_000,
        },
      ],
    },
    {
      id: 'vnt-2',
      operacion_id: 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa2',
      local_id: idVedado,
      turno_id: 'trn-ved-1',
      fecha_ms: ahora - HORA_MS,
      metodo_pago: {
        Transferencia: {
          numero_transaccion: 'TM261206008812',
          canal: 'Transfermóvil',
          telefono_origen: '52881122',
        },
      },
      total_centavos: 82_000,
      ganancia_bruta_centavos: 38_000,
      cliente_fijo_id: null,
      vendedor: 'Ana García',
      detalles: [
        {
          producto_id: 'p-ved-5',
          nombre: 'Croquetas de jamón (x6)',
          categoria: 'Elaborados',
          cantidad_milesimas: 2_000,
          precio_unitario_centavos: 30_000,
          subtotal_centavos: 60_000,
        },
        {
          producto_id: 'p-ved-4',
          nombre: 'Malta Bucanero lata',
          categoria: 'Bebidas',
          cantidad_milesimas: 1_000,
          precio_unitario_centavos: 22_000,
          subtotal_centavos: 22_000,
        },
      ],
    },
    {
      id: 'vnt-3',
      operacion_id: 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa3',
      local_id: idPlaya,
      turno_id: 'trn-pla-1',
      fecha_ms: ahora - 45 * 60_000,
      metodo_pago: 'Efectivo',
      total_centavos: 59_000,
      ganancia_bruta_centavos: 21_000,
      cliente_fijo_id: null,
      vendedor: 'Carlos Pérez',
      detalles: [
        {
          producto_id: 'p-pla-2',
          nombre: 'Arroz criollo (1 kg)',
          categoria: 'Víveres',
          cantidad_milesimas: 2_000,
          precio_unitario_centavos: 29_500,
          subtotal_centavos: 59_000,
        },
      ],
    },
  ];

  const clientes: ClienteFijoDto[] = [
    {
      id: 'cli-1',
      local_id: idVedado,
      nombre: 'Luis Hernández Morales',
      ci: '88041234567',
      telefono: '+53 52123456',
      activo: true,
    },
    {
      id: 'cli-2',
      local_id: idPlaya,
      nombre: 'Dayana López Castro',
      ci: '94092165432',
      telefono: '+53 53445566',
      activo: true,
    },
  ];

  const tarjetas: TarjetaCobroDto[] = [
    {
      id: 'tar-1',
      local_id: idVedado,
      numero_enmascarado: '9204 **** **** 3418',
      etiqueta: 'BPA Principal CUP',
    },
    {
      id: 'tar-2',
      local_id: idPlaya,
      numero_enmascarado: '9225 **** **** 7701',
      etiqueta: 'Metropolitano Playa',
    },
  ];

  const telefonos: TelefonoCobroDto[] = [
    {
      id: 'tel-1',
      local_id: idVedado,
      numero: '52110044',
      etiqueta: 'Confirmar SMS Vedado',
    },
    {
      id: 'tel-2',
      local_id: idPlaya,
      numero: '53992211',
      etiqueta: 'Confirmar SMS Playa',
    },
  ];

  const perfil: PerfilDto = {
    nombre: 'Ana',
    apellidos: 'García Valdés',
    ci: '90011512345',
    telefono: '+53 52110044',
    nombre_negocio: 'MIPYME La Esmeralda S.R.L.',
    logo_path: null,
    tarjeta_pago_id: 'tar-1',
    telefono_pago_id: 'tel-1',
    rol: 'Principal',
    modo_uso: 'Multiusuario',
  };

  const auditoria: RegistroAuditoriaDto[] = [
    {
      id: 'aud-1',
      entidad: 'turno',
      entidad_id: 'trn-ved-1',
      local_id: idVedado,
      accion: 'Crear',
      antes_json: null,
      despues_json: '{"fondo_inicial_centavos":50000}',
      fecha_ms: ahora - 3 * HORA_MS,
      autor: 'Ana García',
    },
    {
      id: 'aud-2',
      entidad: 'venta',
      entidad_id: 'vnt-1',
      local_id: idVedado,
      accion: 'Crear',
      antes_json: null,
      despues_json: '{"total_centavos":69000,"metodo":"Efectivo"}',
      fecha_ms: ahora - 2 * HORA_MS,
      autor: 'Ana García',
    },
    {
      id: 'aud-3',
      entidad: 'producto',
      entidad_id: 'p-ved-1',
      local_id: idVedado,
      accion: 'Actualizar',
      antes_json: '{"precio_venta_centavos":10000}',
      despues_json: '{"precio_venta_centavos":12000}',
      fecha_ms: ahora - 5 * DIA_MS,
      autor: 'Principal',
    },
  ];

  return {
    cerrado: false,
    rol: 'Principal',
    modo: 'MonoUsuario',
    rolPersistido: true,
    localAsignadoId: null,
    accesoRevocadoEnMs: null,
    proteccionPantalla: true,
    licencia: {
      Trial: {
        dias_restantes: 15,
        vence_ms: ahora + 15 * DIA_MS,
        destino: 'Main',
      },
    },
    localActivo: { Unico: { local_id: idVedado } },
    locales,
    vinculaciones: [],
    productos,
    preciosHist,
    insumos,
    servicios,
    turnos,
    ventas,
    clientes,
    tarjetas,
    telefonos,
    perfil,
    auditoria,
    respaldos: new Map(),
    syncTransporte: 'WifiMdns',
    syncPolitica: 'PrincipalDecide',
    syncServidorActivo: false,
    syncDireccionServidor: null,
    syncDireccionRemota: null,
    syncRelayUrl: null,
    syncRelaySala: null,
    syncEmparejado: false,
    syncUltimoMs: null,
    syncUltimoMensaje: null,
    syncBandeja: [],
    syncConflictos: [],
  };
}

let st: EstadoSim = crearSemilla();

export function reiniciarSimulador(): void {
  st = crearSemilla();
}

function exigirAbierto(): void {
  if (st.cerrado) {
    err(
      'MVX-FFI-001',
      'infraestructura',
      'La sesión del núcleo ya fue cerrada. Reabre la aplicación para continuar.',
    );
  }
}

function exigirPrincipal(): void {
  if (st.rol !== 'Principal') {
    err(
      'MVX-ROL-001',
      'negocio',
      'Tu dispositivo con rol Secundaria no tiene permiso para esta acción.',
    );
  }
}

function exigirNoRevocado(): void {
  if (st.rol === 'Secundaria' && st.accesoRevocadoEnMs !== null) {
    err(
      'MVX-ROL-003',
      'seguridad',
      'Acceso revocado por el dispositivo principal. Re-vincula este equipo para volver a operar.',
    );
  }
}

function clavePublicaSimulada(): string {
  const bytes = new Uint8Array(32);
  if (typeof crypto !== 'undefined' && crypto.getRandomValues) {
    crypto.getRandomValues(bytes);
  } else {
    for (let i = 0; i < 32; i++) bytes[i] = (i * 37 + 13) & 0xff;
  }
  return Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
}

function exigirAccesoLocal(localId: string): void {
  exigirNoRevocado();
  if (st.rol === 'Secundaria' && st.localAsignadoId !== localId) {
    err(
      'MVX-LOC-004',
      'seguridad',
      'Este dispositivo secundario solo puede operar en su local asignado.',
    );
  }
}

function resumirLocal(loc: LocalDto, desdeMs: number, hastaMs: number): ResumenLocalDto {
  const ventasLoc = st.ventas.filter(
    (v) => v.local_id === loc.id && v.fecha_ms >= desdeMs && v.fecha_ms <= hastaMs,
  );
  let total = 0;
  let efec = 0;
  let transf = 0;
  for (const v of ventasLoc) {
    total += v.total_centavos;
    if (v.metodo_pago === 'Efectivo') efec += v.total_centavos;
    else transf += v.total_centavos;
  }
  const prods = st.productos.filter((p) => p.local_id === loc.id && p.activo);
  let stock = 0;
  let valCosto = 0;
  let valVenta = 0;
  for (const p of prods) {
    stock += p.cantidad_milesimas;
    valCosto += multiplicarCupPorMilesimas(p.precio_costo_centavos, p.cantidad_milesimas);
    valVenta += multiplicarCupPorMilesimas(p.precio_venta_centavos, p.cantidad_milesimas);
  }
  const tieneTurno = st.turnos.some(
    (t) =>
      t.local_id === loc.id &&
      (t.estado === 'Abierto' || t.estado === 'PendienteConfirmacionCierre'),
  );
  return {
    local_id: loc.id,
    nombre: loc.nombre,
    activo: loc.activo,
    ventas_total_centavos: total,
    ventas_efectivo_centavos: efec,
    ventas_transferencia_centavos: transf,
    cantidad_ventas: ventasLoc.length,
    productos_activos: prods.length,
    stock_total_milesimas: stock,
    valor_inventario_costo_centavos: valCosto,
    valor_inventario_venta_centavos: valVenta,
    tiene_turno_abierto: tieneTurno,
  };
}

function registrarAud(
  entidad: string,
  entidadId: string,
  localId: string,
  accion: string,
  antes: string | null,
  despues: string | null,
  autor: string,
): void {
  st.auditoria.unshift({
    id: generarUuidV4(),
    entidad,
    entidad_id: entidadId,
    local_id: localId,
    accion,
    antes_json: antes,
    despues_json: despues,
    fecha_ms: Date.now(),
    autor,
  });
}

function enmascararTarjeta(raw: string): string {
  const digitos = raw.replace(/\D/g, '');
  if (digitos.length < 16 || digitos.length > 19) {
    err(
      'MVX-VAL-005',
      'validacion',
      'El número de tarjeta debe contener entre 16 y 19 dígitos.',
    );
  }
  return `${digitos.slice(0, 4)} **** **** ${digitos.slice(-4)}`;
}

export async function invocarSimulado<T>(
  cmd: string,
  args: Record<string, unknown> = {},
): Promise<T> {
  switch (cmd) {
    case 'cmd_formatear_cup':
      return formatearCup(Number(args.centavos ?? 0)) as T;
    case 'cmd_parsear_cup': {
      const parsed = parsearCupEntero(String(args.entrada ?? ''));
      if (parsed === null) {
        err(
          'MVX-DIN-002',
          'validacion',
          'El importe no tiene un formato válido. Usa dígitos y punto o coma decimal.',
        );
      }
      return parsed as T;
    }
    case 'cmd_verificar_panic_safety':
      if (args.detonar) {
        err(
          'MVX-FFI-002',
          'infraestructura',
          'Ocurrió un error interno controlado. Tus datos locales siguen protegidos.',
        );
      }
      return 'ok' as T;
    case 'cmd_proteccion_pantalla':
      st.proteccionPantalla = Boolean(args.habilitada);
      return true as T;
    case 'cmd_rol':
      return st.rol as T;
    case 'cmd_cerrar':
      st.cerrado = true;
      return undefined as T;
    case 'cmd_info_nucleo': {
      exigirAbierto();
      const info: InfoNucleoDto = {
        version: '0.1.0',
        version_esquema: 1,
        rol: st.rol,
        modo_uso: st.modo,
        cerrado: st.cerrado,
        zona_horaria: 'America/Havana',
        modo_desarrollo_disponible: true,
        resumen_dispositivo: 'DEV-CU-9F4A…72B1',
        local_asignado_id: st.rol === 'Secundaria' ? st.localAsignadoId : null,
        rol_persistido: st.rolPersistido,
        acceso_revocado: st.rol === 'Secundaria' && st.accesoRevocadoEnMs !== null,
        acceso_revocado_en_ms: st.rol === 'Secundaria' ? st.accesoRevocadoEnMs : null,
      };
      return info as T;
    }
    case 'cmd_cambiar_rol_y_modo': {
      exigirAbierto();
      const nuevoModo = args.nuevoModo as ModoUsoDto;
      const nuevoRol = args.nuevoRol as RolDto;
      const localAsig = (args.localAsignadoId as string | null) ?? null;
      if (nuevoModo === 'MonoUsuario' && nuevoRol === 'Secundaria') {
        err(
          'MVX-ROL-005',
          'validacion',
          'El modo de un solo dispositivo solo admite el rol Principal (dueño).',
        );
      }
      if (st.rolPersistido) {
        if (st.rol !== nuevoRol) {
          err(
            'MVX-ROL-002',
            'negocio',
            'Para cambiar el rol persistido del dispositivo debes completar una re-vinculación explícita.',
          );
        }
        if (st.rol === 'Secundaria' && (st.localAsignadoId !== localAsig || nuevoModo !== 'Multiusuario')) {
          err(
            'MVX-ROL-002',
            'negocio',
            'Para cambiar el rol persistido del dispositivo debes completar una re-vinculación explícita.',
          );
        }
      }
      if (
        st.rol === 'Principal' &&
        nuevoModo === 'MonoUsuario' &&
        st.vinculaciones.some((v) => v.activa)
      ) {
        err(
          'MVX-ROL-002',
          'negocio',
          'Revoca los dispositivos secundarios activos o realiza una re-vinculación explícita.',
        );
      }
      if (nuevoRol === 'Secundaria') {
        if (!localAsig) {
          err(
            'MVX-LOC-004',
            'seguridad',
            'Debes elegir un local asignado para el rol Secundaria.',
          );
        }
        st.localAsignadoId = localAsig;
        st.localActivo = { Unico: { local_id: localAsig } };
      } else {
        st.localAsignadoId = null;
        st.accesoRevocadoEnMs = null;
      }
      st.modo = nuevoModo;
      st.rol = nuevoRol;
      st.rolPersistido = true;
      st.perfil = { ...st.perfil, rol: nuevoRol, modo_uso: nuevoModo };
      return invocarSimulado<T>('cmd_info_nucleo');
    }
    case 'cmd_migrar_a_multiusuario': {
      exigirAbierto();
      exigirPrincipal();
      st.modo = 'Multiusuario';
      st.rolPersistido = true;
      st.accesoRevocadoEnMs = null;
      st.perfil = { ...st.perfil, rol: 'Principal', modo_uso: 'Multiusuario' };
      return invocarSimulado<T>('cmd_info_nucleo');
    }
    case 'cmd_revincular_dispositivo': {
      exigirAbierto();
      const ent = args.entrada as RevincularEntrada;
      if (!ent.confirmar_cambio_rol) {
        err(
          'MVX-ROL-002',
          'negocio',
          'Para cambiar el rol persistido del dispositivo debes completar una re-vinculación explícita.',
        );
      }
      if (ent.nuevo_modo === 'MonoUsuario' && ent.nuevo_rol === 'Secundaria') {
        err(
          'MVX-ROL-005',
          'validacion',
          'El modo de un solo dispositivo solo admite el rol Principal (dueño).',
        );
      }
      if (ent.nuevo_rol === 'Secundaria') {
        let locId = ent.local_asignado_id?.trim() || null;
        if (locId && !st.locales.some((l) => l.id === locId)) {
          if (ent.nombre_local_inicial?.trim()) {
            st.locales.push({
              id: locId,
              nombre: ent.nombre_local_inicial.trim(),
              direccion: null,
              activo: true,
              creado_en_ms: Date.now(),
            });
          } else {
            err('MVX-DB-001', 'negocio', 'No se encontró el registro solicitado (local).');
          }
        } else if (!locId) {
          const nom = ent.nombre_local_inicial?.trim();
          if (!nom) {
            err('MVX-LOC-004', 'seguridad', 'Debes indicar un local asignado para el rol Secundaria.');
          }
          locId = generarUuidV4();
          st.locales.push({
            id: locId,
            nombre: nom,
            direccion: null,
            activo: true,
            creado_en_ms: Date.now(),
          });
        }
        st.localAsignadoId = locId;
        st.localActivo = { Unico: { local_id: locId } };
      } else {
        st.localAsignadoId = null;
      }
      st.modo = ent.nuevo_modo;
      st.rol = ent.nuevo_rol;
      st.rolPersistido = true;
      st.accesoRevocadoEnMs = null;
      st.perfil = { ...st.perfil, rol: ent.nuevo_rol, modo_uso: ent.nuevo_modo };
      return invocarSimulado<T>('cmd_info_nucleo');
    }
    case 'cmd_vinculacion_crear': {
      exigirAbierto();
      exigirPrincipal();
      if (st.modo !== 'Multiusuario') {
        err(
          'MVX-ROL-004',
          'negocio',
          'Activa el modo varios dispositivos (multiusuario) para gestionar empleados.',
        );
      }
      const ent = args.entrada as VincularSecundariaEntrada;
      const nombre = ent.nombre_empleado.trim();
      const disp = ent.dispositivo_id.trim();
      if (!nombre) err('MVX-VAL-001', 'validacion', 'El campo nombre del empleado es obligatorio.');
      if (!disp || disp.length > 64 || !/^[A-Za-z0-9_-]+$/.test(disp)) {
        err('MVX-VAL-006', 'validacion', 'El identificador de dispositivo no es válido.');
      }
      const loc = st.locales.find((l) => l.id === ent.local_id);
      if (!loc) err('MVX-DB-001', 'negocio', 'No se encontró el local indicado.');
      if (!loc.activo) err('MVX-LOC-001', 'negocio', 'El local está desactivado.');
      if (st.vinculaciones.some((v) => v.dispositivo_id === disp)) {
        err('MVX-DB-002', 'negocio', 'Ya existe un dispositivo vinculado con ese identificador.');
      }
      const pk = ent.clave_publica_hex?.trim() || clavePublicaSimulada();
      if (!/^[0-9a-fA-F]{64}$/.test(pk)) {
        err('MVX-VAL-007', 'validacion', 'La clave pública debe tener exactamente 64 caracteres hexadecimales.');
      }
      const creada: VinculacionDto = {
        id: generarUuidV4(),
        rol: 'Secundaria',
        nombre_empleado: nombre,
        local_id: loc.id,
        local_nombre: loc.nombre,
        dispositivo_id: disp,
        clave_publica_hex: pk.toLowerCase(),
        creado_en_ms: Date.now(),
        revocada_en_ms: null,
        revocacion_confirmada_en_ms: null,
        activa: true,
      };
      st.vinculaciones = [...st.vinculaciones, creada];
      return structuredClone(creada) as T;
    }
    case 'cmd_vinculaciones_listar': {
      exigirAbierto();
      exigirPrincipal();
      const locId = (args.localId as string | null)?.trim() || null;
      const soloActivas = Boolean(args.soloActivas);
      const lista = st.vinculaciones
        .filter((v) => (!locId || v.local_id === locId) && (!soloActivas || v.activa))
        .map((v) => ({
          ...v,
          local_nombre: st.locales.find((l) => l.id === v.local_id)?.nombre ?? v.local_id,
        }));
      return structuredClone(lista) as T;
    }
    case 'cmd_vinculacion_reasignar_local': {
      exigirAbierto();
      exigirPrincipal();
      if (st.modo !== 'Multiusuario') {
        err(
          'MVX-ROL-004',
          'negocio',
          'Activa el modo varios dispositivos (multiusuario) para gestionar empleados.',
        );
      }
      const disp = String(args.dispositivoId ?? '').trim();
      const nuevoLocId = String(args.nuevoLocalId ?? '').trim();
      const loc = st.locales.find((l) => l.id === nuevoLocId);
      if (!loc) err('MVX-DB-001', 'negocio', 'No se encontró el local indicado.');
      if (!loc.activo) err('MVX-LOC-001', 'negocio', 'El local está desactivado.');
      const idx = st.vinculaciones.findIndex((v) => v.dispositivo_id === disp);
      if (idx < 0) err('MVX-DB-001', 'negocio', 'No se encontró la vinculación indicada.');
      if (!st.vinculaciones[idx].activa) {
        err('MVX-ROL-003', 'seguridad', 'No se puede reasignar un dispositivo ya revocado.');
      }
      const act: VinculacionDto = {
        ...st.vinculaciones[idx],
        local_id: loc.id,
        local_nombre: loc.nombre,
      };
      st.vinculaciones = st.vinculaciones.map((v, i) => (i === idx ? act : v));
      return structuredClone(act) as T;
    }
    case 'cmd_vinculacion_revocar': {
      exigirAbierto();
      exigirPrincipal();
      const locId = String(args.localId ?? '').trim();
      const disp = String(args.dispositivoId ?? '').trim();
      const idx = st.vinculaciones.findIndex(
        (v) => v.dispositivo_id === disp && v.local_id === locId,
      );
      if (idx < 0) err('MVX-DB-001', 'negocio', 'No se encontró la vinculación indicada.');
      const rev: VinculacionDto = {
        ...st.vinculaciones[idx],
        activa: false,
        revocada_en_ms: Date.now(),
        revocacion_confirmada_en_ms: null,
      };
      st.vinculaciones = st.vinculaciones.map((v, i) => (i === idx ? rev : v));
      return structuredClone(rev) as T;
    }
    case 'cmd_aplicar_revocacion_local': {
      exigirAbierto();
      if (st.rol !== 'Secundaria') {
        err('MVX-ROL-001', 'negocio', 'El dispositivo principal no puede revocarse a sí mismo.');
      }
      st.accesoRevocadoEnMs = Date.now();
      st.rolPersistido = true;
      return invocarSimulado<T>('cmd_info_nucleo');
    }
    case 'cmd_locales_listar': {
      exigirAbierto();
      const soloActivos = Boolean(args.soloActivos);
      const lista = st.locales.filter((l) => {
        if (soloActivos && !l.activo) return false;
        if (st.rol === 'Secundaria') return l.id === st.localAsignadoId;
        return true;
      });
      return structuredClone(lista) as T;
    }
    case 'cmd_local_crear': {
      exigirAbierto();
      exigirPrincipal();
      const nombre = String(args.nombre ?? '').trim();
      if (!nombre) {
        err('MVX-VAL-001', 'validacion', 'El campo nombre es obligatorio.');
      }
      const nuevo: LocalDto = {
        id: generarUuidV4(),
        nombre,
        direccion: args.direccion ? String(args.direccion).trim() || null : null,
        activo: true,
        creado_en_ms: Date.now(),
      };
      st.locales.push(nuevo);
      registrarAud('local', nuevo.id, nuevo.id, 'Crear', null, JSON.stringify({ nombre }), 'Principal');
      return structuredClone(nuevo) as T;
    }
    case 'cmd_local_editar': {
      exigirAbierto();
      exigirPrincipal();
      const loc = st.locales.find((l) => l.id === args.localId);
      if (!loc) err('MVX-DB-004', 'negocio', 'No se encontró el local solicitado.');
      const nuevoNombre = String(args.nuevoNombre ?? '').trim();
      if (!nuevoNombre) err('MVX-VAL-001', 'validacion', 'El campo nombre es obligatorio.');
      loc.nombre = nuevoNombre;
      loc.direccion = args.nuevaDireccion ? String(args.nuevaDireccion).trim() || null : null;
      return structuredClone(loc) as T;
    }
    case 'cmd_local_desactivar': {
      exigirAbierto();
      exigirPrincipal();
      const activos = st.locales.filter((l) => l.activo);
      if (activos.length <= 1) {
        err('MVX-LOC-003', 'negocio', 'No puedes desactivar el último local activo.');
      }
      const loc = st.locales.find((l) => l.id === args.localId);
      if (!loc) err('MVX-DB-004', 'negocio', 'No se encontró el local solicitado.');
      loc.activo = false;
      const primero = st.locales.find((l) => l.activo);
      if (primero && st.localActivo !== 'TodosLosLocales' && st.localActivo.Unico.local_id === loc.id) {
        st.localActivo = { Unico: { local_id: primero.id } };
      }
      return undefined as T;
    }
    case 'cmd_local_activo_obtener':
      exigirAbierto();
      return structuredClone(st.localActivo) as T;
    case 'cmd_local_activo_seleccionar': {
      exigirAbierto();
      const sel = args.seleccion as LocalActivoDto;
      if (sel === 'TodosLosLocales') {
        exigirPrincipal();
      } else {
        exigirAccesoLocal(sel.Unico.local_id);
      }
      st.localActivo = sel;
      return undefined as T;
    }
    case 'cmd_resumen_local': {
      exigirAbierto();
      const localId = String(args.localId);
      exigirAccesoLocal(localId);
      const loc = st.locales.find((l) => l.id === localId);
      if (!loc) err('MVX-DB-004', 'negocio', 'No se encontró el local.');
      return resumirLocal(loc, Number(args.desdeMs), Number(args.hastaMs)) as T;
    }
    case 'cmd_consolidado': {
      exigirAbierto();
      exigirPrincipal();
      const soloActivos = Boolean(args.soloActivos);
      const locs = st.locales.filter((l) => !soloActivos || l.activo);
      const porLocal = locs.map((l) => resumirLocal(l, Number(args.desdeMs), Number(args.hastaMs)));
      const cons: ConsolidadoDto = {
        ventas_total_centavos: porLocal.reduce((a, b) => a + b.ventas_total_centavos, 0),
        ventas_efectivo_centavos: porLocal.reduce((a, b) => a + b.ventas_efectivo_centavos, 0),
        ventas_transferencia_centavos: porLocal.reduce(
          (a, b) => a + b.ventas_transferencia_centavos,
          0,
        ),
        cantidad_ventas: porLocal.reduce((a, b) => a + b.cantidad_ventas, 0),
        productos_activos: porLocal.reduce((a, b) => a + b.productos_activos, 0),
        stock_total_milesimas: porLocal.reduce((a, b) => a + b.stock_total_milesimas, 0),
        valor_inventario_costo_centavos: porLocal.reduce(
          (a, b) => a + b.valor_inventario_costo_centavos,
          0,
        ),
        valor_inventario_venta_centavos: porLocal.reduce(
          (a, b) => a + b.valor_inventario_venta_centavos,
          0,
        ),
        turnos_abiertos: porLocal.filter((r) => r.tiene_turno_abierto).length,
        por_local: porLocal,
      };
      return cons as T;
    }
    case 'cmd_productos_listar': {
      exigirAbierto();
      const localId = String(args.localId);
      exigirAccesoLocal(localId);
      const soloActivos = Boolean(args.soloActivos);
      return structuredClone(
        st.productos.filter((p) => p.local_id === localId && (!soloActivos || p.activo)),
      ) as T;
    }
    case 'cmd_producto_crear': {
      exigirAbierto();
      const ent = args.entrada as CrearProductoEntrada;
      exigirAccesoLocal(ent.local_id);
      if (!ent.nombre.trim()) err('MVX-VAL-001', 'validacion', 'El nombre del producto es obligatorio.');
      if (ent.precio_costo_centavos < 0 || ent.precio_venta_centavos < 0) {
        err('MVX-DIN-001', 'validacion', 'El importe no puede ser negativo.');
      }
      const prod: ProductoDto = {
        id: generarUuidV4(),
        local_id: ent.local_id,
        categoria: ent.categoria.trim() || 'General',
        nombre: ent.nombre.trim(),
        codigo_barras: ent.codigo_barras?.trim() || null,
        precio_costo_centavos: ent.precio_costo_centavos,
        precio_venta_centavos: ent.precio_venta_centavos,
        cantidad_milesimas: ent.cantidad_milesimas,
        activo: true,
        creado_en_ms: Date.now(),
      };
      st.productos.unshift(prod);
      st.preciosHist.unshift({
        id: generarUuidV4(),
        local_id: prod.local_id,
        producto_id: prod.id,
        precio_centavos: prod.precio_venta_centavos,
        vigente_desde_ms: Date.now(),
      });
      const advertencias: string[] = [];
      if (prod.precio_venta_centavos < prod.precio_costo_centavos) {
        advertencias.push(
          `El precio de venta es menor que el costo (${formatearCup(prod.precio_costo_centavos)}). Revisa antes de vender.`,
        );
      }
      registrarAud('producto', prod.id, prod.local_id, 'Crear', null, JSON.stringify({ nombre: prod.nombre }), st.rol);
      const res: ResultadoProductoDto = { producto: structuredClone(prod), advertencias };
      return res as T;
    }
    case 'cmd_precio_cambiar': {
      exigirAbierto();
      exigirPrincipal();
      const localId = String(args.localId);
      const productoId = String(args.productoId);
      const nuevo = Number(args.nuevoPrecioCentavos);
      if (nuevo < 0) err('MVX-DIN-001', 'validacion', 'El importe no puede ser negativo.');
      const prod = st.productos.find((p) => p.id === productoId && p.local_id === localId);
      if (!prod) err('MVX-DB-004', 'negocio', 'No se encontró el producto.');
      const antes = prod.precio_venta_centavos;
      prod.precio_venta_centavos = nuevo;
      st.preciosHist.unshift({
        id: generarUuidV4(),
        local_id: localId,
        producto_id: productoId,
        precio_centavos: nuevo,
        vigente_desde_ms: Date.now(),
      });
      const advertencias: string[] = [];
      if (nuevo < prod.precio_costo_centavos) {
        advertencias.push(
          `El precio de venta es menor que el costo (${formatearCup(prod.precio_costo_centavos)}).`,
        );
      }
      registrarAud(
        'producto',
        prod.id,
        localId,
        'Actualizar',
        JSON.stringify({ precio_venta_centavos: antes }),
        JSON.stringify({ precio_venta_centavos: nuevo }),
        'Principal',
      );
      return { producto: structuredClone(prod), advertencias } as T;
    }
    case 'cmd_precios_historial': {
      exigirAbierto();
      const localId = String(args.localId);
      exigirAccesoLocal(localId);
      const productoId = String(args.productoId);
      return structuredClone(
        st.preciosHist.filter((h) => h.local_id === localId && h.producto_id === productoId),
      ) as T;
    }
    case 'cmd_insumos_listar': {
      exigirAbierto();
      const localId = String(args.localId);
      exigirAccesoLocal(localId);
      return structuredClone(
        st.insumos.filter((i) => i.local_id === localId && (!args.soloActivos || i.activo)),
      ) as T;
    }
    case 'cmd_insumo_crear': {
      exigirAbierto();
      const ent = args.entrada as CrearInsumoEntrada;
      exigirAccesoLocal(ent.local_id);
      if (!ent.nombre.trim()) err('MVX-VAL-001', 'validacion', 'El nombre del insumo es obligatorio.');
      const nuevo: InsumoDto = {
        id: generarUuidV4(),
        local_id: ent.local_id,
        nombre: ent.nombre.trim(),
        unidad: ent.unidad.trim() || 'u',
        costo_centavos: ent.costo_centavos,
        cantidad_milesimas: ent.cantidad_milesimas,
        activo: true,
      };
      st.insumos.unshift(nuevo);
      return structuredClone(nuevo) as T;
    }
    case 'cmd_servicios_listar': {
      exigirAbierto();
      const localId = String(args.localId);
      exigirAccesoLocal(localId);
      return structuredClone(
        st.servicios.filter((s) => s.local_id === localId && (!args.soloActivos || s.activo)),
      ) as T;
    }
    case 'cmd_servicio_crear': {
      exigirAbierto();
      const ent = args.entrada as CrearServicioEntrada;
      exigirAccesoLocal(ent.local_id);
      if (!ent.nombre.trim()) err('MVX-VAL-001', 'validacion', 'El nombre del servicio es obligatorio.');
      const nuevo: ServicioDto = {
        id: generarUuidV4(),
        local_id: ent.local_id,
        nombre: ent.nombre.trim(),
        precio_centavos: ent.precio_centavos,
        activo: true,
      };
      st.servicios.unshift(nuevo);
      return structuredClone(nuevo) as T;
    }
    case 'cmd_turno_obtener_abierto': {
      exigirAbierto();
      const localId = String(args.localId);
      exigirAccesoLocal(localId);
      const t = st.turnos.find(
        (x) =>
          x.local_id === localId &&
          (x.estado === 'Abierto' || x.estado === 'PendienteConfirmacionCierre'),
      );
      return (t ? structuredClone(t) : null) as T;
    }
    case 'cmd_turnos_listar': {
      exigirAbierto();
      const localId = String(args.localId);
      exigirAccesoLocal(localId);
      return structuredClone(st.turnos.filter((x) => x.local_id === localId)) as T;
    }
    case 'cmd_turno_abrir': {
      exigirAbierto();
      const ent = args.entrada as AbrirTurnoEntrada;
      exigirAccesoLocal(ent.local_id);
      if (
        st.turnos.some(
          (t) =>
            t.local_id === ent.local_id &&
            (t.estado === 'Abierto' || t.estado === 'PendienteConfirmacionCierre'),
        )
      ) {
        err('MVX-TRN-001', 'negocio', 'Ya existe un turno abierto en este local.');
      }
      if (!ent.abierto_por.trim()) {
        err('MVX-VAL-001', 'validacion', 'Indica quién abre el turno.');
      }
      const nuevo: TurnoDto = {
        id: generarUuidV4(),
        local_id: ent.local_id,
        estado: 'Abierto',
        abierto_en_ms: Date.now(),
        abierto_por: ent.abierto_por.trim(),
        cerrado_en_ms: null,
        cerrado_por: null,
        fondo_inicial_centavos: ent.fondo_inicial_centavos,
        total_contado_centavos: null,
        efectivo_esperado_centavos: null,
      };
      st.turnos.unshift(nuevo);
      registrarAud('turno', nuevo.id, ent.local_id, 'Crear', null, null, nuevo.abierto_por);
      return structuredClone(nuevo) as T;
    }
    case 'cmd_turno_cerrar': {
      exigirAbierto();
      const ent = args.entrada as CerrarTurnoEntrada;
      exigirAccesoLocal(ent.local_id);
      const turno = st.turnos.find((t) => t.id === ent.turno_id && t.local_id === ent.local_id);
      if (!turno) err('MVX-DB-004', 'negocio', 'No se encontró el turno.');
      if (turno.estado === 'Cerrado') {
        err('MVX-TRN-002', 'negocio', 'Este turno ya fue cerrado y no admite nuevos cambios.');
      }
      const billetesCentavos = ent.billetes.reduce((acc, b) => acc + b.pesos * 100 * b.cantidad, 0);
      const contado = billetesCentavos + ent.monedas_centavos;
      const ventasEfec = st.ventas
        .filter((v) => v.turno_id === turno.id && v.metodo_pago === 'Efectivo')
        .reduce((acc, v) => acc + v.total_centavos, 0);
      turno.total_contado_centavos = contado;
      turno.efectivo_esperado_centavos = turno.fondo_inicial_centavos + ventasEfec;
      turno.cerrado_por = ent.cerrado_por.trim() || st.perfil.nombre;
      if (st.rol === 'Secundaria') {
        turno.estado = 'PendienteConfirmacionCierre';
      } else {
        turno.estado = 'Cerrado';
        turno.cerrado_en_ms = Date.now();
      }
      registrarAud('turno', turno.id, ent.local_id, 'Cerrar', null, null, turno.cerrado_por);
      return structuredClone(turno) as T;
    }
    case 'cmd_venta_registrar': {
      exigirAbierto();
      const ent = args.entrada as RegistrarVentaEntrada;
      exigirAccesoLocal(ent.local_id);
      const existente = st.ventas.find((v) => v.operacion_id === ent.operacion_id);
      if (existente) return structuredClone(existente) as T;

      if (ent.lineas.length === 0) {
        err(
          'MVX-VNT-001',
          'validacion',
          'Agrega al menos un producto o servicio antes de registrar la venta.',
        );
      }
      if (
        ent.metodo_pago !== 'Efectivo' &&
        !ent.metodo_pago.Transferencia.numero_transaccion.trim()
      ) {
        err(
          'MVX-VNT-003',
          'validacion',
          'Ingresa el número de transacción para ventas por transferencia.',
        );
      }
      const turno = st.turnos.find((t) => t.id === ent.turno_id && t.local_id === ent.local_id);
      if (!turno || turno.estado !== 'Abierto') {
        err('MVX-TRN-002', 'negocio', 'Abre un turno antes de registrar ventas en este local.');
      }

      const detalles = ent.lineas.map((l) => {
        const prod = st.productos.find((p) => p.id === l.producto_id && p.local_id === ent.local_id);
        if (!prod) err('MVX-DB-004', 'negocio', 'No se encontró el producto.');
        if (l.cantidad_milesimas <= 0) {
          err('MVX-CNT-002', 'validacion', 'La cantidad debe ser mayor que cero.');
        }
        if (prod.cantidad_milesimas < l.cantidad_milesimas) {
          err(
            'MVX-STK-001',
            'negocio',
            `No hay suficiente existencia de ${prod.nombre}.`,
          );
        }
        const precioU = l.precio_unitario_centavos ?? prod.precio_venta_centavos;
        const subtotal = multiplicarCupPorMilesimas(precioU, l.cantidad_milesimas);
        const costoSub = multiplicarCupPorMilesimas(prod.precio_costo_centavos, l.cantidad_milesimas);
        return {
          prod,
          costoSub,
          dto: {
            producto_id: prod.id,
            nombre: prod.nombre,
            categoria: prod.categoria,
            cantidad_milesimas: l.cantidad_milesimas,
            precio_unitario_centavos: precioU,
            subtotal_centavos: subtotal,
          },
        };
      });

      for (const d of detalles) {
        d.prod.cantidad_milesimas -= d.dto.cantidad_milesimas;
      }
      const total = detalles.reduce((a, b) => a + b.dto.subtotal_centavos, 0);
      const costoTotal = detalles.reduce((a, b) => a + b.costoSub, 0);
      const venta: VentaDto = {
        id: generarUuidV4(),
        operacion_id: ent.operacion_id,
        local_id: ent.local_id,
        turno_id: ent.turno_id,
        fecha_ms: Date.now(),
        metodo_pago: ent.metodo_pago,
        total_centavos: total,
        ganancia_bruta_centavos: total - costoTotal,
        cliente_fijo_id: ent.cliente_fijo_id,
        vendedor: ent.vendedor.trim() || st.perfil.nombre,
        detalles: detalles.map((d) => d.dto),
      };
      st.ventas.unshift(venta);
      registrarAud(
        'venta',
        venta.id,
        venta.local_id,
        'Crear',
        null,
        JSON.stringify({ total_centavos: total }),
        venta.vendedor,
      );
      return structuredClone(venta) as T;
    }
    case 'cmd_ventas_listar': {
      exigirAbierto();
      const localId = String(args.localId);
      exigirAccesoLocal(localId);
      const d = Number(args.desdeMs);
      const h = Number(args.hastaMs);
      return structuredClone(
        st.ventas.filter((v) => v.local_id === localId && v.fecha_ms >= d && v.fecha_ms <= h),
      ) as T;
    }
    case 'cmd_clientes_listar': {
      exigirAbierto();
      const localId = String(args.localId);
      exigirAccesoLocal(localId);
      return structuredClone(
        st.clientes.filter((c) => c.local_id === localId && (!args.soloActivos || c.activo)),
      ) as T;
    }
    case 'cmd_cliente_crear': {
      exigirAbierto();
      const ent = args.entrada as CrearClienteEntrada;
      exigirAccesoLocal(ent.local_id);
      if (!ent.nombre.trim()) err('MVX-VAL-001', 'validacion', 'El nombre del cliente es obligatorio.');
      if (!/^\d{11}$/.test(ent.ci.trim())) {
        err(
          'MVX-VAL-003',
          'validacion',
          'El carnet de identidad debe tener exactamente 11 dígitos numéricos.',
        );
      }
      const nuevo: ClienteFijoDto = {
        id: generarUuidV4(),
        local_id: ent.local_id,
        nombre: ent.nombre.trim(),
        ci: ent.ci.trim(),
        telefono: ent.telefono?.trim() || null,
        activo: true,
      };
      st.clientes.unshift(nuevo);
      return structuredClone(nuevo) as T;
    }
    case 'cmd_perfil_obtener':
      exigirAbierto();
      return structuredClone(st.perfil) as T;
    case 'cmd_perfil_guardar': {
      exigirAbierto();
      exigirPrincipal();
      const ent = args.entrada as PerfilDto;
      if (!ent.nombre.trim() || !ent.nombre_negocio.trim()) {
        err('MVX-VAL-001', 'validacion', 'Nombre y nombre del negocio son obligatorios.');
      }
      if (ent.ci && !/^\d{11}$/.test(ent.ci.trim())) {
        err(
          'MVX-VAL-003',
          'validacion',
          'El carnet de identidad debe tener exactamente 11 dígitos numéricos.',
        );
      }
      st.perfil = structuredClone({ ...ent, rol: st.rol, modo_uso: st.modo });
      return structuredClone(st.perfil) as T;
    }
    case 'cmd_tarjetas_listar': {
      exigirAbierto();
      const localId = String(args.localId);
      exigirAccesoLocal(localId);
      return structuredClone(st.tarjetas.filter((t) => t.local_id === localId)) as T;
    }
    case 'cmd_tarjeta_guardar': {
      exigirAbierto();
      exigirPrincipal();
      const localId = String(args.localId);
      const etiqueta = String(args.etiqueta ?? '').trim();
      if (!etiqueta) err('MVX-VAL-001', 'validacion', 'Ingresa una etiqueta para la tarjeta.');
      const dto: TarjetaCobroDto = {
        id: generarUuidV4(),
        local_id: localId,
        numero_enmascarado: enmascararTarjeta(String(args.numero ?? '')),
        etiqueta,
      };
      st.tarjetas.unshift(dto);
      return structuredClone(dto) as T;
    }
    case 'cmd_telefonos_listar': {
      exigirAbierto();
      const localId = String(args.localId);
      exigirAccesoLocal(localId);
      return structuredClone(st.telefonos.filter((t) => t.local_id === localId)) as T;
    }
    case 'cmd_telefono_guardar': {
      exigirAbierto();
      exigirPrincipal();
      const localId = String(args.localId);
      const numero = String(args.numero ?? '').replace(/[^\d+]/g, '');
      const etiqueta = String(args.etiqueta ?? '').trim();
      if (numero.replace(/\D/g, '').length < 8) {
        err('MVX-VAL-004', 'validacion', 'Ingresa un número telefónico cubano válido (8 dígitos).');
      }
      if (!etiqueta) err('MVX-VAL-001', 'validacion', 'Ingresa una etiqueta para el teléfono.');
      const dto: TelefonoCobroDto = {
        id: generarUuidV4(),
        local_id: localId,
        numero,
        etiqueta,
      };
      st.telefonos.unshift(dto);
      return structuredClone(dto) as T;
    }
    case 'cmd_licencia_estado':
      exigirAbierto();
      return structuredClone(st.licencia) as T;
    case 'cmd_licencia_iniciar_trial':
      exigirAbierto();
      exigirPrincipal();
      st.licencia = {
        Trial: {
          dias_restantes: 15,
          vence_ms: Date.now() + 15 * DIA_MS,
          destino: 'Main',
        },
      };
      return structuredClone(st.licencia) as T;
    case 'cmd_licencia_activar': {
      exigirAbierto();
      exigirPrincipal();
      const raw = String(args.entrada ?? '').trim();
      if (!raw.startsWith('GL1.') || raw.split('.').length !== 3) {
        err(
          'MVX-LIC-001',
          'validacion',
          'El código de licencia no tiene formato GL1.<payload>.<firma> válido.',
        );
      }
      err(
        'MVX-LIC-002',
        'seguridad',
        'La verificación criptográfica solo se ejecuta en el núcleo Rust nativo (Tauri).',
      );
    }
    case 'cmd_respaldo_exportar': {
      exigirAbierto();
      exigirPrincipal();
      const ruta = String(args.rutaDestino ?? '').trim();
      const pass = String(args.contrasena ?? '');
      if (!ruta) err('MVX-VAL-001', 'validacion', 'Indica la ruta o nombre del respaldo.');
      if (pass.length < 8) {
        err(
          'MVX-BKP-002',
          'validacion',
          'Por seguridad, la contraseña del respaldo debe tener al menos 8 caracteres.',
        );
      }
      const nombre = ruta.endsWith('.mipventax') ? ruta : `${ruta}.mipventax`;
      const baseNombre = nombre.split(/[\\/]/).pop() ?? nombre;
      const bytes = 16_384 + st.productos.length * 412 + st.ventas.length * 640;
      st.respaldos.set(baseNombre, {
        bytes,
        locales: st.locales.length,
        creado_ms: Date.now(),
        contrasena: pass,
      });
      const res: ResultadoRespaldoDto = {
        nombre_archivo: baseNombre,
        mensaje: `Respaldo cifrado guardado correctamente: ${baseNombre}`,
        bytes_totales: bytes,
        cantidad_locales: st.locales.length,
        advertencias: [],
      };
      return res as T;
    }
    case 'cmd_respaldo_importar': {
      exigirAbierto();
      exigirPrincipal();
      const ruta = String(args.rutaOrigen ?? '').trim();
      const pass = String(args.contrasena ?? '');
      if (!ruta) err('MVX-VAL-001', 'validacion', 'Indica el archivo .mipventax a restaurar.');
      const baseNombre = ruta.split(/[\\/]/).pop() ?? ruta;
      const guardado = st.respaldos.get(baseNombre);
      if (!guardado) {
        err(
          'MVX-BKP-005',
          'negocio',
          'No se encontró el archivo de respaldo en esta sesión de vista previa.',
        );
      }
      if (guardado.contrasena !== pass) {
        err(
          'MVX-CRI-003',
          'seguridad',
          'No se pudieron descifrar los datos. Verifica la contraseña o si el archivo está dañado.',
        );
      }
      const res: ResultadoRespaldoDto = {
        nombre_archivo: baseNombre,
        mensaje: `Respaldo restaurado atómicamente: ${baseNombre}`,
        bytes_totales: guardado.bytes,
        cantidad_locales: guardado.locales,
        advertencias: [],
      };
      return res as T;
    }
    case 'cmd_auditoria_listar': {
      exigirAbierto();
      const localId = String(args.localId);
      exigirAccesoLocal(localId);
      return structuredClone(st.auditoria.filter((a) => a.local_id === localId)) as T;
    }
    case 'cmd_turno_confirmar_cierre': {
      exigirAbierto();
      if (st.rol !== 'Principal') {
        err('MVX-ROL-001', 'negocio', 'Solo el dispositivo principal puede confirmar cierres.');
      }
      const localId = String(args.localId);
      const turnoId = String(args.turnoId);
      const confirmadoPor = String(args.confirmadoPor || 'Dueño');
      const idx = st.turnos.findIndex((x) => x.local_id === localId && x.id === turnoId);
      if (idx < 0) err('MVX-NEG-404', 'negocio', 'No se encontró el turno solicitado.');
      const tAct = st.turnos[idx]!;
      const cerrado: TurnoDto = {
        ...tAct,
        estado: 'Cerrado',
        cerrado_en_ms: Date.now(),
        cerrado_por: confirmadoPor,
      };
      st.turnos[idx] = cerrado;
      return structuredClone(cerrado) as T;
    }
    case 'cmd_sync_estado': {
      exigirAbierto();
      return construirEstadoSyncSim() as T;
    }
    case 'cmd_sync_configurar': {
      exigirAbierto();
      const entrada = args.entrada as ConfigurarSyncEntrada;
      st.syncTransporte = entrada.transporte_preferido;
      st.syncPolitica = entrada.politica_conflicto;
      st.syncRelayUrl = entrada.relay_url?.trim() || null;
      st.syncRelaySala =
        entrada.relay_sala?.trim() ||
        (st.syncRelayUrl ? 'a1b2c3d4'.repeat(8) : null);
      return construirEstadoSyncSim() as T;
    }
    case 'cmd_sync_iniciar_servidor': {
      exigirAbierto();
      if (st.rol !== 'Principal') {
        err('MVX-ROL-001', 'negocio', 'Solo el dispositivo principal puede iniciar el receptor.');
      }
      if (st.modo !== 'Multiusuario') {
        err('MVX-ROL-004', 'negocio', 'Activa el modo varios dispositivos para sincronizar.');
      }
      const puerto = Number(args.puertoTcp) || 47832;
      st.syncServidorActivo = true;
      st.syncDireccionServidor = `192.168.43.1:${puerto}`;
      return construirEstadoSyncSim() as T;
    }
    case 'cmd_sync_detener_servidor': {
      exigirAbierto();
      st.syncServidorActivo = false;
      st.syncDireccionServidor = null;
      return construirEstadoSyncSim() as T;
    }
    case 'cmd_sync_generar_qr': {
      exigirAbierto();
      if (st.rol !== 'Principal') {
        err('MVX-ROL-001', 'negocio', 'Solo el dispositivo principal genera QR de vinculación.');
      }
      if (st.modo !== 'Multiusuario') {
        err('MVX-ROL-004', 'negocio', 'Activa el modo varios dispositivos para generar QR.');
      }
      const localId = String(args.localId);
      const ttlSeg = Math.max(60, Number(args.ttlSegundos) || 900);
      const loc = st.locales.find((l) => l.id === localId);
      if (!loc) err('MVX-NEG-404', 'negocio', 'No se encontró el local indicado.');
      const ahora = Date.now();
      const eps = st.syncDireccionServidor ? [st.syncDireccionServidor] : ['192.168.43.1:47832'];
      const payload = {
        v: 1,
        negocio_nombre: st.perfil.nombre_negocio,
        local_id: loc.id,
        local_nombre: loc.nombre,
        principal_device_id: 'desktop-principal-demo',
        principal_pub_hex: '1f'.repeat(32),
        token_efimero_hex: '9e'.repeat(32),
        endpoints: eps,
        relay_url: st.syncRelayUrl,
        relay_sala: st.syncRelaySala,
        emitido_en_ms: ahora,
        expira_en_ms: ahora + ttlSeg * 1000,
        firma_hex: 'aa'.repeat(64),
      };
      const dto: QrVinculacionDto = {
        qr_texto: `MVXSYNC1:${JSON.stringify(payload)}`,
        local_id: loc.id,
        local_nombre: loc.nombre,
        token_resumen: '9e9e9e9e',
        endpoints: eps,
        relay_url: st.syncRelayUrl,
        relay_sala: st.syncRelaySala,
        emitido_en_ms: ahora,
        expira_en_ms: payload.expira_en_ms,
      };
      return dto as T;
    }
    case 'cmd_sync_vincular_qr': {
      exigirAbierto();
      const texto = String(args.qrTexto || '').trim();
      if (!texto.startsWith('MVXSYNC1:')) {
        err('MVX-SYN-001', 'validacion', 'El código QR de vinculación es inválido o ya expiró.');
      }
      let parsed: { local_id?: string; endpoints?: string[]; relay_url?: string | null; relay_sala?: string | null };
      try {
        parsed = JSON.parse(texto.slice('MVXSYNC1:'.length)) as typeof parsed;
      } catch {
        err('MVX-SYN-001', 'validacion', 'El código QR de vinculación es inválido o ya expiró.');
      }
      const locId = parsed.local_id || st.locales[0]?.id || '11111111-1111-4111-8111-111111111101';
      st.rol = 'Secundaria';
      st.modo = 'Multiusuario';
      st.rolPersistido = true;
      st.localAsignadoId = locId;
      st.localActivo = { Unico: { local_id: locId } };
      st.accesoRevocadoEnMs = null;
      st.syncEmparejado = true;
      st.syncDireccionRemota = parsed.endpoints?.[0] ?? '192.168.43.1:47832';
      if (parsed.relay_url) st.syncRelayUrl = parsed.relay_url;
      if (parsed.relay_sala) st.syncRelaySala = parsed.relay_sala;
      return construirEstadoSyncSim() as T;
    }
    case 'cmd_sync_sincronizar': {
      exigirAbierto();
      if (st.accesoRevocadoEnMs !== null) {
        err('MVX-ROL-003', 'seguridad', 'Acceso revocado por el dispositivo principal.');
      }
      const pendientes = st.syncBandeja.filter((c) => c.estado === 'Pendiente');
      for (const c of pendientes) {
        c.estado = 'Aplicado';
        c.intentos += 1;
      }
      const ahora = Date.now();
      st.syncUltimoMs = ahora;
      st.syncUltimoMensaje = null;
      const res: ResultadoSyncDto = {
        enviados_aplicados: pendientes.length,
        enviados_duplicados: 0,
        conflictos_detectados: 0,
        enviados_rechazados: 0,
        recibidos_aplicados: 0,
        copia_base_aplicada: Boolean(args.forzarCopiaBase),
        cierre_remoto_aplicado: false,
        peer_dispositivo_id: 'desktop-principal-demo',
        local_id: st.localAsignadoId ?? st.locales[0]?.id ?? '',
        finalizado_en_ms: ahora,
      };
      return res as T;
    }
    case 'cmd_sync_atender_relay': {
      exigirAbierto();
      const ahora = Date.now();
      st.syncUltimoMs = ahora;
      const res: ResultadoSyncDto = {
        enviados_aplicados: 0,
        enviados_duplicados: 0,
        conflictos_detectados: 0,
        enviados_rechazados: 0,
        recibidos_aplicados: 0,
        copia_base_aplicada: false,
        cierre_remoto_aplicado: false,
        peer_dispositivo_id: 'relay-peer-demo',
        local_id: st.locales[0]?.id ?? '',
        finalizado_en_ms: ahora,
      };
      return res as T;
    }
    case 'cmd_sync_descubrir': {
      exigirAbierto();
      const anuncios: AnuncioPrincipalDto[] = st.syncServidorActivo
        ? [
            {
              negocio_nombre: st.perfil.nombre_negocio,
              principal_device_id: 'desktop-principal-demo',
              endpoint: st.syncDireccionServidor ?? '192.168.43.1:47832',
              transporte: st.syncTransporte,
              emitido_en_ms: Date.now(),
            },
          ]
        : [];
      return anuncios as T;
    }
    case 'cmd_sync_preparar_hotspot': {
      exigirAbierto();
      const base = String(args.ssidOpcional || '').trim() || 'MIPVentaX-Cafeteria';
      const cfg: ConfigHotspotDto = {
        plataforma: 'linux',
        es_programatico: true,
        ssid: base,
        clave_wpa2: 'Mvx7Kp4Qn9Tz',
        mecanismo: 'NetworkManager (nmcli / D-Bus)',
        pasos: [
          'Activa el receptor LAN en MIPVentaX.',
          `Crea el punto de acceso Wi-Fi «${base}» desde NetworkManager.`,
          'Conecta cada dispositivo secundario a esa red y escanea el QR.',
        ],
      };
      return cfg as T;
    }
    case 'cmd_sync_bandeja': {
      exigirAbierto();
      const locId = (args.localId as string | null) ?? null;
      const est = (args.estadoFiltro as EstadoComandoSyncDto | null) ?? null;
      return structuredClone(
        st.syncBandeja.filter((c) => (!locId || c.local_id === locId) && (!est || c.estado === est)),
      ) as T;
    }
    case 'cmd_sync_conflictos': {
      exigirAbierto();
      exigirPrincipal();
      const solo = Boolean(args.soloPendientes);
      return structuredClone(
        solo ? st.syncConflictos.filter((c) => c.resolucion === null) : st.syncConflictos,
      ) as T;
    }
    case 'cmd_sync_resolver_conflicto': {
      exigirAbierto();
      exigirPrincipal();
      const cid = String(args.conflictoId);
      const res = args.resolucion as ResolucionConflictoDto;
      const item = st.syncConflictos.find((c) => c.id === cid);
      if (!item) err('MVX-NEG-404', 'negocio', 'Conflicto no encontrado.');
      item.resolucion = res;
      return structuredClone(item) as T;
    }
    case 'cmd_sync_cierre_remoto': {
      exigirAbierto();
      exigirPrincipal();
      return undefined as T;
    }
    default:
      err('MVX-INF-999', 'infraestructura', `Comando no reconocido: ${cmd}`);
  }
}

function construirEstadoSyncSim(): EstadoSyncDto {
  const pend = st.syncBandeja.filter((c) => c.estado === 'Pendiente').length;
  const env = st.syncBandeja.filter((c) => c.estado === 'Enviado').length;
  const apl = st.syncBandeja.filter((c) => c.estado === 'Aplicado').length;
  const rech = st.syncBandeja.filter((c) => c.estado === 'Rechazado').length;
  const conf = st.syncConflictos.filter((c) => c.resolucion === null).length;
  const turnosPend = st.turnos.filter((t) => t.estado === 'PendienteConfirmacionCierre').length;
  const aviso =
    st.accesoRevocadoEnMs !== null
      ? 'Revocado'
      : conf > 0
        ? 'ConConflictos'
        : st.syncServidorActivo
          ? 'EsperandoPares'
          : st.syncUltimoMs !== null && pend === 0
            ? 'AlDia'
            : 'SinConexion';
  return {
    aviso,
    pendientes: pend,
    enviados: env,
    aplicados: apl,
    rechazados: rech,
    conflictos_pendientes: conf,
    turnos_por_confirmar: turnosPend,
    transporte_preferido: st.syncTransporte,
    politica_conflicto: st.syncPolitica,
    servidor_activo: st.syncServidorActivo,
    direccion_servidor: st.syncDireccionServidor,
    direccion_remota: st.syncDireccionRemota,
    relay_url: st.syncRelayUrl,
    relay_sala: st.syncRelaySala,
    clave_publica_local_hex: '1f'.repeat(32),
    ultimo_sync_en_ms: st.syncUltimoMs,
    ultimo_mensaje: st.syncUltimoMensaje,
    emparejado: st.syncEmparejado,
  };
}

let actualizacionSim: import('./tipos').InfoActualizacionDto = {
  version_actual: '0.1.0',
  version_disponible: null,
  obligatoria: false,
  notas_lanzamiento: null,
  estado: 'AlDia',
  progreso_pct: 0,
  respaldo_previo_ruta: null,
  requiere_reinicio: false,
};

export async function comprobarActualizacion(
  manifiestoJson?: string | null,
): Promise<import('./tipos').InfoActualizacionDto> {
  if (manifiestoJson) {
    const parsed = JSON.parse(manifiestoJson) as {
      version?: string;
      obligatoria?: boolean;
      notas?: string;
    };
    const nueva = (parsed.version ?? '').trim();
    if (nueva && nueva !== actualizacionSim.version_actual) {
      const obligatoria = Boolean(parsed.obligatoria);
      actualizacionSim = {
        ...actualizacionSim,
        version_disponible: nueva,
        obligatoria,
        notas_lanzamiento: parsed.notas ?? null,
        estado: obligatoria ? 'BloqueadaObligatoria' : 'Disponible',
        progreso_pct: 0,
        requiere_reinicio: false,
      };
    }
  }
  return { ...actualizacionSim };
}

export async function instalarActualizacion(): Promise<
  import('./tipos').InfoActualizacionDto
> {
  if (
    actualizacionSim.estado !== 'Disponible' &&
    actualizacionSim.estado !== 'BloqueadaObligatoria'
  ) {
    throw new Error('No hay actualización pendiente para instalar');
  }
  actualizacionSim = {
    ...actualizacionSim,
    estado: 'ListoParaReiniciar',
    progreso_pct: 100,
    respaldo_previo_ruta: `respaldos_previos/pre-${actualizacionSim.version_actual}.db`,
    requiere_reinicio: true,
  };
  return { ...actualizacionSim };
}

export async function reiniciarTrasActualizar(): Promise<
  import('./tipos').InfoActualizacionDto
> {
  if (actualizacionSim.estado !== 'ListoParaReiniciar') {
    throw new Error('La actualización aún no está lista para reiniciar');
  }
  actualizacionSim = {
    version_actual:
      actualizacionSim.version_disponible ?? actualizacionSim.version_actual,
    version_disponible: null,
    obligatoria: false,
    notas_lanzamiento: null,
    estado: 'AlDia',
    progreso_pct: 0,
    respaldo_previo_ruta: actualizacionSim.respaldo_previo_ruta,
    requiere_reinicio: false,
  };
  return { ...actualizacionSim };
}
