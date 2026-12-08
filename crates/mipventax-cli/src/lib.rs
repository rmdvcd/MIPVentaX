// RUST-11, TST-04, TST-13
//! Operaciones de desarrollo de `mipventax-cli` (`seed`, `dump`, `vectors`, `sync-sim`).
//!
//! **Advertencia:** este crate es exclusivamente para desarrollo y pruebas; queda excluido
//! de los empaquetados de Android, iOS y Desktop. Nunca imprime claves ni contraseñas (`SEC-07`).

#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]

use std::path::Path;

use mipventax_core::{
    AppResult, Clock, Cup, DispositivoId, EntidadId, FixedClock, Hex, Instante, MIPVentaXError,
    OperacionId, Rol,
};
use mipventax_crypto::{hash_sha256, ClavePublicaEd25519, NonceAead, ParametrosKdf, SalKdf};
use mipventax_data::{BaseDatos, ClaveBaseDatos};
use mipventax_domain::model::{EstadoComandoSync, Vinculacion};
use mipventax_ffi::{
    AbrirTurnoEntrada, ConfigCoreDto, CrearClienteEntrada, CrearInsumoEntrada,
    CrearProductoEntrada, CrearServicioEntrada, LineaVentaEntrada, MIPVentaXCore, MetodoPagoDto,
    ModoUsoDto, PerfilDto, RegistrarVentaEntrada, RolDto,
};
use mipventax_licencia::{
    crear_emisor_confiable, CodigoLicencia, DeviceId, LicenseValidator, TrustDirectory,
};
use mipventax_multilocal::{ContextoDispositivo, LocalManager};
use mipventax_respaldo::{exportar_determinista, OpcionesExportacion, PoliticaContrasena};
use serde::Serialize;
use serde_json::Value;

const EPOCH_SEED_MS: i64 = 1_796_572_800_000;

/// Resumen devuelto por `seed`.
#[derive(Debug, Clone, Serialize)]
pub struct ResumenSeed {
    /// Ruta de la base de datos poblada.
    pub ruta_bd: String,
    /// Locales creados (`Vedado`, `Playa`, `Centro Habana`).
    pub locales_creados: Vec<String>,
    /// Ventas de muestra registradas.
    pub ventas_creadas: usize,
    /// Total consolidado en centavos CUP.
    pub total_consolidado_centavos: i64,
}

/// Resumen devuelto por `dump` (sin secretos ni clave de cifrado).
#[derive(Debug, Clone, Serialize)]
pub struct ResumenDump {
    /// Versión del núcleo.
    pub version: String,
    /// Versión del esquema `SQLCipher`.
    pub version_esquema: u32,
    /// Cantidad de locales activos.
    pub locales_activos: usize,
    /// Ventas consolidadas totales en centavos CUP.
    pub ventas_total_centavos: i64,
    /// Turnos abiertos en todos los locales.
    pub turnos_abiertos: u64,
    /// Estado de licencia legible.
    pub licencia: Value,
    /// Nombres de los locales.
    pub nombres_locales: Vec<String>,
}

/// Resumen devuelto por `vectors`.
#[derive(Debug, Clone, Serialize)]
pub struct ResumenVectores {
    /// Archivos golden verificados byte a byte.
    pub archivos_verificados: Vec<String>,
    /// Cantidad de comprobaciones individuales ejecutadas.
    pub comprobaciones_ok: usize,
}

/// Resumen devuelto por `sync-sim` (simulación multi-local determinista previa a `FAS-10`).
#[derive(Debug, Clone, Serialize)]
pub struct ResumenSyncSim {
    /// Escenario ejecutado.
    pub escenario: String,
    /// Comandos nuevos aceptados en cola del principal.
    pub comandos_aceptados: usize,
    /// Reintentos duplicados deduplicados por huella `SHA-256`.
    pub duplicados_descartados: usize,
    /// Intentos cruzados entre locales rechazados con `MVX-LOC-004`.
    pub cruces_rechazados: usize,
    /// Total pendiente por local tras la reconexión.
    pub pendientes_por_local: Vec<(String, usize)>,
}

