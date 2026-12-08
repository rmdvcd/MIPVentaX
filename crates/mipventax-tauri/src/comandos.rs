// RUST-10, ARQ-02, ARQ-11, FFI-08
//! Comandos `#[tauri::command]` delgados: **cero** lógica de negocio ni acceso a BD;
//! cada comando delega directamente en [`mipventax_ffi::MIPVentaXCore`].

#![allow(clippy::needless_pass_by_value)]

use mipventax_ffi::{
    formatear_cup, parsear_cup, verificar_panic_safety, AbrirTurnoEntrada, AnuncioPrincipalDto,
    CerrarTurnoEntrada, ClienteFijoDto, ComandoSyncDto, ConfigHotspotDto, ConfigurarSyncEntrada,
    ConflictoSyncDto, ConsolidadoDto, CrearClienteEntrada, CrearInsumoEntrada,
    CrearProductoEntrada, CrearServicioEntrada, EstadoComandoSyncDto, EstadoLicenciaDto,
    EstadoSyncDto, InfoNucleoDto, InsumoDto, LocalActivoDto,
    LocalDto, ModoUsoDto, PerfilDto,
    PrecioHistoricoDto, ProductoDto, QrVinculacionDto, RegistrarVentaEntrada, RegistroAuditoriaDto,
    ResolucionConflictoDto, ResultadoProductoDto, ResultadoRespaldoDto, ResultadoSyncDto,
    ResumenLocalDto, RevincularEntrada, RolDto, ServicioDto, TarjetaCobroDto, TelefonoCobroDto,
    TurnoDto, VentaDto, VinculacionDto, VincularSecundariaEntrada,
};
use mipventax_ffi::InfoActualizacionDto;
use tauri::{AppHandle, Runtime, State};

use crate::estado::{
    emitir_seguro, EstadoApp, PayloadEntidad, PayloadLocalActivo, ResultadoComando,
    EVENTO_LICENCIA, EVENTO_LOCAL_ACTIVO, EVENTO_RESPALDO, EVENTO_SYNC, EVENTO_TURNO, EVENTO_VENTA,
};

/// Devuelve metadatos seguros del núcleo (`version`, `rol`, `modo_uso`, `zona_horaria`).
#[tauri::command]
pub async fn cmd_info_nucleo(estado: State<'_, EstadoApp>) -> ResultadoComando<InfoNucleoDto> {
    estado.core().info_nucleo().await.map_err(Into::into)
}

/// Devuelve el rol actual en tiempo de ejecución (`FFI-10`).
#[must_use]
#[tauri::command]
pub fn cmd_rol(estado: State<'_, EstadoApp>) -> RolDto {
    estado.core().rol()
}

/// Cierra la instancia del núcleo de forma idempotente (`FFI-05`).
#[tauri::command]
pub fn cmd_cerrar(estado: State<'_, EstadoApp>) -> ResultadoComando<()> {
    estado.core().close().map_err(Into::into)
}

/// Cambia rol y modo en tiempo de ejecución sin perder datos (`ARQ-11`, `USR-05`).
#[tauri::command]
pub async fn cmd_cambiar_rol_y_modo(
    estado: State<'_, EstadoApp>,
    nuevo_modo: ModoUsoDto,
    nuevo_rol: RolDto,
    local_asignado_id: Option<String>,
) -> ResultadoComando<InfoNucleoDto> {
    estado
        .core()
        .cambiar_rol_y_modo(nuevo_modo, nuevo_rol, local_asignado_id)
        .await
        .map_err(Into::into)
}

/// Migra el negocio de `MonoUsuario` a `Multiusuario` como `Principal` sin perder datos (`USR-05`).
#[tauri::command]
pub async fn cmd_migrar_a_multiusuario(
    estado: State<'_, EstadoApp>,
) -> ResultadoComando<InfoNucleoDto> {
    estado
        .core()
        .migrar_a_multiusuario()
        .await
        .map_err(Into::into)
}

/// Re-vincula explícitamente este dispositivo para cambiar su rol persistido (`ARQ-12`).
#[tauri::command]
pub async fn cmd_revincular_dispositivo(
    estado: State<'_, EstadoApp>,
    entrada: RevincularEntrada,
) -> ResultadoComando<InfoNucleoDto> {
    estado
        .core()
        .revincular_dispositivo(entrada)
        .await
        .map_err(Into::into)
}

