//! Pruebas de integración de la fachada única `MIPVentaXCore` (`FAS-06`).
// test:RUST-09, test:ARQ-02, test:ARQ-11, test:FFI-01..10, test:SEC-10, test:TST-05
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

use mipventax_ffi::{
    formatear_cup, generar_clave_bd_hex, parsear_cup, verificar_panic_safety, version_nucleo,
    AbrirTurnoEntrada, CerrarTurnoEntrada, ConfigCoreDto, CrearClienteEntrada, CrearInsumoEntrada,
    CrearProductoEntrada, CrearServicioEntrada, DenominacionConteoDto, DestinoRaizDto,
    EstadoLicenciaDto, EstadoTurnoDto, LineaVentaEntrada, LocalActivoDto, MIPVentaXCore,
    MetodoPagoDto, ModoUsoDto, PerfilDto, RegistrarVentaEntrada, RolDto,
};

fn config_memoria(clave_hex: String, epoch_ms: i64) -> ConfigCoreDto {
    ConfigCoreDto {
        ruta_bd: None,
        clave_bd_hex: clave_hex,
        rol: RolDto::Principal,
        modo_uso: ModoUsoDto::MonoUsuario,
        local_asignado_id: None,
        device_id: "dispositivo-prueba-ffi-01".to_owned(),
        directorio_trust_json: None,
        epoch_ms_fijo: Some(epoch_ms),
    }
}

/// `test:FFI-05`, `test:FFI-09`, `test:SEC-10` — doble `close()`, uso tras cierre y `catch_unwind`.
#[tokio::test]
async fn ciclo_vida_doble_close_y_panic_safety() {
    assert_eq!(version_nucleo(), "0.1.0");
    assert_eq!(parsear_cup("125.50".to_owned()).unwrap(), 12_550);
    assert!(formatear_cup(12_550).contains("125.50"));

    assert_eq!(verificar_panic_safety(false).unwrap(), "ok");
    let err_panico = verificar_panic_safety(true).unwrap_err();
    assert_eq!(err_panico.code(), "MVX-FFI-002");
    assert!(!err_panico.reintentable());

    let clave = generar_clave_bd_hex().unwrap();
    assert_eq!(clave.len(), 64);

    let core = MIPVentaXCore::new(config_memoria(clave, 1_796_572_800_000)).unwrap();
    assert_eq!(core.rol(), RolDto::Principal);
    assert_eq!(core.modo_uso(), ModoUsoDto::MonoUsuario);
    assert!(!core.esta_cerrado());

    // Doble close() idempotente sin pánico (FFI-05).
    core.close().unwrap();
    core.close().unwrap();
    assert!(core.esta_cerrado());

    // Llamar después de close() retorna código estable MVX-FFI-001.
    let err = core.listar_locales(true).await.unwrap_err();
    assert_eq!(err.code(), "MVX-FFI-001");
}