/// Crea y puebla una base `SQLCipher` de desarrollo con 3 locales cubanos realistas (`RUST-11`).
#[allow(clippy::too_many_lines)]
pub async fn ejecutar_seed(ruta_bd: &Path, clave_hex: &str) -> Result<ResumenSeed, String> {
    let ruta_str = ruta_bd.to_string_lossy().into_owned();
    let core = MIPVentaXCore::new(ConfigCoreDto {
        ruta_bd: Some(ruta_str.clone()),
        clave_bd_hex: clave_hex.trim().to_owned(),
        rol: RolDto::Principal,
        modo_uso: ModoUsoDto::Multiusuario,
        local_asignado_id: None,
        device_id: "cli-dev-principal-01".to_owned(),
        directorio_trust_json: None,
        epoch_ms_fijo: Some(EPOCH_SEED_MS),
    })
    .map_err(|e| e.to_string())?;

    let _ = core.iniciar_trial().await;

    core.guardar_perfil(PerfilDto {
        nombre: "Alejandro".to_owned(),
        apellidos: "Rodríguez".to_owned(),
        ci: Some("89031512345".to_owned()),
        telefono: Some("52001122".to_owned()),
        nombre_negocio: "MIPVentaX Demo Habana".to_owned(),
        logo_path: None,
        tarjeta_pago_id: None,
        telefono_pago_id: None,
        rol: RolDto::Principal,
        modo_uso: ModoUsoDto::Multiusuario,
    })
    .await
    .map_err(|e| e.to_string())?;

    let specs = [
        ("Vedado", "Calle 23 #412", "Ana", 12_000_i64, 15_000_i64),
        ("Playa", "5ta Ave #2004", "Luis", 14_500_i64, 20_000_i64),
        (
            "Centro Habana",
            "Galiano #118",
            "Marta",
            11_000_i64,
            12_000_i64,
        ),
    ];

    let mut nombres = Vec::new();
    let mut ventas_creadas = 0_usize;

    for (idx, (nombre, dir, vendedor, precio_cafe, stock)) in specs.iter().enumerate() {
        let loc = core
            .crear_local((*nombre).to_owned(), Some((*dir).to_owned()))
            .await
            .map_err(|e| e.to_string())?;
        nombres.push(loc.nombre.clone());

        let prod = core
            .crear_producto(CrearProductoEntrada {
                local_id: loc.id.clone(),
                categoria: "Bebidas".to_owned(),
                nombre: "Café Cubita".to_owned(),
                codigo_barras: Some("CAF-CUB-01".to_owned()),
                precio_costo_centavos: 5_000,
                precio_venta_centavos: *precio_cafe,
                cantidad_milesimas: *stock,
            })
            .await
            .map_err(|e| e.to_string())?
            .producto;

        let _ = core
            .crear_insumo(CrearInsumoEntrada {
                local_id: loc.id.clone(),
                nombre: "Azúcar refino".to_owned(),
                unidad: "kg".to_owned(),
                costo_centavos: 3_500,
                cantidad_milesimas: 10_000,
            })
            .await
            .map_err(|e| e.to_string())?;

        let _ = core
            .crear_servicio(CrearServicioEntrada {
                local_id: loc.id.clone(),
                nombre: "Mensajería local".to_owned(),
                precio_centavos: 15_000,
            })
            .await
            .map_err(|e| e.to_string())?;

        let ci = format!("9101011234{idx}");
        let cli = core
            .crear_cliente(CrearClienteEntrada {
                local_id: loc.id.clone(),
                nombre: format!("Cliente Fijo {nombre}"),
                ci,
                telefono: Some(format!("5311223{idx}")),
            })
            .await
            .map_err(|e| e.to_string())?;

        let turno = core
            .abrir_turno(AbrirTurnoEntrada {
                local_id: loc.id.clone(),
                abierto_por: (*vendedor).to_owned(),
                fondo_inicial_centavos: 50_000,
            })
            .await
            .map_err(|e| e.to_string())?;

        let metodo = if idx == 1 {
            MetodoPagoDto::Transferencia {
                numero_transaccion: "EZ-20261206-01".to_owned(),
                canal: Some("EnZona".to_owned()),
                telefono_origen: Some("53112231".to_owned()),
            }
        } else {
            MetodoPagoDto::Efectivo
        };
        let op_id = format!("00000000-0000-4000-8000-00000000000{}", idx + 1);
        let _ = core
            .registrar_venta(RegistrarVentaEntrada {
                operacion_id: op_id,
                local_id: loc.id.clone(),
                turno_id: turno.id,
                metodo_pago: metodo,
                lineas: vec![LineaVentaEntrada {
                    producto_id: prod.id,
                    cantidad_milesimas: 2_000,
                    precio_unitario_centavos: None,
                }],
                cliente_fijo_id: Some(cli.id),
                vendedor: (*vendedor).to_owned(),
            })
            .await
            .map_err(|e| e.to_string())?;
        ventas_creadas += 1;
    }

    let cons = core
        .consolidado(0, EPOCH_SEED_MS + 86_400_000, true)
        .await
        .map_err(|e| e.to_string())?;
    core.close().map_err(|e| e.to_string())?;

    Ok(ResumenSeed {
        ruta_bd: ruta_str,
        locales_creados: nombres,
        ventas_creadas,
        total_consolidado_centavos: cons.ventas_total_centavos,
    })
}