/// Vincula un dispositivo secundario a un local activo (**solo `Principal`**, `USR-06`, `UI-11`).
#[tauri::command]
pub async fn cmd_vinculacion_crear(
    estado: State<'_, EstadoApp>,
    entrada: VincularSecundariaEntrada,
) -> ResultadoComando<VinculacionDto> {
    estado
        .core()
        .vincular_secundaria(entrada)
        .await
        .map_err(Into::into)
}

/// Lista los dispositivos secundarios vinculados (**solo `Principal`**, `DB-18`, `UI-11`).
#[tauri::command]
pub async fn cmd_vinculaciones_listar(
    estado: State<'_, EstadoApp>,
    local_id: Option<String>,
    solo_activas: bool,
) -> ResultadoComando<Vec<VinculacionDto>> {
    estado
        .core()
        .listar_vinculaciones(local_id, solo_activas)
        .await
        .map_err(Into::into)
}

/// Reasigna el local de un dispositivo secundario activo (**solo `Principal`**, `USR-06`).
#[tauri::command]
pub async fn cmd_vinculacion_reasignar_local(
    estado: State<'_, EstadoApp>,
    dispositivo_id: String,
    nuevo_local_id: String,
) -> ResultadoComando<VinculacionDto> {
    estado
        .core()
        .reasignar_local_secundaria(dispositivo_id, nuevo_local_id)
        .await
        .map_err(Into::into)
}

/// Revoca el acceso de un dispositivo secundario (**solo `Principal`**, `USR-07`).
#[tauri::command]
pub async fn cmd_vinculacion_revocar(
    estado: State<'_, EstadoApp>,
    local_id: String,
    dispositivo_id: String,
) -> ResultadoComando<VinculacionDto> {
    estado
        .core()
        .revocar_secundaria(local_id, dispositivo_id)
        .await
        .map_err(Into::into)
}

/// Aplica revocación local sobre una `Secundaria` bloqueando sus operaciones (`USR-07`).
#[tauri::command]
pub async fn cmd_aplicar_revocacion_local(
    estado: State<'_, EstadoApp>,
    motivo: Option<String>,
) -> ResultadoComando<InfoNucleoDto> {
    estado
        .core()
        .aplicar_revocacion_local(motivo)
        .await
        .map_err(Into::into)
}

/// Formatea centavos CUP a texto `es-CU`.
#[must_use]
#[tauri::command]
pub fn cmd_formatear_cup(centavos: i64) -> String {
    formatear_cup(centavos)
}

/// Parsea texto CUP a centavos enteros exactos `i64`.
#[tauri::command]
pub fn cmd_parsear_cup(entrada: String) -> ResultadoComando<i64> {
    parsear_cup(entrada).map_err(Into::into)
}

/// Comprueba aislamiento de pánicos en la frontera FFI (`FFI-09`, `SEC-10`).
#[tauri::command]
pub fn cmd_verificar_panic_safety(detonar: bool) -> ResultadoComando<String> {
    verificar_panic_safety(detonar).map_err(Into::into)
}

/// Activa o desactiva la protección nativa contra captura de pantalla (`SEC-05`).
///
/// Devuelve `true` si el sistema operativo aplicó la protección nativa
/// (Windows `WDA_EXCLUDEFROMCAPTURE` / macOS `NSWindowSharingNone`) y `false`
/// cuando el entorno gráfico (p. ej. algunos compositores Linux) no la soporta.
#[must_use]
#[tauri::command]
pub fn cmd_proteccion_pantalla<R: Runtime>(
    ventana: tauri::WebviewWindow<R>,
    habilitada: bool,
) -> bool {
    ventana.set_content_protected(habilitada).is_ok()
}

// ────────────────────────── LOCALES ──────────────────────────

/// Crea un local (**solo `Principal`**).
#[tauri::command]
pub async fn cmd_local_crear(
    estado: State<'_, EstadoApp>,
    nombre: String,
    direccion: Option<String>,
) -> ResultadoComando<LocalDto> {
    estado
        .core()
        .crear_local(nombre, direccion)
        .await
        .map_err(Into::into)
}

/// Edita nombre y dirección de un local (**solo `Principal`**).
#[tauri::command]
pub async fn cmd_local_editar(
    estado: State<'_, EstadoApp>,
    local_id: String,
    nuevo_nombre: String,
    nueva_direccion: Option<String>,
) -> ResultadoComando<LocalDto> {
    estado
        .core()
        .editar_local(local_id, nuevo_nombre, nueva_direccion)
        .await
        .map_err(Into::into)
}

