//! Prueba E2E de despacho IPC real de comandos `#[tauri::command]` (`RUST-10`, `FFI-08`).
// test:RUST-10, test:ARQ-02, test:ARQ-11, test:FFI-08, test:SEC-10
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::too_many_lines)]

use mipventax_ffi::{
    generar_clave_bd_hex, ConfigCoreDto, ConfigHotspotDto, EstadoSyncDto, InfoNucleoDto, LocalDto,
    MIPVentaXCore, ModoUsoDto, QrVinculacionDto, RolDto, VinculacionDto,
};
use mipventax_tauri::{configurar_builder, ErrorComando, EstadoApp};
use serde_json::json;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{get_ipc_response, mock_builder, mock_context, noop_assets, INVOKE_KEY};
use tauri::webview::InvokeRequest;

fn invocar_req(cmd: &str, body: serde_json::Value) -> InvokeRequest {
    let url_str = if cfg!(any(windows, target_os = "android")) {
        "http://tauri.localhost"
    } else {
        "tauri://localhost"
    };
    InvokeRequest {
        cmd: cmd.to_owned(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: url_str.parse().unwrap(),
        body: InvokeBody::Json(body),
        headers: tauri::http::HeaderMap::default(),
        invoke_key: INVOKE_KEY.to_owned(),
    }
}

/// `test:RUST-10`, `test:FFI-08` — invoca comandos reales vía IPC de Tauri (`MockRuntime`),
/// incluyendo éxito `async`, creación de local, error serializado `MVX-*` y `panic safety`.
#[test]
fn ipc_tauri_comandos_e2e() {
    let clave = generar_clave_bd_hex().unwrap();
    let core = MIPVentaXCore::new(ConfigCoreDto {
        ruta_bd: None,
        clave_bd_hex: clave,
        rol: RolDto::Principal,
        modo_uso: ModoUsoDto::MonoUsuario,
        local_asignado_id: None,
        device_id: "desktop-test-01".to_owned(),
        directorio_trust_json: None,
        epoch_ms_fijo: Some(1_796_572_800_000),
    })
    .unwrap();

    let app = configurar_builder(mock_builder(), EstadoApp::nuevo(core))
        .build(mock_context(noop_assets()))
        .unwrap();
    let webview = tauri::WebviewWindowBuilder::new(&app, "main", tauri::WebviewUrl::default())
        .build()
        .unwrap();

    // 1. Comando síncrono `cmd_rol`.
    let rol: RolDto = get_ipc_response(&webview, invocar_req("cmd_rol", json!({})))
        .unwrap()
        .deserialize()
        .unwrap();
    assert_eq!(rol, RolDto::Principal);

    // 2. Comando async `cmd_info_nucleo`.
    let info: InfoNucleoDto = get_ipc_response(&webview, invocar_req("cmd_info_nucleo", json!({})))
        .unwrap()
        .deserialize()
        .unwrap();
    assert_eq!(info.version, "0.1.0");
    assert_eq!(info.zona_horaria, "America/Havana");

    // 3. Comando async `cmd_local_crear`.
    let local: LocalDto = get_ipc_response(
        &webview,
        invocar_req(
            "cmd_local_crear",
            json!({ "nombre": "Miramar", "direccion": "3ra Ave" }),
        ),
    )
    .unwrap()
    .deserialize()
    .unwrap();
    assert_eq!(local.nombre, "Miramar");

    // 4. Protección de pantalla SEC-05 (`cmd_proteccion_pantalla`).
    let _protegida: bool = get_ipc_response(
        &webview,
        invocar_req("cmd_proteccion_pantalla", json!({ "habilitada": true })),
    )
    .unwrap()
    .deserialize()
    .unwrap();

    // 4b. FAS-10: migrar a multiusuario, vincular, reasignar y revocar secundaria vía IPC.
    let local2: LocalDto = get_ipc_response(
        &webview,
        invocar_req(
            "cmd_local_crear",
            json!({ "nombre": "Vedado", "direccion": null }),
        ),
    )
    .unwrap()
    .deserialize()
    .unwrap();
    let info_multi: InfoNucleoDto = get_ipc_response(
        &webview,
        invocar_req("cmd_migrar_a_multiusuario", json!({})),
    )
    .unwrap()
    .deserialize()
    .unwrap();
    assert_eq!(info_multi.modo_uso, ModoUsoDto::Multiusuario);
    assert!(info_multi.rol_persistido);

    let vinc: VinculacionDto = get_ipc_response(
        &webview,
        invocar_req(
            "cmd_vinculacion_crear",
            json!({
                "entrada": {
                    "nombre_empleado": "Luis",
                    "local_id": local.id,
                    "dispositivo_id": "android-luis-01",
                    "clave_publica_hex": null
                }
            }),
        ),
    )
    .unwrap()
    .deserialize()
    .unwrap();
    assert!(vinc.activa);
    assert_eq!(vinc.nombre_empleado, "Luis");

    let vinc_mov: VinculacionDto = get_ipc_response(
        &webview,
        invocar_req(
            "cmd_vinculacion_reasignar_local",
            json!({ "dispositivoId": "android-luis-01", "nuevoLocalId": local2.id }),
        ),
    )
    .unwrap()
    .deserialize()
    .unwrap();
    assert_eq!(vinc_mov.local_id, local2.id);

    let vinc_rev: VinculacionDto = get_ipc_response(
        &webview,
        invocar_req(
            "cmd_vinculacion_revocar",
            json!({ "localId": local2.id, "dispositivoId": "android-luis-01" }),
        ),
    )
    .unwrap()
    .deserialize()
    .unwrap();
    assert!(!vinc_rev.activa);

    // 4b. Sincronización IPC (`FAS-11`: estado, asistente hotspot ARQ-17, QR firmado SYN-05).
    let req_sync = invocar_req("cmd_sync_estado", json!({}));
    let resp_sync = get_ipc_response(&webview, req_sync).unwrap();
    let st_sync: EstadoSyncDto = resp_sync.deserialize().unwrap();
    assert_eq!(st_sync.clave_publica_local_hex.len(), 64);

    let hotspot: ConfigHotspotDto = get_ipc_response(
        &webview,
        invocar_req("cmd_sync_preparar_hotspot", json!({ "ssidOpcional": null })),
    )
    .unwrap()
    .deserialize()
    .unwrap();
    assert_eq!(hotspot.clave_wpa2.len(), 12);

    let qr: QrVinculacionDto = get_ipc_response(
        &webview,
        invocar_req(
            "cmd_sync_generar_qr",
            json!({ "localId": local2.id, "ttlSegundos": 600 }),
        ),
    )
    .unwrap()
    .deserialize()
    .unwrap();
    assert!(qr.qr_texto.starts_with("MVXSYNC1:"));

    // 5. Panic safety serializado como `ErrorComando { code: "MVX-FFI-002" }` sin tumbar Tauri.
    let err_val = get_ipc_response(
        &webview,
        invocar_req("cmd_verificar_panic_safety", json!({ "detonar": true })),
    )
    .unwrap_err();
    let err_cmd: ErrorComando = serde_json::from_value(err_val).unwrap();
    assert_eq!(err_cmd.code, "MVX-FFI-002");

    // 6. Doble cierre idempotente y error MVX-FFI-001 posterior.
    get_ipc_response(&webview, invocar_req("cmd_cerrar", json!({}))).unwrap();
    get_ipc_response(&webview, invocar_req("cmd_cerrar", json!({}))).unwrap();
    let err_cerrado: ErrorComando = serde_json::from_value(
        get_ipc_response(
            &webview,
            invocar_req("cmd_locales_listar", json!({ "soloActivos": true })),
        )
        .unwrap_err(),
    )
    .unwrap();
    assert_eq!(err_cerrado.code, "MVX-FFI-001");
}