/// Inspecciona una base `SQLCipher` existente y genera un resumen JSON seguro (`RUST-11`).
pub async fn ejecutar_dump(ruta_bd: &Path, clave_hex: &str) -> Result<ResumenDump, String> {
    if !ruta_bd.exists() {
        return Err(format!(
            "No existe la base de datos: {}",
            ruta_bd.to_string_lossy()
        ));
    }
    let core = MIPVentaXCore::new(ConfigCoreDto {
        ruta_bd: Some(ruta_bd.to_string_lossy().into_owned()),
        clave_bd_hex: clave_hex.trim().to_owned(),
        rol: RolDto::Principal,
        modo_uso: ModoUsoDto::Multiusuario,
        local_asignado_id: None,
        device_id: "cli-dev-dump".to_owned(),
        directorio_trust_json: None,
        epoch_ms_fijo: Some(EPOCH_SEED_MS),
    })
    .map_err(|e| e.to_string())?;

    let info = core.info_nucleo().await.map_err(|e| e.to_string())?;
    let locales = core.listar_locales(true).await.map_err(|e| e.to_string())?;
    let cons = core
        .consolidado(0, 4_102_444_800_000, true)
        .await
        .map_err(|e| e.to_string())?;
    let lic = core.estado_licencia().await.map_err(|e| e.to_string())?;
    core.close().map_err(|e| e.to_string())?;

    Ok(ResumenDump {
        version: info.version,
        version_esquema: info.version_esquema,
        locales_activos: locales.len(),
        ventas_total_centavos: cons.ventas_total_centavos,
        turnos_abiertos: cons.turnos_abiertos,
        licencia: serde_json::to_value(lic).map_err(|e| e.to_string())?,
        nombres_locales: locales.into_iter().map(|l| l.nombre).collect(),
    })
}