/// Desactiva un local (**solo `Principal`**).
#[tauri::command]
pub async fn cmd_local_desactivar(
    estado: State<'_, EstadoApp>,
    local_id: String,
) -> ResultadoComando<()> {
    estado
        .core()
        .desactivar_local(local_id)
        .await
        .map_err(Into::into)
}

/// Lista locales visibles según el rol.
#[tauri::command]
pub async fn cmd_locales_listar(
    estado: State<'_, EstadoApp>,
    solo_activos: bool,
) -> ResultadoComando<Vec<LocalDto>> {
    estado
        .core()
        .listar_locales(solo_activos)
        .await
        .map_err(Into::into)
}

/// Obtiene el local activo persistido.
#[tauri::command]
pub async fn cmd_local_activo_obtener(
    estado: State<'_, EstadoApp>,
) -> ResultadoComando<LocalActivoDto> {
    estado
        .core()
        .obtener_local_activo()
        .await
        .map_err(Into::into)
}

/// Cambia el local activo persistido y notifica al *frontend*.
#[tauri::command]
pub async fn cmd_local_activo_seleccionar<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    seleccion: LocalActivoDto,
) -> ResultadoComando<()> {
    estado
        .core()
        .seleccionar_local_activo(seleccion.clone())
        .await?;
    emitir_seguro(&app, EVENTO_LOCAL_ACTIVO, PayloadLocalActivo { seleccion });
    Ok(())
}

/// Resumen operativo exacto de un local.
#[tauri::command]
pub async fn cmd_resumen_local(
    estado: State<'_, EstadoApp>,
    local_id: String,
    desde_ms: i64,
    hasta_ms: i64,
) -> ResultadoComando<ResumenLocalDto> {
    estado
        .core()
        .resumen_local(local_id, desde_ms, hasta_ms)
        .await
        .map_err(Into::into)
}

/// Vista consolidada `"Todos los locales"` (**solo `Principal`**).
#[tauri::command]
pub async fn cmd_consolidado(
    estado: State<'_, EstadoApp>,
    desde_ms: i64,
    hasta_ms: i64,
    solo_activos: bool,
) -> ResultadoComando<ConsolidadoDto> {
    estado
        .core()
        .consolidado(desde_ms, hasta_ms, solo_activos)
        .await
        .map_err(Into::into)
}

// ────────────────────────── CATÁLOGO Y PRECIOS ──────────────────────────

/// Crea un producto en un local.
#[tauri::command]
pub async fn cmd_producto_crear(
    estado: State<'_, EstadoApp>,
    entrada: CrearProductoEntrada,
) -> ResultadoComando<ResultadoProductoDto> {
    estado
        .core()
        .crear_producto(entrada)
        .await
        .map_err(Into::into)
}

/// Lista productos de un local.
#[tauri::command]
pub async fn cmd_productos_listar(
    estado: State<'_, EstadoApp>,
    local_id: String,
    solo_activos: bool,
) -> ResultadoComando<Vec<ProductoDto>> {
    estado
        .core()
        .listar_productos(local_id, solo_activos)
        .await
        .map_err(Into::into)
}

/// Cambia precio de un producto en un local (**solo `Principal`**).
#[tauri::command]
pub async fn cmd_precio_cambiar(
    estado: State<'_, EstadoApp>,
    local_id: String,
    producto_id: String,
    nuevo_precio_centavos: i64,
) -> ResultadoComando<ResultadoProductoDto> {
    estado
        .core()
        .cambiar_precio_producto(local_id, producto_id, nuevo_precio_centavos)
        .await
        .map_err(Into::into)
}

/// Lista el historial de precios de un producto.
#[tauri::command]
pub async fn cmd_precios_historial(
    estado: State<'_, EstadoApp>,
    local_id: String,
    producto_id: String,
) -> ResultadoComando<Vec<PrecioHistoricoDto>> {
    estado
        .core()
        .listar_historial_precios(local_id, producto_id)
        .await
        .map_err(Into::into)
}

/// Crea un insumo.
#[tauri::command]
pub async fn cmd_insumo_crear(
    estado: State<'_, EstadoApp>,
    entrada: CrearInsumoEntrada,
) -> ResultadoComando<InsumoDto> {
    estado
        .core()
        .crear_insumo(entrada)
        .await
        .map_err(Into::into)
}

/// Lista insumos de un local.
#[tauri::command]
pub async fn cmd_insumos_listar(
    estado: State<'_, EstadoApp>,
    local_id: String,
    solo_activos: bool,
) -> ResultadoComando<Vec<InsumoDto>> {
    estado
        .core()
        .listar_insumos(local_id, solo_activos)
        .await
        .map_err(Into::into)
}

