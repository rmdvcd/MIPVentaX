// FFI-01, FFI-02, FFI-03, FFI-04, FFI-05, FFI-09, FFI-10, SEC-10, TST-05
// Prueba real de ejecución Swift <-> Rust (UniFFI async throws) ejecutada en GitHub Actions `macos-latest`.
import Foundation
import MIPVentaX

func exigir(_ condicion: Bool, _ mensaje: String) {
    if !condicion {
        fputs("FALLO SWIFT FFI: \(mensaje)\n", stderr)
        exit(1)
    }
}

@main
struct PruebaFFISwift {
    static func main() async {
        do {
            // 1. Funciones utilitarias y dinero entero exacto (sin Double/Float).
            exigir(versionNucleo() == "0.1.0", "versión esperada 0.1.0")
            let centavos = try parsearCup(entrada: "250.75")
            exigir(centavos == 25_075, "parsearCup esperaba 25075, obtuvo \(centavos)")
            let textoCup = formatearCup(centavos: centavos)
            exigir(textoCup.contains("250.75"), "formatearCup inesperado: \(textoCup)")

            // 2. Panic safety real cruzando frontera FFI (FFI-09 / SEC-10).
            exigir(try verificarPanicSafety(detonar: false) == "ok", "panic safety false")
            var atrapoPanico = false
            do {
                _ = try verificarPanicSafety(detonar: true)
            } catch let err as MipVentaXError {
                if case let .Infraestructura(code, _, reintentable) = err {
                    exigir(code == "MVX-FFI-002", "código pánico inesperado: \(code)")
                    exigir(!reintentable, "pánico no debe ser reintentable")
                    atrapoPanico = true
                }
            }
            exigir(atrapoPanico, "no se atrapó MipVentaXError MVX-FFI-002")

            // 3. Instanciación MIPVentaXCore en memoria con clave AES-256 aleatoria.
            let clave = try generarClaveBdHex()
            exigir(clave.count == 64, "clave debe tener 64 hex")
            let t0: Int64 = 1_796_572_800_000
            let core = try MipVentaXCore(config: ConfigCoreDto(
                rutaBd: nil,
                claveBdHex: clave,
                rol: .principal,
                modoUso: .monoUsuario,
                localAsignadoId: nil,
                deviceId: "ios-ci-simulator-01",
                directorioTrustJson: nil,
                epochMsFijo: t0
            ))

            exigir(core.rol() == .principal, "rol inicial debe ser principal")
            exigir(core.modoUso() == .monoUsuario, "modo inicial debe ser monoUsuario")
            exigir(!core.estaCerrado(), "no debe iniciar cerrado")

            // 4. Llamadas async throws (FFI-02).
            let info = try await core.infoNucleo()
            exigir(info.zonaHoraria == "America/Havana", "zona horaria esperada America/Havana")

            let licTrial = try await core.iniciarTrial()
            if case let .trial(dias, _, destino) = licTrial {
                exigir(dias == 15 && destino == .main, "trial inesperado")
            } else {
                exigir(false, "se esperaba estado Trial")
            }

            let vedado = try await core.crearLocal(nombre: "Vedado", direccion: "Calle 23")
            let playa = try await core.crearLocal(nombre: "Playa", direccion: "5ta Ave")
            let locales = try await core.listarLocales(soloActivos: true)
            exigir(locales.count == 2, "se esperaban 2 locales")

            let prodRes = try await core.crearProducto(entrada: CrearProductoEntrada(
                localId: vedado.id,
                categoria: "Bebidas",
                nombre: "Café Cubita",
                codigoBarras: "CAF-IOS-01",
                precioCostoCentavos: 5_000,
                precioVentaCentavos: 12_000,
                cantidadMilesimas: 10_000
            ))
            let turno = try await core.abrirTurno(entrada: AbrirTurnoEntrada(
                localId: vedado.id,
                abiertoPor: "Ana",
                fondoInicialCentavos: 50_000
            ))
            let venta = try await core.registrarVenta(entrada: RegistrarVentaEntrada(
                operacionId: "22222222-2222-4222-8222-222222222222",
                localId: vedado.id,
                turnoId: turno.id,
                metodoPago: .transferencia(
                    numeroTransaccion: "TM-998877",
                    canal: "Transfermóvil",
                    telefonoOrigen: "52112233"
                ),
                lineas: [LineaVentaEntrada(
                    productoId: prodRes.producto.id,
                    cantidadMilesimas: 3_000,
                    precioUnitarioCentavos: nil
                )],
                clienteFijoId: nil,
                vendedor: "Ana"
            ))
            exigir(venta.totalCentavos == 36_000, "venta esperada 36000 centavos")

            let cons = try await core.consolidado(desdeMs: t0, hastaMs: t0 + 1_000, soloActivos: true)
            exigir(cons.ventasTransferenciaCentavos == 36_000, "consolidado transferencia != 36000")

            // 5. Simetría de rol en runtime -> Secundaria en Playa (FFI-10 / ARQ-11).
            _ = try await core.cambiarRolYModo(
                nuevoModo: .multiusuario,
                nuevoRol: .secundaria,
                localAsignadoId: playa.id
            )
            exigir(core.rol() == .secundaria, "rol debía cambiar a secundaria")

            var bloqueoCruzado = false
            do {
                _ = try await core.listarProductos(localId: vedado.id, soloActivos: true)
            } catch let err as MipVentaXError {
                if case let .Seguridad(code, _, _) = err {
                    exigir(code == "MVX-LOC-004", "código esperado MVX-LOC-004, obtuvo \(code)")
                    bloqueoCruzado = true
                }
            }
            exigir(bloqueoCruzado, "secundaria no debió ver productos de Vedado")

            // 6. Doble close() sin panic + error MVX-FFI-001 tras cierre (FFI-05).
            try core.close()
            try core.close()
            exigir(core.estaCerrado(), "debía quedar cerrado")

            var atrapoCerrado = false
            do {
                _ = try await core.listarLocales(soloActivos: true)
            } catch let err as MipVentaXError {
                if case let .Infraestructura(code, _, _) = err {
                    exigir(code == "MVX-FFI-001", "esperado MVX-FFI-001, obtuvo \(code)")
                    atrapoCerrado = true
                }
            }
            exigir(atrapoCerrado, "uso tras close() debía lanzar MVX-FFI-001")

            print("OK SWIFT FFI (TST-05): todas las aserciones pasaron.")
        } catch {
            fputs("ERROR INESPERADO SWIFT FFI: \(error)\n", stderr)
            exit(1)
        }
    }
}