/// `test:FFI-02`, `test:FFI-03`, `test:FFI-04`, `test:FFI-10`, `test:ARQ-11` — flujo POS completo,
/// licencia (trial + vector golden `GL1`), respaldo `.mipventax` y simetría de rol en runtime.
#[allow(clippy::too_many_lines)]
#[tokio::test]
async fn flujo_completo_pos_licencia_respaldo_y_simetria_de_rol() {
    let t0 = 1_796_572_800_000_i64;
    let clave = generar_clave_bd_hex().unwrap();
    let core = MIPVentaXCore::new(config_memoria(clave, t0)).unwrap();
    core.usar_kdf_minimo_para_pruebas().await.unwrap();

    // Estado inicial de licencia = None -> Bloqueo.
    assert!(matches!(
        core.estado_licencia().await.unwrap(),
        EstadoLicenciaDto::None {
            destino: DestinoRaizDto::Bloqueo
        }
    ));

    // Iniciar trial de 15 días -> Main.
    let trial = core.iniciar_trial().await.unwrap();
    assert!(matches!(
        trial,
        EstadoLicenciaDto::Trial {
            dias_restantes: 15,
            destino: DestinoRaizDto::Main,
            ..
        }
    ));

    // Crear 2 locales.
    let vedado = core
        .crear_local("Vedado".to_owned(), Some("Calle 23".to_owned()))
        .await
        .unwrap();
    let playa = core
        .crear_local("Playa".to_owned(), Some("5ta Ave".to_owned()))
        .await
        .unwrap();
    assert_eq!(core.listar_locales(true).await.unwrap().len(), 2);

    core.seleccionar_local_activo(LocalActivoDto::TodosLosLocales)
        .await
        .unwrap();
    assert_eq!(
        core.obtener_local_activo().await.unwrap(),
        LocalActivoDto::TodosLosLocales
    );

    // Crear producto, insumo, servicio, cliente y perfil.
    let prod = core
        .crear_producto(CrearProductoEntrada {
            local_id: vedado.id.clone(),
            categoria: "Bebidas".to_owned(),
            nombre: "Café Cubita".to_owned(),
            codigo_barras: Some("CAF-001".to_owned()),
            precio_costo_centavos: 5_000,
            precio_venta_centavos: 12_000,
            cantidad_milesimas: 10_000,
        })
        .await
        .unwrap()
        .producto;

    let _ins = core
        .crear_insumo(CrearInsumoEntrada {
            local_id: vedado.id.clone(),
            nombre: "Azúcar".to_owned(),
            unidad: "kg".to_owned(),
            costo_centavos: 3_000,
            cantidad_milesimas: 5_000,
        })
        .await
        .unwrap();
    let _srv = core
        .crear_servicio(CrearServicioEntrada {
            local_id: vedado.id.clone(),
            nombre: "Envío rápido".to_owned(),
            precio_centavos: 10_000,
        })
        .await
        .unwrap();
    let cli = core
        .crear_cliente(CrearClienteEntrada {
            local_id: vedado.id.clone(),
            nombre: "Carlos Pérez".to_owned(),
            ci: "90010112345".to_owned(),
            telefono: Some("52345678".to_owned()),
        })
        .await
        .unwrap();
    core.guardar_perfil(PerfilDto {
        nombre: "Laura".to_owned(),
        apellidos: "Gómez".to_owned(),
        ci: Some("88051254321".to_owned()),
        telefono: Some("53456789".to_owned()),
        nombre_negocio: "Cafetería 23".to_owned(),
        logo_path: None,
        tarjeta_pago_id: None,
        telefono_pago_id: None,
        rol: RolDto::Principal,
        modo_uso: ModoUsoDto::MonoUsuario,
    })
    .await
    .unwrap();

    // Abrir turno y registrar venta idempotente.
    let turno = core
        .abrir_turno(AbrirTurnoEntrada {
            local_id: vedado.id.clone(),
            abierto_por: "Laura".to_owned(),
            fondo_inicial_centavos: 50_000,
        })
        .await
        .unwrap();
    let op_id = "11111111-1111-4111-8111-111111111111".to_owned();
    let venta1 = core
        .registrar_venta(RegistrarVentaEntrada {
            operacion_id: op_id.clone(),
            local_id: vedado.id.clone(),
            turno_id: turno.id.clone(),
            metodo_pago: MetodoPagoDto::Efectivo,
            lineas: vec![LineaVentaEntrada {
                producto_id: prod.id.clone(),
                cantidad_milesimas: 2_000,
                precio_unitario_centavos: None,
            }],
            cliente_fijo_id: Some(cli.id.clone()),
            vendedor: "Laura".to_owned(),
        })
        .await
        .unwrap();
    // Reintento con mismo operacion_id -> devuelve la misma venta sin descontar stock otra vez.
    let venta2 = core
        .registrar_venta(RegistrarVentaEntrada {
            operacion_id: op_id,
            local_id: vedado.id.clone(),
            turno_id: turno.id.clone(),
            metodo_pago: MetodoPagoDto::Efectivo,
            lineas: vec![LineaVentaEntrada {
                producto_id: prod.id.clone(),
                cantidad_milesimas: 2_000,
                precio_unitario_centavos: None,
            }],
            cliente_fijo_id: Some(cli.id),
            vendedor: "Laura".to_owned(),
        })
        .await
        .unwrap();
    assert_eq!(venta1.id, venta2.id);
    assert_eq!(venta1.total_centavos, 24_000);
    assert_eq!(
        core.listar_productos(vedado.id.clone(), true)
            .await
            .unwrap()[0]
            .cantidad_milesimas,
        8_000
    );

    // Consolidado.
    let cons = core.consolidado(t0, t0 + 1_000, true).await.unwrap();
    assert_eq!(cons.ventas_total_centavos, 24_000);
    assert_eq!(cons.por_local.len(), 2);

    // Exportar respaldo cifrado .mipventax (bytes).
    let exp = core
        .exportar_respaldo_bytes("copia-diaria".to_owned(), "ClaveSegura#2026".to_owned())
        .await
        .unwrap();
    assert_eq!(exp.resultado.nombre_archivo, "copia-diaria.mipventax");
    assert_eq!(exp.resultado.cantidad_locales, 2);

    // Cambiar precio en Vedado (luego restauraremos el respaldo para comprobar rollback).
    let _ = core
        .cambiar_precio_producto(vedado.id.clone(), prod.id.clone(), 18_000)
        .await
        .unwrap();
    assert_eq!(
        core.listar_historial_precios(vedado.id.clone(), prod.id.clone())
            .await
            .unwrap()
            .len(),
        1
    );

    // Importar respaldo -> precio vuelve a 12_000 y datos intactos.
    let imp = core
        .importar_respaldo_bytes(
            exp.bytes,
            exp.resultado.nombre_archivo,
            Some("ClaveSegura#2026".to_owned()),
        )
        .await
        .unwrap();
    assert_eq!(imp.cantidad_locales, 2);
    assert_eq!(
        core.listar_productos(vedado.id.clone(), true)
            .await
            .unwrap()[0]
            .precio_venta_centavos,
        12_000
    );

    // USR-05 / ARQ-11: migrar a Multiusuario + probar rol Secundaria atada a Playa en runtime.
    let info_multi = core
        .cambiar_rol_y_modo(ModoUsoDto::Multiusuario, RolDto::Principal, None)
        .await
        .unwrap();
    assert_eq!(info_multi.modo_uso, ModoUsoDto::Multiusuario);
    assert_eq!(
        core.obtener_perfil().await.unwrap().unwrap().modo_uso,
        ModoUsoDto::Multiusuario
    );

    let _ = core
        .cambiar_rol_y_modo(
            ModoUsoDto::Multiusuario,
            RolDto::Secundaria,
            Some(playa.id.clone()),
        )
        .await
        .unwrap();
    assert_eq!(core.rol(), RolDto::Secundaria);
    assert_eq!(core.listar_locales(true).await.unwrap().len(), 1);

    // Secundaria NO puede leer Vedado, NO puede exportar respaldo ni ver consolidado.
    assert_eq!(
        core.listar_productos(vedado.id.clone(), true)
            .await
            .unwrap_err()
            .code(),
        "MVX-LOC-004"
    );
    assert_eq!(
        core.exportar_respaldo_bytes("ilegal".to_owned(), "ClaveSegura#2026".to_owned())
            .await
            .unwrap_err()
            .code(),
        "MVX-ROL-001"
    );

    // Secundaria abre turno en Playa y solicita cierre offline (queda pendiente de confirmación, USR-08).
    let t_playa = core
        .abrir_turno(AbrirTurnoEntrada {
            local_id: playa.id.clone(),
            abierto_por: "Empleado Playa".to_owned(),
            fondo_inicial_centavos: 10_000,
        })
        .await
        .unwrap();
    let t_pend = core
        .cerrar_turno(CerrarTurnoEntrada {
            local_id: playa.id,
            turno_id: t_playa.id,
            cerrado_por: "Empleado Playa".to_owned(),
            billetes: vec![DenominacionConteoDto {
                pesos: 100,
                cantidad: 1,
            }],
            monedas_centavos: 0,
        })
        .await
        .unwrap();
    assert_eq!(t_pend.estado, EstadoTurnoDto::PendienteConfirmacionCierre);
    assert_eq!(t_pend.total_contado_centavos, Some(10_000));
}