/// Crea un servicio.
#[tauri::command]
pub async fn cmd_servicio_crear(
    estado: State<'_, EstadoApp>,
    entrada: CrearServicioEntrada,
) -> ResultadoComando<ServicioDto> {
    estado
        .core()
        .crear_servicio(entrada)
        .await
        .map_err(Into::into)
}

/// Lista servicios de un local.
#[tauri::command]
pub async fn cmd_servicios_listar(
    estado: State<'_, EstadoApp>,
    local_id: String,
    solo_activos: bool,
) -> ResultadoComando<Vec<ServicioDto>> {
    estado
        .core()
        .listar_servicios(local_id, solo_activos)
        .await
        .map_err(Into::into)
}

// ────────────────────────── TURNOS Y VENTAS ──────────────────────────

/// Abre un turno de caja y emite [`EVENTO_TURNO`].
#[tauri::command]
pub async fn cmd_turno_abrir<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    entrada: AbrirTurnoEntrada,
) -> ResultadoComando<TurnoDto> {
    let turno = estado.core().abrir_turno(entrada).await?;
    emitir_seguro(
        &app,
        EVENTO_TURNO,
        PayloadEntidad {
            referencia: turno.id.clone(),
            local_id: Some(turno.local_id.clone()),
        },
    );
    Ok(turno)
}

/// Obtiene el turno abierto de un local.
#[tauri::command]
pub async fn cmd_turno_obtener_abierto(
    estado: State<'_, EstadoApp>,
    local_id: String,
) -> ResultadoComando<Option<TurnoDto>> {
    estado
        .core()
        .obtener_turno_abierto(local_id)
        .await
        .map_err(Into::into)
}

/// Lista turnos de un local.
#[tauri::command]
pub async fn cmd_turnos_listar(
    estado: State<'_, EstadoApp>,
    local_id: String,
) -> ResultadoComando<Vec<TurnoDto>> {
    estado
        .core()
        .listar_turnos(local_id)
        .await
        .map_err(Into::into)
}

/// Cierra un turno (o solicita cierre *offline* en `Secundaria`) y emite [`EVENTO_TURNO`].
#[tauri::command]
pub async fn cmd_turno_cerrar<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    entrada: CerrarTurnoEntrada,
) -> ResultadoComando<TurnoDto> {
    let turno = estado.core().cerrar_turno(entrada).await?;
    emitir_seguro(
        &app,
        EVENTO_TURNO,
        PayloadEntidad {
            referencia: turno.id.clone(),
            local_id: Some(turno.local_id.clone()),
        },
    );
    Ok(turno)
}

/// Registra una venta idempotente y emite [`EVENTO_VENTA`].
#[tauri::command]
pub async fn cmd_venta_registrar<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    entrada: RegistrarVentaEntrada,
) -> ResultadoComando<VentaDto> {
    let venta = estado.core().registrar_venta(entrada).await?;
    emitir_seguro(
        &app,
        EVENTO_VENTA,
        PayloadEntidad {
            referencia: venta.id.clone(),
            local_id: Some(venta.local_id.clone()),
        },
    );
    Ok(venta)
}

/// Lista ventas en rango `[desde_ms, hasta_ms]`.
#[tauri::command]
pub async fn cmd_ventas_listar(
    estado: State<'_, EstadoApp>,
    local_id: String,
    desde_ms: i64,
    hasta_ms: i64,
) -> ResultadoComando<Vec<VentaDto>> {
    estado
        .core()
        .listar_ventas_rango(local_id, desde_ms, hasta_ms)
        .await
        .map_err(Into::into)
}

// ────────────────────────── CLIENTES, PERFIL Y COBRO ──────────────────────────

/// Crea un cliente fijo.
#[tauri::command]
pub async fn cmd_cliente_crear(
    estado: State<'_, EstadoApp>,
    entrada: CrearClienteEntrada,
) -> ResultadoComando<ClienteFijoDto> {
    estado
        .core()
        .crear_cliente(entrada)
        .await
        .map_err(Into::into)
}

/// Lista clientes fijos.
#[tauri::command]
pub async fn cmd_clientes_listar(
    estado: State<'_, EstadoApp>,
    local_id: String,
    solo_activos: bool,
) -> ResultadoComando<Vec<ClienteFijoDto>> {
    estado
        .core()
        .listar_clientes(local_id, solo_activos)
        .await
        .map_err(Into::into)
}

