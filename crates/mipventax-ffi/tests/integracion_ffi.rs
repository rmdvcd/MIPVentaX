//! Pruebas de integración de la fachada única `MIPVentaXCore` (`FAS-06`).
// test:RUST-09, test:ARQ-02, test:ARQ-11, test:FFI-01..10, test:SEC-10, test:TST-05
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

use mipventax_ffi::{
    formatear_cup, generar_clave_bd_hex, parsear_cup, verificar_panic_safety, version_nucleo,
    AbrirTurnoEntrada, CerrarTurnoEntrada, ConfigCoreDto, CrearClienteEntrada, CrearInsumoEntrada,
    CrearProductoEntrada, CrearServicioEntrada, DenominacionConteoDto, DestinoRaizDto,
    EstadoLicenciaDto, EstadoTurnoDto, LineaVentaEntrada, LocalActivoDto, MIPVentaXCore,
    MetodoPagoDto, ModoUsoDto, PerfilDto, RegistrarVentaEntrada, RevincularEntrada, RolDto,
    VincularSecundariaEntrada,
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

    // ARQ-12: una vez persistido el rol, cambiar_rol_y_modo rechaza cambiar de rol sin re-vinculación.
    assert_eq!(
        core.cambiar_rol_y_modo(
            ModoUsoDto::Multiusuario,
            RolDto::Secundaria,
            Some(playa.id.clone()),
        )
        .await
        .unwrap_err()
        .code(),
        "MVX-ROL-002"
    );

    let _ = core
        .revincular_dispositivo(RevincularEntrada {
            nuevo_modo: ModoUsoDto::Multiusuario,
            nuevo_rol: RolDto::Secundaria,
            local_asignado_id: Some(playa.id.clone()),
            nombre_local_inicial: None,
            confirmar_cambio_rol: true,
        })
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

/// `test:TST-15`, `test:ARQ-11`, `test:ARQ-12`, `test:ARQ-13`, `test:USR-01..07`, `test:RISK-06` —
/// verifica:
/// 1. Combinación inválida `MonoUsuario + Secundaria` rechazada (`MVX-ROL-005`).
/// 2. Migración `MonoUsuario -> Multiusuario` (`USR-05`, `RISK-06`) preservando 100 % de los datos
///    tras cerrar y reabrir la base cifrada `SQLCipher`.
/// 3. Gestión de empleados/vinculaciones (`USR-06` asignar y reasignar local, `USR-07` revocar).
/// 4. Persistencia de rol y local asignado tras reinicio + exigencia de re-vinculación explícita
///    para cambiar rol (`ARQ-12`, `MVX-ROL-002`).
/// 5. Matriz de permisos `Principal` vs `Secundaria` (`USR-03`, `USR-04`, `BKP-11`, `LOC-04`, `LOC-05`).
/// 6. Bloqueo efectivo `"acceso revocado"` (`MVX-ROL-003`) persistido tras reinicio y recuperación
///    mediante `revincular_dispositivo` (`USR-07`, `ARQ-12`).
#[allow(clippy::similar_names)]
#[tokio::test]
async fn tst_15_roles_persistencia_migracion_y_revocacion() {
    let dir = tempfile::tempdir().unwrap();
    let ruta_bd = dir.path().join("mipventax_fas10.db");
    let ruta_str = ruta_bd.to_string_lossy().into_owned();
    let clave = generar_clave_bd_hex().unwrap();
    let t0 = 1_796_659_200_000_i64;

    // 1. MonoUsuario + Secundaria prohibido en constructor.
    let err_cfg = MIPVentaXCore::new(ConfigCoreDto {
        ruta_bd: None,
        clave_bd_hex: clave.clone(),
        rol: RolDto::Secundaria,
        modo_uso: ModoUsoDto::MonoUsuario,
        local_asignado_id: Some("11111111-1111-4111-8111-111111111111".to_owned()),
        device_id: "dev-invalido".to_owned(),
        directorio_trust_json: None,
        epoch_ms_fijo: Some(t0),
    })
    .err()
    .unwrap();
    assert_eq!(err_cfg.code(), "MVX-ROL-005");

    // 2. Arrancar negocio MonoUsuario + Principal y poblar datos reales (RISK-06).
    let abrir_principal = |cl: String, rt: String| {
        MIPVentaXCore::new(ConfigCoreDto {
            ruta_bd: Some(rt),
            clave_bd_hex: cl,
            rol: RolDto::Principal,
            modo_uso: ModoUsoDto::MonoUsuario,
            local_asignado_id: None,
            device_id: "dueno-pc-01".to_owned(),
            directorio_trust_json: None,
            epoch_ms_fijo: Some(t0),
        })
        .unwrap()
    };

    let (loc_a_id, loc_b_id, prod_a_id, prod_b_id, venta_id) = {
        let core = abrir_principal(clave.clone(), ruta_str.clone());
        let info0 = core.info_nucleo().await.unwrap();
        assert!(!info0.rol_persistido);
        assert!(!info0.acceso_revocado);

        // No se puede vincular secundaria en modo MonoUsuario (MVX-ROL-004).
        let loc_a = core
            .crear_local("Cafetería Vedado".to_owned(), Some("Calle 23".to_owned()))
            .await
            .unwrap();
        let loc_b = core
            .crear_local("Punto Playa".to_owned(), Some("5ta Ave".to_owned()))
            .await
            .unwrap();
        assert_eq!(
            core.vincular_secundaria(VincularSecundariaEntrada {
                nombre_empleado: "Ana".to_owned(),
                local_id: loc_a.id.clone(),
                dispositivo_id: "emp-ana-01".to_owned(),
                clave_publica_hex: None,
            })
            .await
            .unwrap_err()
            .code(),
            "MVX-ROL-004"
        );

        let _ = core.iniciar_trial().await.unwrap();
        core.guardar_perfil(PerfilDto {
            nombre: "Ernesto".to_owned(),
            apellidos: "Díaz".to_owned(),
            ci: Some("89020212345".to_owned()),
            telefono: Some("+5352001122".to_owned()),
            nombre_negocio: "Grupo Habana".to_owned(),
            logo_path: None,
            tarjeta_pago_id: None,
            telefono_pago_id: None,
            rol: RolDto::Principal,
            modo_uso: ModoUsoDto::MonoUsuario,
        })
        .await
        .unwrap();

        let prod_a = core
            .crear_producto(CrearProductoEntrada {
                local_id: loc_a.id.clone(),
                categoria: "Bebidas".to_owned(),
                nombre: "Expreso".to_owned(),
                codigo_barras: Some("EXP-01".to_owned()),
                precio_costo_centavos: 4_000,
                precio_venta_centavos: 10_000,
                cantidad_milesimas: 20_000,
            })
            .await
            .unwrap()
            .producto;
        let prod_b = core
            .crear_producto(CrearProductoEntrada {
                local_id: loc_b.id.clone(),
                categoria: "Dulces".to_owned(),
                nombre: "Flan".to_owned(),
                codigo_barras: None,
                precio_costo_centavos: 6_000,
                precio_venta_centavos: 15_000,
                cantidad_milesimas: 12_000,
            })
            .await
            .unwrap()
            .producto;
        let _ = core
            .crear_insumo(CrearInsumoEntrada {
                local_id: loc_a.id.clone(),
                nombre: "Café molido".to_owned(),
                unidad: "kg".to_owned(),
                costo_centavos: 80_000,
                cantidad_milesimas: 3_000,
            })
            .await
            .unwrap();
        let _ = core
            .crear_servicio(CrearServicioEntrada {
                local_id: loc_a.id.clone(),
                nombre: "Mensajería".to_owned(),
                precio_centavos: 25_000,
            })
            .await
            .unwrap();
        let _ = core
            .crear_cliente(CrearClienteEntrada {
                local_id: loc_a.id.clone(),
                nombre: "Marta Ruiz".to_owned(),
                ci: "91030354321".to_owned(),
                telefono: Some("+5353112233".to_owned()),
            })
            .await
            .unwrap();
        let turno = core
            .abrir_turno(AbrirTurnoEntrada {
                local_id: loc_a.id.clone(),
                abierto_por: "Ernesto".to_owned(),
                fondo_inicial_centavos: 100_000,
            })
            .await
            .unwrap();
        let venta = core
            .registrar_venta(RegistrarVentaEntrada {
                operacion_id: "22222222-2222-4222-8222-222222222222".to_owned(),
                local_id: loc_a.id.clone(),
                turno_id: turno.id.clone(),
                metodo_pago: MetodoPagoDto::Efectivo,
                lineas: vec![LineaVentaEntrada {
                    producto_id: prod_a.id.clone(),
                    cantidad_milesimas: 3_000,
                    precio_unitario_centavos: None,
                }],
                cliente_fijo_id: None,
                vendedor: "Ernesto".to_owned(),
            })
            .await
            .unwrap();

        // USR-05: migrar MonoUsuario -> Multiusuario (idempotente).
        let info_m = core.migrar_a_multiusuario().await.unwrap();
        assert_eq!(info_m.modo_uso, ModoUsoDto::Multiusuario);
        assert_eq!(info_m.rol, RolDto::Principal);
        assert!(info_m.rol_persistido);
        let info_m2 = core.migrar_a_multiusuario().await.unwrap();
        assert_eq!(info_m2.modo_uso, ModoUsoDto::Multiusuario);

        core.close().unwrap();
        (loc_a.id, loc_b.id, prod_a.id, prod_b.id, venta.id)
    };

    // 3. Reabrir BD (pasando MonoUsuario por defecto) -> debe restaurar Multiusuario + 100 % datos (RISK-06).
    {
        let core = abrir_principal(clave.clone(), ruta_str.clone());
        assert_eq!(core.modo_uso(), ModoUsoDto::Multiusuario);
        assert_eq!(core.rol(), RolDto::Principal);
        let info = core.info_nucleo().await.unwrap();
        assert!(info.rol_persistido);
        assert_eq!(core.listar_locales(true).await.unwrap().len(), 2);
        let prods_a = core.listar_productos(loc_a_id.clone(), true).await.unwrap();
        assert_eq!(prods_a.len(), 1);
        assert_eq!(prods_a[0].id, prod_a_id);
        assert_eq!(prods_a[0].cantidad_milesimas, 17_000);
        let insumos_a = core.listar_insumos(loc_a_id.clone(), true).await.unwrap();
        assert_eq!(insumos_a.len(), 1);
        let servs_a = core.listar_servicios(loc_a_id.clone(), true).await.unwrap();
        assert_eq!(servs_a.len(), 1);
        assert_eq!(
            core.listar_clientes(loc_a_id.clone(), true)
                .await
                .unwrap()
                .len(),
            1
        );
        let ventas = core
            .listar_ventas_rango(loc_a_id.clone(), t0 - 1_000, t0 + 1_000)
            .await
            .unwrap();
        assert_eq!(ventas.len(), 1);
        assert_eq!(ventas[0].id, venta_id);
        assert_eq!(ventas[0].total_centavos, 30_000);
        assert_eq!(
            core.obtener_perfil().await.unwrap().unwrap().modo_uso,
            ModoUsoDto::Multiusuario
        );

        // USR-06: vincular secundaria y reasignar local.
        let v1 = core
            .vincular_secundaria(VincularSecundariaEntrada {
                nombre_empleado: "Ana López".to_owned(),
                local_id: loc_a_id.clone(),
                dispositivo_id: "emp-ana-01".to_owned(),
                clave_publica_hex: None,
            })
            .await
            .unwrap();
        assert!(v1.activa);
        assert_eq!(v1.nombre_empleado, "Ana López");
        assert_eq!(v1.local_id, loc_a_id);
        assert_eq!(v1.clave_publica_hex.len(), 64);

        // Con secundaria activa no se puede regresar silenciosamente a MonoUsuario.
        assert_eq!(
            core.cambiar_rol_y_modo(ModoUsoDto::MonoUsuario, RolDto::Principal, None)
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-002"
        );

        let v1_mov = core
            .reasignar_local_secundaria("emp-ana-01".to_owned(), loc_b_id.clone())
            .await
            .unwrap();
        assert_eq!(v1_mov.local_id, loc_b_id);
        assert_eq!(v1_mov.local_nombre, "Punto Playa");
        assert_eq!(
            core.listar_vinculaciones(Some(loc_b_id.clone()), true)
                .await
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            core.listar_vinculaciones(Some(loc_a_id.clone()), true)
                .await
                .unwrap()
                .len(),
            0
        );

        // USR-07: revocar secundaria -> queda inactiva y no admite reasignación.
        let v1_rev = core
            .revocar_secundaria(loc_b_id.clone(), "emp-ana-01".to_owned())
            .await
            .unwrap();
        assert!(!v1_rev.activa);
        assert!(v1_rev.revocada_en_ms.is_some());
        assert_eq!(
            core.listar_vinculaciones(None, true).await.unwrap().len(),
            0
        );
        assert_eq!(
            core.listar_vinculaciones(None, false).await.unwrap().len(),
            1
        );
        assert_eq!(
            core.reasignar_local_secundaria("emp-ana-01".to_owned(), loc_a_id.clone())
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-003"
        );

        // Principal no puede auto-revocarse localmente.
        assert_eq!(
            core.aplicar_revocacion_local(None)
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-001"
        );

        // ARQ-12: re-vincular sin confirmación explícita falla con MVX-ROL-002.
        assert_eq!(
            core.revincular_dispositivo(RevincularEntrada {
                nuevo_modo: ModoUsoDto::Multiusuario,
                nuevo_rol: RolDto::Secundaria,
                local_asignado_id: Some(loc_b_id.clone()),
                nombre_local_inicial: None,
                confirmar_cambio_rol: false,
            })
            .await
            .unwrap_err()
            .code(),
            "MVX-ROL-002"
        );

        // Re-vincular con confirmación explícita a Secundaria atada a loc_b.
        let info_sec = core
            .revincular_dispositivo(RevincularEntrada {
                nuevo_modo: ModoUsoDto::Multiusuario,
                nuevo_rol: RolDto::Secundaria,
                local_asignado_id: Some(loc_b_id.clone()),
                nombre_local_inicial: None,
                confirmar_cambio_rol: true,
            })
            .await
            .unwrap();
        assert_eq!(info_sec.rol, RolDto::Secundaria);
        let asig_sec = info_sec.local_asignado_id.as_deref();
        assert_eq!(asig_sec, Some(loc_b_id.as_str()));
        core.close().unwrap();
    }

    // 4. Reabrir BD con config Principal por defecto -> DEBE restaurar Secundaria en loc_b (ARQ-12).
    {
        let core = abrir_principal(clave.clone(), ruta_str.clone());
        assert_eq!(core.rol(), RolDto::Secundaria);
        assert_eq!(core.modo_uso(), ModoUsoDto::Multiusuario);
        let info = core.info_nucleo().await.unwrap();
        let asig = info.local_asignado_id.as_deref();
        assert_eq!(asig, Some(loc_b_id.as_str()));

        // Matriz estricta de permisos de Secundaria (USR-04, BKP-11, LOC-04, LOC-05).
        assert_eq!(
            core.crear_local("Ilegal".to_owned(), None)
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-001"
        );
        assert_eq!(
            core.editar_local(loc_b_id.clone(), "Hack".to_owned(), None)
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-001"
        );
        assert_eq!(
            core.desactivar_local(loc_b_id.clone())
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-001"
        );
        assert_eq!(
            core.seleccionar_local_activo(LocalActivoDto::TodosLosLocales)
                .await
                .unwrap_err()
                .code(),
            "MVX-LOC-004"
        );
        assert_eq!(
            core.consolidado(t0 - 1_000, t0 + 1_000, true)
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-001"
        );
        assert_eq!(
            core.cambiar_precio_producto(loc_b_id.clone(), prod_b_id.clone(), 9_000)
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-001"
        );
        let err_trial = core.iniciar_trial().await.unwrap_err();
        assert_eq!(err_trial.code(), "MVX-ROL-001");
        assert_eq!(
            core.activar_licencia("GL1-INVALIDA".to_owned())
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-001"
        );
        assert_eq!(
            core.exportar_respaldo_bytes("x".to_owned(), "Clave#2026".to_owned())
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-001"
        );
        assert_eq!(
            core.importar_respaldo_bytes(vec![1, 2, 3], "x.mipventax".to_owned(), None)
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-001"
        );
        assert_eq!(
            core.listar_vinculaciones(None, false)
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-001"
        );
        assert_eq!(
            core.vincular_secundaria(VincularSecundariaEntrada {
                nombre_empleado: "Otro".to_owned(),
                local_id: loc_b_id.clone(),
                dispositivo_id: "emp-x".to_owned(),
                clave_publica_hex: None,
            })
            .await
            .unwrap_err()
            .code(),
            "MVX-ROL-001"
        );
        assert_eq!(
            core.revocar_secundaria(loc_b_id.clone(), "emp-ana-01".to_owned())
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-001"
        );
        assert_eq!(
            core.migrar_a_multiusuario().await.unwrap_err().code(),
            "MVX-ROL-001"
        );
        assert_eq!(
            core.listar_productos(loc_a_id.clone(), true)
                .await
                .unwrap_err()
                .code(),
            "MVX-LOC-004"
        );
        // Secundaria no puede cambiar de rol ni de local con cambiar_rol_y_modo.
        assert_eq!(
            core.cambiar_rol_y_modo(ModoUsoDto::Multiusuario, RolDto::Principal, None)
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-002"
        );
        assert_eq!(
            core.cambiar_rol_y_modo(
                ModoUsoDto::Multiusuario,
                RolDto::Secundaria,
                Some(loc_a_id.clone()),
            )
            .await
            .unwrap_err()
            .code(),
            "MVX-ROL-002"
        );

        // Secundaria SÍ opera libremente en su local asignado (loc_b).
        assert_eq!(core.listar_locales(true).await.unwrap().len(), 1);
        assert_eq!(
            core.listar_productos(loc_b_id.clone(), true)
                .await
                .unwrap()
                .len(),
            1
        );
        let turno_b = core
            .abrir_turno(AbrirTurnoEntrada {
                local_id: loc_b_id.clone(),
                abierto_por: "Ana".to_owned(),
                fondo_inicial_centavos: 5_000,
            })
            .await
            .unwrap();
        let _venta_b = core
            .registrar_venta(RegistrarVentaEntrada {
                operacion_id: "33333333-3333-4333-8333-333333333333".to_owned(),
                local_id: loc_b_id.clone(),
                turno_id: turno_b.id,
                metodo_pago: MetodoPagoDto::Efectivo,
                lineas: vec![LineaVentaEntrada {
                    producto_id: prod_b_id,
                    cantidad_milesimas: 1_000,
                    precio_unitario_centavos: None,
                }],
                cliente_fijo_id: None,
                vendedor: "Ana".to_owned(),
            })
            .await
            .unwrap();

        // 5. USR-07: aplicar revocación local -> bloquea operaciones con MVX-ROL-003.
        let info_rev = core
            .aplicar_revocacion_local(Some("Fin de contrato".to_owned()))
            .await
            .unwrap();
        assert!(info_rev.acceso_revocado);
        assert!(info_rev.acceso_revocado_en_ms.is_some());
        core.close().unwrap();
    }

    // 6. Reabrir tras revocación -> el bloqueo persiste y solo permite re-vincular.
    {
        let core = abrir_principal(clave, ruta_str);
        assert!(core.info_nucleo().await.unwrap().acceso_revocado);
        assert_eq!(
            core.listar_productos(loc_b_id.clone(), true)
                .await
                .unwrap_err()
                .code(),
            "MVX-ROL-003"
        );
        assert_eq!(
            core.abrir_turno(AbrirTurnoEntrada {
                local_id: loc_b_id.clone(),
                abierto_por: "Ana".to_owned(),
                fondo_inicial_centavos: 1_000,
            })
            .await
            .unwrap_err()
            .code(),
            "MVX-ROL-003"
        );

        // Re-vincular limpia el bloqueo de revocación y devuelve acceso operativo.
        let info_ok = core
            .revincular_dispositivo(RevincularEntrada {
                nuevo_modo: ModoUsoDto::Multiusuario,
                nuevo_rol: RolDto::Secundaria,
                local_asignado_id: Some(loc_b_id.clone()),
                nombre_local_inicial: None,
                confirmar_cambio_rol: true,
            })
            .await
            .unwrap();
        assert!(!info_ok.acceso_revocado);
        let prods_b = core.listar_productos(loc_b_id, true).await.unwrap();
        assert_eq!(prods_b.len(), 1);
    }
}

/// `test:UI-08`, `test:ARQ-12` — onboarding de secundaria en base limpia con local provisional.
#[tokio::test]
async fn onboarding_secundaria_en_base_limpia_crea_local_asignado() {
    let clave = generar_clave_bd_hex().unwrap();
    let core = MIPVentaXCore::new(config_memoria(clave, 1_796_659_200_000)).unwrap();
    let info = core
        .revincular_dispositivo(RevincularEntrada {
            nuevo_modo: ModoUsoDto::Multiusuario,
            nuevo_rol: RolDto::Secundaria,
            local_asignado_id: None,
            nombre_local_inicial: Some("Caja Centro Habana".to_owned()),
            confirmar_cambio_rol: true,
        })
        .await
        .unwrap();
    assert_eq!(info.rol, RolDto::Secundaria);
    assert_eq!(info.modo_uso, ModoUsoDto::Multiusuario);
    assert!(info.rol_persistido);
    let locales = core.listar_locales(true).await.unwrap();
    assert_eq!(locales.len(), 1);
    assert_eq!(locales[0].nombre, "Caja Centro Habana");
    let esperado = Some(locales[0].id.as_str());
    assert_eq!(info.local_asignado_id.as_deref(), esperado);
}

/// `test:SYN-05` + `test:SYN-06` + `test:SYN-08` + `test:SYN-10` + `test:SYN-11` + `test:SYN-15` + `test:USR-08`
/// Flujo E2E completo sobre TCP loopback entre dos instancias `MIPVentaXCore` (Principal ↔ Secundaria).
#[tokio::test]
async fn sincronizacion_tcp_e2e_qr_copia_venta_turno_y_cierre_remoto() {
    let t0 = 1_796_659_200_000_i64;
    let clave_p = generar_clave_bd_hex().unwrap();
    let clave_s = generar_clave_bd_hex().unwrap();

    let mut cfg_p = config_memoria(clave_p, t0);
    cfg_p.device_id = "disp-principal-e2e".to_owned();
    let principal = MIPVentaXCore::new(cfg_p).unwrap();
    let _ = principal.migrar_a_multiusuario().await.unwrap();
    let loc_a = principal
        .crear_local("Tienda A".to_owned(), None)
        .await
        .unwrap();
    let loc_b = principal
        .crear_local("Tienda B Privada".to_owned(), None)
        .await
        .unwrap();
    let prod_a = principal
        .crear_producto(CrearProductoEntrada {
            local_id: loc_a.id.clone(),
            categoria: "Bebidas".to_owned(),
            nombre: "Café expreso".to_owned(),
            codigo_barras: None,
            precio_costo_centavos: 1_500,
            precio_venta_centavos: 4_000,
            cantidad_milesimas: 10_000,
        })
        .await
        .unwrap()
        .producto;
    let _ = principal
        .crear_producto(CrearProductoEntrada {
            local_id: loc_b.id.clone(),
            categoria: "Otros".to_owned(),
            nombre: "Secreto B".to_owned(),
            codigo_barras: None,
            precio_costo_centavos: 1_000,
            precio_venta_centavos: 2_000,
            cantidad_milesimas: 5_000,
        })
        .await
        .unwrap();

    // Principal arranca receptor TCP en puerto efímero y emite QR firmado para `Tienda A`.
    let st_srv = principal.iniciar_servidor_sync(0, 0).await.unwrap();
    assert!(st_srv.servidor_activo);
    let qr = principal
        .generar_qr_vinculacion(loc_a.id.clone(), 600)
        .await
        .unwrap();
    assert!(qr.qr_texto.starts_with("MVXSYNC1:"));
    assert!(!qr.endpoints.is_empty());

    // Secundaria se vincula escaneando el QR y descarga copia inicial aislada (`SYN-10`, `SYN-14`).
    let mut cfg_s = config_memoria(clave_s, t0);
    cfg_s.device_id = "disp-secundaria-e2e".to_owned();
    let secundaria = MIPVentaXCore::new(cfg_s).unwrap();
    let st_vinc = secundaria
        .vincular_con_qr(qr.qr_texto.clone(), Some("Caja Ana".to_owned()))
        .await
        .unwrap();
    assert!(st_vinc.emparejado);
    assert_eq!(secundaria.rol(), RolDto::Secundaria);

    let r1 = secundaria.sincronizar_ahora(None, true).await.unwrap();
    assert!(r1.copia_base_aplicada);
    let locs_sec = secundaria.listar_locales(true).await.unwrap();
    assert_eq!(locs_sec.len(), 1);
    assert_eq!(locs_sec[0].id, loc_a.id);

    // Secundaria opera offline: abre turno, vende 3 cafés y solicita cierre (`SYN-15`, `USR-08`).
    let turno_s = secundaria
        .abrir_turno(AbrirTurnoEntrada {
            local_id: loc_a.id.clone(),
            abierto_por: "Ana".to_owned(),
            fondo_inicial_centavos: 50_000,
        })
        .await
        .unwrap();
    let _ = secundaria
        .registrar_venta(RegistrarVentaEntrada {
            operacion_id: "op-e2e-venta-1".to_owned(),
            local_id: loc_a.id.clone(),
            turno_id: turno_s.id.clone(),
            metodo_pago: MetodoPagoDto::Efectivo,
            numero_transaccion: None,
            canal_transferencia: None,
            telefono_origen: None,
            cliente_fijo_id: None,
            vendedor: "Ana".to_owned(),
            lineas: vec![LineaVentaEntrada {
                producto_id: prod_a.id.clone(),
                cantidad_milesimas: 3_000,
                precio_unitario_centavos: None,
            }],
        })
        .await
        .unwrap();
    let turno_pend = secundaria
        .cerrar_turno(CerrarTurnoEntrada {
            local_id: loc_a.id.clone(),
            turno_id: turno_s.id.clone(),
            cerrado_por: "Ana".to_owned(),
            billetes: vec![],
            monedas_centavos: 0,
        })
        .await
        .unwrap();
    assert_eq!(turno_pend.estado, EstadoTurnoDto::PendienteConfirmacionCierre);

    // 3 comandos auto-encolados en `PENDIENTE`.
    let st_pre = secundaria.estado_sync().await.unwrap();
    assert_eq!(st_pre.pendientes, 3);

    // Sincronizar hacia Principal.
    let r2 = secundaria.sincronizar_ahora(None, false).await.unwrap();
    assert_eq!(r2.enviados_aplicados, 3);

    // Principal refleja stock 10 - 3 = 7.000 y turno `PendienteConfirmacionCierre`.
    let prods_p = principal.listar_productos(loc_a.id.clone(), true).await.unwrap();
    assert_eq!(prods_p[0].cantidad_milesimas, 7_000);
    let turno_p = principal
        .obtener_turno_abierto(loc_a.id.clone())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(turno_p.estado, EstadoTurnoDto::PendienteConfirmacionCierre);

    // Principal confirma el cierre (`USR-08`) y secundaria recibe el delta.
    let confirmado = principal
        .confirmar_cierre_turno(loc_a.id.clone(), turno_s.id.clone(), "Dueño".to_owned())
        .await
        .unwrap();
    assert_eq!(confirmado.estado, EstadoTurnoDto::Cerrado);
    let r3 = secundaria.sincronizar_ahora(None, false).await.unwrap();
    assert_eq!(r3.recibidos_aplicados, 1);
    let turnos_sec = secundaria.listar_turnos(loc_a.id.clone()).await.unwrap();
    assert_eq!(turnos_sec[0].estado, EstadoTurnoDto::Cerrado);

    // Principal revoca secundaria → próxima sync entrega `CierreRemoto` y bloquea (`SYN-11`, `SEC-11`).
    let vincs = principal.listar_vinculaciones(true).await.unwrap();
    assert_eq!(vincs.len(), 1);
    let _ = principal
        .revocar_secundaria(loc_a.id.clone(), vincs[0].dispositivo_id.clone())
        .await
        .unwrap();
    let r4 = secundaria.sincronizar_ahora(None, false).await.unwrap();
    assert!(r4.cierre_remoto_aplicado);
    let err = secundaria.listar_productos(loc_a.id, true).await.unwrap_err();
    assert_eq!(err.codigo(), "MVX-ROL-003");

    let _ = principal.detener_servidor_sync().await.unwrap();
    let _ = principal.close();
    let _ = secundaria.close();
}