/// Verifica los 4 archivos de vectores golden en `dir_golden` (`dinero`, `crypto`, `licencia`, `respaldo`).
#[allow(clippy::too_many_lines)]
pub fn ejecutar_vectors(dir_golden: &Path) -> Result<ResumenVectores, String> {
    let mut archivos = Vec::new();
    let mut ok = 0_usize;

    // 1. dinero.json
    let dinero_val = leer_json(&dir_golden.join("dinero.json"))?;
    if let Some(arr) = dinero_val["parsear_cup"].as_array() {
        for caso in arr {
            if let (Some(ent), Some(esp)) = (caso["entrada"].as_str(), caso["centavos"].as_i64()) {
                let got = Cup::parsear(ent).map_err(|e| e.to_string())?.centavos();
                if got != esp {
                    return Err(format!("dinero.json fallo para '{ent}': {got} != {esp}"));
                }
                ok += 1;
            }
        }
    }
    archivos.push("dinero.json".to_owned());

    // 2. crypto.json
    let crypto_val = leer_json(&dir_golden.join("crypto.json"))?;
    if let Some(arr) = crypto_val["sha256"].as_array() {
        for caso in arr {
            if let (Some(txt), Some(esp)) =
                (caso["entrada_utf8"].as_str(), caso["esperado_hex"].as_str())
            {
                let got = hash_sha256(txt.as_bytes()).a_hex();
                if got != esp {
                    return Err(format!("crypto.json SHA-256 fallo: {got} != {esp}"));
                }
                ok += 1;
            }
        }
    }
    archivos.push("crypto.json".to_owned());

    // 3. licencia.json (solo verificación Ed25519 con clave pública)
    let lic_val = leer_json(&dir_golden.join("licencia.json"))?;
    let emisor_id = lic_val["emisor_id"]
        .as_str()
        .ok_or("licencia.json: falta emisor_id")?;
    let pub_hex = lic_val["clave_publica_ed25519_hex"]
        .as_str()
        .ok_or("licencia.json: falta clave_publica_ed25519_hex")?;
    let dev_hex = lic_val["device_id_hex"]
        .as_str()
        .ok_or("licencia.json: falta device_id_hex")?;
    let gl1 = lic_val["licencia_mensual"]["codigo_gl1"]
        .as_str()
        .ok_or("licencia.json: falta licencia_mensual.codigo_gl1")?;
    let emitida_ms = lic_val["licencia_mensual"]["emitida_en_ms"]
        .as_i64()
        .ok_or("licencia.json: falta emitida_en_ms")?;
    let pub_bytes: [u8; 32] = Hex::decodificar_fijo(pub_hex).map_err(|e| e.to_string())?;
    let clave_pub = ClavePublicaEd25519::desde_bytes(pub_bytes).map_err(|e| e.to_string())?;
    let emitida = Instante::desde_epoch_ms(emitida_ms).map_err(|e| e.to_string())?;
    let emisor = crear_emisor_confiable(emisor_id, "Golden", clave_pub, emitida);
    let dir = TrustDirectory::con_emisores(vec![emisor]);
    let dev = DeviceId::parsear(dev_hex).map_err(|e| e.to_string())?;
    let cod = CodigoLicencia::decodificar(gl1).map_err(|e| e.to_string())?;
    let ahora = Instante::desde_epoch_ms(emitida_ms + 1_000).map_err(|e| e.to_string())?;
    let est = LicenseValidator::evaluar(&cod, &dev, &dir, ahora);
    if !matches!(est, mipventax_licencia::LicenseState::Active { .. }) {
        return Err(format!("licencia.json mensual no validó Active: {est:?}"));
    }
    ok += 1;
    archivos.push("licencia.json".to_owned());

    // 4. respaldo.json (prefijo canónico + longitud cifrada)
    let bkp_val = leer_json(&dir_golden.join("respaldo.json"))?;
    let sal = SalKdf::desde_slice(
        &Hex::decodificar(bkp_val["sal_hex"].as_str().ok_or("falta sal_hex")?)
            .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let nonce_bytes: [u8; 24] = Hex::decodificar_fijo(
        bkp_val["nonce_base_hex"]
            .as_str()
            .ok_or("falta nonce_base_hex")?,
    )
    .map_err(|e| e.to_string())?;
    let nonce = NonceAead::desde_bytes(nonce_bytes);
    let kdf = ParametrosKdf::nuevo(
        u32::try_from(bkp_val["kdf"]["memoria_kib"].as_u64().unwrap_or(19_456)).unwrap_or(19_456),
        u32::try_from(bkp_val["kdf"]["iteraciones"].as_u64().unwrap_or(2)).unwrap_or(2),
        u32::try_from(bkp_val["kdf"]["paralelismo"].as_u64().unwrap_or(1)).unwrap_or(1),
        usize::try_from(bkp_val["kdf"]["longitud_salida"].as_u64().unwrap_or(32)).unwrap_or(32),
    )
    .map_err(|e| e.to_string())?;
    let opciones = OpcionesExportacion {
        politica: PoliticaContrasena::con_contrasena(
            bkp_val["contrasena_test"]
                .as_str()
                .ok_or("falta contrasena_test")?,
        ),
        parametros_kdf: kdf,
        tamano_chunk: usize::try_from(bkp_val["tamano_chunk"].as_u64().unwrap_or(1024))
            .unwrap_or(1024),
        version_app: bkp_val["version_app"]
            .as_str()
            .ok_or("falta version_app")?
            .to_owned(),
        creado_en: Instante::desde_epoch_ms(
            bkp_val["creado_en_ms"]
                .as_i64()
                .ok_or("falta creado_en_ms")?,
        )
        .map_err(|e| e.to_string())?,
    };
    let plano = bkp_val["plano_utf8"]
        .as_str()
        .ok_or("falta plano_utf8")?
        .as_bytes();
    let (cifrado, _) = exportar_determinista(plano, &opciones, &sal, &nonce, None, |_| {})
        .map_err(|e| e.to_string())?;
    let pref_len =
        usize::try_from(bkp_val["prefijo_canonico_len"].as_u64().unwrap_or(0)).unwrap_or(0);
    let pref_esp = bkp_val["prefijo_canonico_hex"]
        .as_str()
        .ok_or("falta prefijo_canonico_hex")?;
    if Hex::codificar(&cifrado[..pref_len]) != pref_esp {
        return Err("respaldo.json: prefijo canónico no coincide byte a byte".to_owned());
    }
    let total_esp =
        usize::try_from(bkp_val["longitud_total_cifrada"].as_u64().unwrap_or(0)).unwrap_or(0);
    if cifrado.len() != total_esp {
        return Err(format!(
            "respaldo.json: longitud {} != {}",
            cifrado.len(),
            total_esp
        ));
    }
    ok += 1;
    archivos.push("respaldo.json".to_owned());

    Ok(ResumenVectores {
        archivos_verificados: archivos,
        comprobaciones_ok: ok,
    })
}

/// Simula sincronización multi-local (hotspot/`Wi-Fi`, reconexión con duplicados y ataque cruzado, `RUST-11`).
#[allow(clippy::too_many_lines, clippy::similar_names)]
pub fn ejecutar_sync_sim(escenario: &str) -> AppResult<ResumenSyncSim> {
    let reloj = FixedClock::desde_epoch_ms(EPOCH_SEED_MS)?;
    let t0 = reloj.ahora();
    let clave = ClaveBaseDatos::generar()?;
    let bd = BaseDatos::abrir_en_memoria_con_reloj(&clave, &reloj)?;
    let owner = LocalManager::nuevo(&bd, ContextoDispositivo::Principal);

    let loc_a = owner.crear_local("Vedado", Some("Calle 23"), &reloj)?;
    let loc_b = owner.crear_local("Playa", Some("5ta Ave"), &reloj)?;
    let sec_a = DispositivoId::nuevo();
    let sec_b = DispositivoId::nuevo();

    let id_a = mipventax_sync::IdentidadSync::generar()?;
    let id_b = mipventax_sync::IdentidadSync::generar()?;
    bd.sync().guardar_vinculacion(&Vinculacion::nueva(
        EntidadId::nuevo(),
        Rol::Secundaria,
        loc_a.id().clone(),
        sec_a.clone(),
        &id_a.clave_publica_hex(),
        t0,
    )?)?;
    bd.sync().guardar_vinculacion(&Vinculacion::nueva(
        EntidadId::nuevo(),
        Rol::Secundaria,
        loc_b.id().clone(),
        sec_b.clone(),
        &id_b.clave_publica_hex(),
        t0,
    )?)?;

    let mut backoff = mipventax_sync::ReintentoConexion::con_semilla(500, 10_000, 20, 7);
    let _ = backoff.siguiente_espera_ms();

    let mut aceptados = 0_usize;
    let mut duplicados = 0_usize;
    let mut cruces = 0_usize;

    let prod_v1 = mipventax_domain::model::Servicio::nuevo(
        EntidadId::parsear("srv-vedado-1")?,
        loc_a.id().clone(),
        "Entrega rápida",
        Cup::desde_centavos(2_500),
        true,
    )?;
    let prod_v2 = mipventax_domain::model::Servicio::nuevo(
        EntidadId::parsear("srv-vedado-2")?,
        loc_a.id().clone(),
        "Empaque regalo",
        Cup::desde_centavos(1_000),
        true,
    )?;
    let prod_p1 = mipventax_domain::model::Servicio::nuevo(
        EntidadId::parsear("srv-playa-1")?,
        loc_b.id().clone(),
        "Domicilio Playa",
        Cup::desde_centavos(3_000),
        true,
    )?;

    let op_v1 = OperacionId::parsear("op-sim-v1")?;
    let op_v2 = OperacionId::parsear("op-sim-v2")?;
    let op_p1 = OperacionId::parsear("op-sim-p1")?;
    let op_x = OperacionId::parsear("op-sim-cruce")?;

    let s_v1 = mipventax_sync::SobreComando::crear_y_firmar(
        &id_a,
        &op_v1,
        loc_a.id(),
        sec_a.as_str(),
        t0,
        mipventax_sync::TipoComandoPayload::UpsertServicio {
            servicio: prod_v1.clone(),
            base_hash_hex: None,
        },
    )?;
    let s_v2 = mipventax_sync::SobreComando::crear_y_firmar(
        &id_a,
        &op_v2,
        loc_a.id(),
        sec_a.as_str(),
        t0,
        mipventax_sync::TipoComandoPayload::UpsertServicio {
            servicio: prod_v2,
            base_hash_hex: None,
        },
    )?;
    let s_p1 = mipventax_sync::SobreComando::crear_y_firmar(
        &id_b,
        &op_p1,
        loc_b.id(),
        sec_b.as_str(),
        t0,
        mipventax_sync::TipoComandoPayload::UpsertServicio {
            servicio: prod_p1,
            base_hash_hex: None,
        },
    )?;
    let s_cruce = mipventax_sync::SobreComando::crear_y_firmar(
        &id_b,
        &op_x,
        loc_a.id(),
        sec_b.as_str(),
        t0,
        mipventax_sync::TipoComandoPayload::UpsertServicio {
            servicio: prod_v1,
            base_hash_hex: None,
        },
    )?;

    let bandeja = mipventax_sync::BandejaComandos::nueva(&bd);
    let ctx_prin = ContextoDispositivo::Principal;
    let sobres = [&s_v1, &s_v1, &s_v2, &s_p1, &s_p1, &s_cruce];
    for sobre in sobres {
        sobre.verificar_firma(None)?;
        match bandeja.encolar_sobre(sobre, Some(&ctx_prin)) {
            Ok((_, true)) => aceptados += 1,
            Ok((_, false)) => duplicados += 1,
            Err(MIPVentaXError::LocalNoAsignado) => cruces += 1,
            Err(e) => return Err(e),
        }
    }
    backoff.registrar_exito();

    let pend_a = bd
        .sync()
        .listar_comandos_por_estado(loc_a.id(), EstadoComandoSync::Pendiente)?
        .len();
    let pend_b = bd
        .sync()
        .listar_comandos_por_estado(loc_b.id(), EstadoComandoSync::Pendiente)?
        .len();

    Ok(ResumenSyncSim {
        escenario: escenario.to_owned(),
        comandos_aceptados: aceptados,
        duplicados_descartados: duplicados,
        cruces_rechazados: cruces,
        pendientes_por_local: vec![("Vedado".to_owned(), pend_a), ("Playa".to_owned(), pend_b)],
    })
}

fn leer_json(ruta: &Path) -> Result<Value, String> {
    let raw = std::fs::read_to_string(ruta)
        .map_err(|e| format!("No se pudo leer {}: {e}", ruta.to_string_lossy()))?;
    serde_json::from_str(&raw)
        .map_err(|e| format!("JSON inválido en {}: {e}", ruta.to_string_lossy()))
}