/// Obtiene el perfil del negocio.
#[tauri::command]
pub async fn cmd_perfil_obtener(
    estado: State<'_, EstadoApp>,
) -> ResultadoComando<Option<PerfilDto>> {
    estado.core().obtener_perfil().await.map_err(Into::into)
}

/// Guarda el perfil del negocio (**solo `Principal`**).
#[tauri::command]
pub async fn cmd_perfil_guardar(
    estado: State<'_, EstadoApp>,
    entrada: PerfilDto,
) -> ResultadoComando<PerfilDto> {
    estado
        .core()
        .guardar_perfil(entrada)
        .await
        .map_err(Into::into)
}

/// Guarda una tarjeta de cobro electrónico (**solo `Principal`**).
#[tauri::command]
pub async fn cmd_tarjeta_guardar(
    estado: State<'_, EstadoApp>,
    local_id: String,
    numero: String,
    etiqueta: String,
) -> ResultadoComando<TarjetaCobroDto> {
    estado
        .core()
        .guardar_tarjeta_cobro(local_id, numero, etiqueta)
        .await
        .map_err(Into::into)
}

/// Lista tarjetas de cobro de un local.
#[tauri::command]
pub async fn cmd_tarjetas_listar(
    estado: State<'_, EstadoApp>,
    local_id: String,
) -> ResultadoComando<Vec<TarjetaCobroDto>> {
    estado
        .core()
        .listar_tarjetas_cobro(local_id)
        .await
        .map_err(Into::into)
}

/// Guarda un teléfono de cobro electrónico (**solo `Principal`**).
#[tauri::command]
pub async fn cmd_telefono_guardar(
    estado: State<'_, EstadoApp>,
    local_id: String,
    numero: String,
    etiqueta: String,
) -> ResultadoComando<TelefonoCobroDto> {
    estado
        .core()
        .guardar_telefono_cobro(local_id, numero, etiqueta)
        .await
        .map_err(Into::into)
}

/// Lista teléfonos de cobro de un local.
#[tauri::command]
pub async fn cmd_telefonos_listar(
    estado: State<'_, EstadoApp>,
    local_id: String,
) -> ResultadoComando<Vec<TelefonoCobroDto>> {
    estado
        .core()
        .listar_telefonos_cobro(local_id)
        .await
        .map_err(Into::into)
}

// ────────────────────────── LICENCIA, RESPALDO Y AUDITORÍA ──────────────────────────

/// Evalúa el estado actual de la licencia.
#[tauri::command]
pub async fn cmd_licencia_estado(
    estado: State<'_, EstadoApp>,
) -> ResultadoComando<EstadoLicenciaDto> {
    estado.core().estado_licencia().await.map_err(Into::into)
}

/// Inicia el período de prueba de 15 días (**solo `Principal`**) y emite [`EVENTO_LICENCIA`].
#[tauri::command]
pub async fn cmd_licencia_iniciar_trial<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
) -> ResultadoComando<EstadoLicenciaDto> {
    let lic = estado.core().iniciar_trial().await?;
    emitir_seguro(&app, EVENTO_LICENCIA, lic.clone());
    Ok(lic)
}

/// Activa una licencia desde texto, QR o enlace (**solo `Principal`**) y emite [`EVENTO_LICENCIA`].
#[tauri::command]
pub async fn cmd_licencia_activar<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    entrada: String,
) -> ResultadoComando<EstadoLicenciaDto> {
    let lic = estado.core().activar_licencia(entrada).await?;
    emitir_seguro(&app, EVENTO_LICENCIA, lic.clone());
    Ok(lic)
}

/// Exporta respaldo `.mipventax` a disco (**solo `Principal`**) y emite [`EVENTO_RESPALDO`].
#[tauri::command]
pub async fn cmd_respaldo_exportar<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    ruta_destino: String,
    contrasena: String,
) -> ResultadoComando<ResultadoRespaldoDto> {
    let res = estado
        .core()
        .exportar_respaldo_archivo(ruta_destino, contrasena)
        .await?;
    emitir_seguro(
        &app,
        EVENTO_RESPALDO,
        PayloadEntidad {
            referencia: res.nombre_archivo.clone(),
            local_id: None,
        },
    );
    Ok(res)
}

