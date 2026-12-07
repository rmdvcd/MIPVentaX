// FFI-01, FFI-02, FFI-03, FFI-04, FFI-05, FFI-09, FFI-10, SEC-10, TST-05
// Prueba Kotlin (`suspend`) contra los bindings generados en `cu.mipventax.core`.
package cu.mipventax.test

import cu.mipventax.core.*
import kotlinx.coroutines.runBlocking

private fun exigir(condicion: Boolean, mensaje: String) {
    if (!condicion) {
        error("FALLO KOTLIN FFI: $mensaje")
    }
}

fun main() = runBlocking {
    exigir(versionNucleo() == "0.1.0", "versión esperada 0.1.0")
    val centavos = parsearCup("250.75")
    exigir(centavos == 25_075L, "parsearCup esperaba 25075, obtuvo $centavos")
    exigir(formatearCup(centavos).contains("250.75"), "formatearCup inesperado")

    // Panic safety cruzando frontera FFI (FFI-09 / SEC-10).
    exigir(verificarPanicSafety(false) == "ok", "panic safety false")
    var atrapoPanico = false
    try {
        verificarPanicSafety(true)
    } catch (err: MipVentaXException.Infraestructura) {
        exigir(err.code == "MVX-FFI-002", "código pánico inesperado: ${err.code}")
        atrapoPanico = true
    }
    exigir(atrapoPanico, "no se atrapó MVX-FFI-002")

    val clave = generarClaveBdHex()
    exigir(clave.length == 64, "clave debe tener 64 hex")
    val t0 = 1_796_572_800_000L
    val core = MipVentaXCore(
        ConfigCoreDto(
            rutaBd = null,
            claveBdHex = clave,
            rol = RolDto.PRINCIPAL,
            modoUso = ModoUsoDto.MONO_USUARIO,
            localAsignadoId = null,
            deviceId = "android-ci-test-01",
            directorioTrustJson = null,
            epochMsFijo = t0,
        )
    )

    exigir(core.rol() == RolDto.PRINCIPAL, "rol inicial debía ser PRINCIPAL")
    val trial = core.iniciarTrial()
    exigir(trial is EstadoLicenciaDto.Trial && trial.diasRestantes == 15u, "trial inesperado")

    val vedado = core.crearLocal("Vedado", "Calle 23")
    val playa = core.crearLocal("Playa", "5ta Ave")
    val prod = core.crearProducto(
        CrearProductoEntrada(
            localId = vedado.id,
            categoria = "Bebidas",
            nombre = "Café Cubita",
            codigoBarras = "CAF-KT-01",
            precioCostoCentavos = 5_000L,
            precioVentaCentavos = 12_000L,
            cantidadMilesimas = 10_000L,
        )
    ).producto
    val turno = core.abrirTurno(AbrirTurnoEntrada(vedado.id, "Ana", 50_000L))
    val venta = core.registrarVenta(
        RegistrarVentaEntrada(
            operacionId = "33333333-3333-4333-8333-333333333333",
            localId = vedado.id,
            turnoId = turno.id,
            metodoPago = MetodoPagoDto.Efectivo,
            lineas = listOf(LineaVentaEntrada(prod.id, 2_000L, null)),
            clienteFijoId = null,
            vendedor = "Ana",
        )
    )
    exigir(venta.totalCentavos == 24_000L, "venta esperada 24000")

    core.cambiarRolYModo(ModoUsoDto.MULTIUSUARIO, RolDto.SECUNDARIA, playa.id)
    exigir(core.rol() == RolDto.SECUNDARIA, "rol debía ser SECUNDARIA")

    var bloqueo = false
    try {
        core.listarProductos(vedado.id, true)
    } catch (err: MipVentaXException.Seguridad) {
        exigir(err.code == "MVX-LOC-004", "esperado MVX-LOC-004, obtuvo ${err.code}")
        bloqueo = true
    }
    exigir(bloqueo, "secundaria no debía acceder a Vedado")

    core.cerrar()
    core.cerrar()
    exigir(core.estaCerrado(), "debía quedar cerrado")

    var cerradoErr = false
    try {
        core.listarLocales(true)
    } catch (err: MipVentaXException.Infraestructura) {
        exigir(err.code == "MVX-FFI-001", "esperado MVX-FFI-001, obtuvo ${err.code}")
        cerradoErr = true
    }
    exigir(cerradoErr, "uso tras cerrar() debía lanzar MVX-FFI-001")

    // Doble AutoCloseable.close() (destroy UniFFI) también seguro e idempotente.
    core.close()
    core.close()

    println("OK KOTLIN FFI (TST-05): todas las aserciones pasaron.")
}