/// Importa respaldo `.mipventax` desde disco (**solo `Principal`**) y emite [`EVENTO_RESPALDO`].
#[tauri::command]
pub async fn cmd_respaldo_importar<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    ruta_origen: String,
    contrasena: Option<String>,
) -> ResultadoComando<ResultadoRespaldoDto> {
    let res = estado
        .core()
        .importar_respaldo_archivo(ruta_origen, contrasena)
        .await?;
    emitir_seguro(
        &app,
        EVENTO_RESPALDO,
        PayloadEntidad {
            referencia: res.nombre_archivo.clone(),
            local_id: None,
        },
    );
    Ok(res)
}

/// Lista registros de auditoría inmutables del local.
#[tauri::command]
pub async fn cmd_auditoria_listar(
    estado: State<'_, EstadoApp>,
    local_id: String,
) -> ResultadoComando<Vec<RegistroAuditoriaDto>> {
    estado
        .core()
        .listar_auditoria(local_id)
        .await
        .map_err(Into::into)
}

// ────────────────────────── SINCRONIZACIÓN (`MOD-14`, `SYN-01..15`, `USR-08`) ──────────────────────────

/// Confirma definitivamente un cierre de turno pendiente (**solo `Principal`**, `USR-08`).
#[tauri::command]
pub async fn cmd_turno_confirmar_cierre<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    local_id: String,
    turno_id: String,
    confirmado_por: String,
) -> ResultadoComando<TurnoDto> {
    let turno = estado
        .core()
        .confirmar_cierre_turno(local_id, turno_id, confirmado_por)
        .await?;
    emitir_seguro(
        &app,
        EVENTO_TURNO,
        PayloadEntidad {
            referencia: turno.id.clone(),
            local_id: Some(turno.local_id.clone()),
        },
    );
    Ok(turno)
}

/// Obtiene la instantánea actual de sincronización (`SYN-12`, `MOD-14`).
#[tauri::command]
pub async fn cmd_sync_estado(estado: State<'_, EstadoApp>) -> ResultadoComando<EstadoSyncDto> {
    estado.core().estado_sync().await.map_err(Into::into)
}

/// Configura transporte preferido, política de conflictos y relay E2EE (`SYN-01..04`, `SYN-13`).
#[tauri::command]
pub async fn cmd_sync_configurar<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    entrada: ConfigurarSyncEntrada,
) -> ResultadoComando<EstadoSyncDto> {
    let res = estado.core().configurar_sync(entrada).await?;
    emitir_seguro(
        &app,
        EVENTO_SYNC,
        PayloadEntidad {
            referencia: "config".to_owned(),
            local_id: None,
        },
    );
    Ok(res)
}

/// Inicia el receptor TCP cifrado y baliza UDP (**solo `Principal`**, `SYN-01..06`).
#[tauri::command]
pub async fn cmd_sync_iniciar_servidor<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    puerto_tcp: u16,
    puerto_udp: u16,
) -> ResultadoComando<EstadoSyncDto> {
    let res = estado
        .core()
        .iniciar_servidor_sync(puerto_tcp, puerto_udp)
        .await?;
    emitir_seguro(
        &app,
        EVENTO_SYNC,
        PayloadEntidad {
            referencia: "servidor_iniciado".to_owned(),
            local_id: None,
        },
    );
    Ok(res)
}

/// Detiene el receptor TCP/UDP (**solo `Principal`**).
#[tauri::command]
pub async fn cmd_sync_detener_servidor<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
) -> ResultadoComando<EstadoSyncDto> {
    let res = estado.core().detener_servidor_sync().await?;
    emitir_seguro(
        &app,
        EVENTO_SYNC,
        PayloadEntidad {
            referencia: "servidor_detenido".to_owned(),
            local_id: None,
        },
    );
    Ok(res)
}

/// Genera y firma un código QR de vinculación efímero (**solo `Principal`**, `SYN-05`).
#[tauri::command]
pub async fn cmd_sync_generar_qr(
    estado: State<'_, EstadoApp>,
    local_id: String,
    ttl_segundos: u32,
) -> ResultadoComando<QrVinculacionDto> {
    estado
        .core()
        .generar_qr_vinculacion(local_id, ttl_segundos)
        .await
        .map_err(Into::into)
}

/// Empareja esta instancia como `Secundaria` leyendo un QR `MVXSYNC1:...` (`SYN-05`).
#[tauri::command]
pub async fn cmd_sync_vincular_qr<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    qr_texto: String,
    nombre_empleado: Option<String>,
) -> ResultadoComando<EstadoSyncDto> {
    let res = estado
        .core()
        .vincular_con_qr(qr_texto, nombre_empleado)
        .await?;
    emitir_seguro(
        &app,
        EVENTO_SYNC,
        PayloadEntidad {
            referencia: "emparejado".to_owned(),
            local_id: None,
        },
    );
    Ok(res)
}

/// Ejecuta un ciclo de sincronización desde la `Secundaria` (`SYN-06..11`).
#[tauri::command]
pub async fn cmd_sync_sincronizar<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    direccion_opcional: Option<String>,
    forzar_copia_base: bool,
) -> ResultadoComando<ResultadoSyncDto> {
    let res = estado
        .core()
        .sincronizar_ahora(direccion_opcional, forzar_copia_base)
        .await?;
    emitir_seguro(
        &app,
        EVENTO_SYNC,
        PayloadEntidad {
            referencia: res.peer_dispositivo_id.clone(),
            local_id: Some(res.local_id.clone()),
        },
    );
    Ok(res)
}

/// Conecta el **Principal** una vez al relay E2EE para atender una secundaria (`SYN-04`).
#[tauri::command]
pub async fn cmd_sync_atender_relay<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    relay_url: String,
    sala_hex: String,
    timeout_ms: u32,
) -> ResultadoComando<ResultadoSyncDto> {
    let res = estado
        .core()
        .atender_relay_una_vez(relay_url, sala_hex, timeout_ms)
        .await?;
    emitir_seguro(
        &app,
        EVENTO_SYNC,
        PayloadEntidad {
            referencia: res.peer_dispositivo_id.clone(),
            local_id: Some(res.local_id.clone()),
        },
    );
    Ok(res)
}

/// Descubre principales en red local (`SYN-01`, `SYN-03`).
#[tauri::command]
pub async fn cmd_sync_descubrir(
    estado: State<'_, EstadoApp>,
    puerto_udp: u16,
    timeout_ms: u32,
) -> ResultadoComando<Vec<AnuncioPrincipalDto>> {
    estado
        .core()
        .descubrir_principales_sync(puerto_udp, timeout_ms)
        .await
        .map_err(Into::into)
}

/// Prepara configuración y guía de hotspot según SO (**solo `Principal`**, `SYN-02`, `ARQ-17`).
#[tauri::command]
pub async fn cmd_sync_preparar_hotspot(
    estado: State<'_, EstadoApp>,
    ssid_opcional: Option<String>,
) -> ResultadoComando<ConfigHotspotDto> {
    estado
        .core()
        .preparar_hotspot_sync(ssid_opcional)
        .await
        .map_err(Into::into)
}

/// Lista comandos persistidos en la bandeja `sync_comando` (`SYN-07`, `SYN-15`).
#[tauri::command]
pub async fn cmd_sync_bandeja(
    estado: State<'_, EstadoApp>,
    local_id: Option<String>,
    estado_filtro: Option<EstadoComandoSyncDto>,
) -> ResultadoComando<Vec<ComandoSyncDto>> {
    estado
        .core()
        .listar_bandeja_sync(local_id, estado_filtro)
        .await
        .map_err(Into::into)
}

/// Lista conflictos de entidades mutables (`SYN-13`).
#[tauri::command]
pub async fn cmd_sync_conflictos(
    estado: State<'_, EstadoApp>,
    solo_pendientes: bool,
) -> ResultadoComando<Vec<ConflictoSyncDto>> {
    estado
        .core()
        .listar_conflictos_sync(solo_pendientes)
        .await
        .map_err(Into::into)
}

/// Resuelve un conflicto mutable (**solo `Principal`**, `SYN-13`).
#[tauri::command]
pub async fn cmd_sync_resolver_conflicto<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    conflicto_id: String,
    resolucion: ResolucionConflictoDto,
    autor: String,
) -> ResultadoComando<ConflictoSyncDto> {
    let res = estado
        .core()
        .resolver_conflicto_sync(conflicto_id, resolucion, autor)
        .await?;
    emitir_seguro(
        &app,
        EVENTO_SYNC,
        PayloadEntidad {
            referencia: res.id.clone(),
            local_id: Some(res.local_id.clone()),
        },
    );
    Ok(res)
}

/// Programa una orden firmada `CierreRemoto` para una secundaria (**solo `Principal`**, `SYN-11`).
#[tauri::command]
pub async fn cmd_sync_cierre_remoto<R: Runtime>(
    app: AppHandle<R>,
    estado: State<'_, EstadoApp>,
    dispositivo_id: String,
    motivo: String,
    revocar_acceso: bool,
) -> ResultadoComando<()> {
    estado
        .core()
        .enviar_cierre_remoto(dispositivo_id.clone(), motivo, revocar_acceso)
        .await?;
    emitir_seguro(
        &app,
        EVENTO_SYNC,
        PayloadEntidad {
            referencia: dispositivo_id,
            local_id: None,
        },
    );
    Ok(())
}

/// Registra todos los comandos `#[tauri::command]` en un `tauri::Builder` (`FFI-08`).
pub fn configurar_builder<R: Runtime>(
    builder: tauri::Builder<R>,
    estado: EstadoApp,
) -> tauri::Builder<R> {
    builder
        .manage(estado)
        .invoke_handler(tauri::generate_handler![
            cmd_info_nucleo,
            cmd_rol,
            cmd_cerrar,
            cmd_cambiar_rol_y_modo,
            cmd_migrar_a_multiusuario,
            cmd_revincular_dispositivo,
            cmd_vinculacion_crear,
            cmd_vinculaciones_listar,
            cmd_vinculacion_reasignar_local,
            cmd_vinculacion_revocar,
            cmd_aplicar_revocacion_local,
            cmd_formatear_cup,
            cmd_parsear_cup,
            cmd_verificar_panic_safety,
            cmd_proteccion_pantalla,
            cmd_local_crear,
            cmd_local_editar,
            cmd_local_desactivar,
            cmd_locales_listar,
            cmd_local_activo_obtener,
            cmd_local_activo_seleccionar,
            cmd_resumen_local,
            cmd_consolidado,
            cmd_producto_crear,
            cmd_productos_listar,
            cmd_precio_cambiar,
            cmd_precios_historial,
            cmd_insumo_crear,
            cmd_insumos_listar,
            cmd_servicio_crear,
            cmd_servicios_listar,
            cmd_turno_abrir,
            cmd_turno_obtener_abierto,
            cmd_turnos_listar,
            cmd_turno_cerrar,
            cmd_venta_registrar,
            cmd_ventas_listar,
            cmd_cliente_crear,
            cmd_clientes_listar,
            cmd_perfil_obtener,
            cmd_perfil_guardar,
            cmd_tarjeta_guardar,
            cmd_tarjetas_listar,
            cmd_telefono_guardar,
            cmd_telefonos_listar,
            cmd_licencia_estado,
            cmd_licencia_iniciar_trial,
            cmd_licencia_activar,
            cmd_respaldo_exportar,
            cmd_respaldo_importar,
            cmd_auditoria_listar,
            cmd_turno_confirmar_cierre,
            cmd_sync_estado,
            cmd_sync_configurar,
            cmd_sync_iniciar_servidor,
            cmd_sync_detener_servidor,
            cmd_sync_generar_qr,
            cmd_sync_vincular_qr,
            cmd_sync_sincronizar,
            cmd_sync_atender_relay,
            cmd_sync_descubrir,
            cmd_sync_preparar_hotspot,
            cmd_sync_bandeja,
            cmd_sync_conflictos,
            cmd_sync_resolver_conflicto,
            cmd_sync_cierre_remoto,
            cmd_actualizacion_comprobar,
            cmd_actualizacion_instalar,
            cmd_actualizacion_reiniciar,
        ])
}

/// Comprueba actualizaciones disponibles según manifiesto local (`MOD-19`).
#[tauri::command]
pub async fn cmd_actualizacion_comprobar(
    estado: State<'_, EstadoApp>,
    manifiesto_json: Option<String>,
) -> ResultadoComando<InfoActualizacionDto> {
    let nucleo = estado.nucleo().await?;
    nucleo
        .comprobar_actualizacion(manifiesto_json)
        .await
        .map_err(Into::into)
}

/// Crea `RespaldoPrevio` (`SEC-09`) y prepara la actualización para reiniciar (`MOD-19`).
#[tauri::command]
pub async fn cmd_actualizacion_instalar(
    estado: State<'_, EstadoApp>,
) -> ResultadoComando<InfoActualizacionDto> {
    let nucleo = estado.nucleo().await?;
    nucleo.instalar_actualizacion().await.map_err(Into::into)
}

/// Completa `ReinicioTrasActualizar` aplicando la nueva versión (`MOD-19`).
#[tauri::command]
pub async fn cmd_actualizacion_reiniciar(
    estado: State<'_, EstadoApp>,
) -> ResultadoComando<InfoActualizacionDto> {
    let nucleo = estado.nucleo().await?;
    nucleo.reiniciar_tras_actualizar().await.map_err(Into::into)
}
