// ARQ-01, ARQ-06 — Modelos inmutables de UI alineados 1:1 con `mipventax-ffi`.
// Todos los importes viajan como `Long` en centavos CUP y las cantidades como `Long` en milésimas.
package cu.mipventax.android.datos

import androidx.compose.runtime.Immutable

val DENOMINACIONES_CUP: List<Long> = listOf(1000L, 500L, 200L, 100L, 50L, 20L, 10L, 5L, 3L, 1L)

enum class RolUi { PRINCIPAL, SECUNDARIA }
enum class ModoUsoUi { MONO_USUARIO, MULTIUSUARIO }
enum class EstadoTurnoUi { ABIERTO, PENDIENTE_CONFIRMACION_CIERRE, CERRADO }
enum class TipoLicenciaUi { MENSUAL, TRIMESTRAL, ANUAL, PERPETUA }
enum class PreferenciaTema { SISTEMA, CLARO, OSCURO }
enum class NivelToast { EXITO, INFO, ADVERTENCIA, ERROR }

enum class RutaApp(val etiqueta: String, val soloPrincipal: Boolean = false) {
    INICIO("Inicio"),
    VENTA("Venta"),
    TURNO("Turno y caja"),
    INVENTARIO("Inventario"),
    PRODUCTOS("Productos"),
    INSUMOS("Insumos"),
    SERVICIOS("Servicios"),
    PRECIOS("Precios"),
    REGISTROS("Registros"),
    PAGO_ELECTRONICO("Pago electrónico"),
    LOCALES("Locales", soloPrincipal = true),
    EMPLEADOS("Empleados", soloPrincipal = true),
    PERFIL("Perfil"),
    LICENCIA("Licencia", soloPrincipal = true),
    RESPALDO("Respaldo", soloPrincipal = true),
    AJUSTES("Ajustes"),
    AYUDA("Ayuda y soporte"),
}

@Immutable
data class ErrorUi(
    val code: String,
    val categoria: String,
    val mensaje: String,
    val reintentable: Boolean = false,
)

class ExcepcionNucleoUi(val error: ErrorUi) : Exception("[${error.code}] ${error.mensaje}")

@Immutable
data class InfoUi(
    val version: String,
    val versionEsquema: Int,
    val rol: RolUi,
    val modoUso: ModoUsoUi,
    val cerrado: Boolean,
    val zonaHoraria: String,
    val modoDesarrolloDisponible: Boolean,
    val resumenDispositivo: String,
    val localAsignadoId: String? = null,
    val rolPersistido: Boolean = false,
    val accesoRevocado: Boolean = false,
    val accesoRevocadoEnMs: Long? = null,
)

@Immutable
data class VinculacionUi(
    val id: String,
    val rol: RolUi,
    val nombreEmpleado: String,
    val localId: String,
    val localNombre: String,
    val dispositivoId: String,
    val clavePublicaHex: String,
    val creadoEnMs: Long,
    val revocadaEnMs: Long?,
    val activa: Boolean,
)

@Immutable
data class LocalUi(
    val id: String,
    val nombre: String,
    val direccion: String?,
    val activo: Boolean,
    val creadoEnMs: Long,
)

@Immutable
sealed interface SeleccionLocalUi {
    data class Unico(val localId: String) : SeleccionLocalUi
    data object TodosLosLocales : SeleccionLocalUi
}

@Immutable
data class ResumenLocalUi(
    val localId: String,
    val nombre: String,
    val activo: Boolean,
    val ventasTotalCentavos: Long,
    val ventasEfectivoCentavos: Long,
    val ventasTransferenciaCentavos: Long,
    val cantidadVentas: Long,
    val productosActivos: Long,
    val stockTotalMilesimas: Long,
    val valorInventarioCostoCentavos: Long,
    val valorInventarioVentaCentavos: Long,
    val tieneTurnoAbierto: Boolean,
)

@Immutable
data class ConsolidadoUi(
    val ventasTotalCentavos: Long,
    val ventasEfectivoCentavos: Long,
    val ventasTransferenciaCentavos: Long,
    val cantidadVentas: Long,
    val productosActivos: Long,
    val stockTotalMilesimas: Long,
    val valorInventarioCostoCentavos: Long,
    val valorInventarioVentaCentavos: Long,
    val turnosAbiertos: Long,
    val porLocal: List<ResumenLocalUi>,
)

@Immutable
data class ProductoUi(
    val id: String,
    val localId: String,
    val categoria: String,
    val nombre: String,
    val codigoBarras: String?,
    val precioCostoCentavos: Long,
    val precioVentaCentavos: Long,
    val cantidadMilesimas: Long,
    val activo: Boolean,
    val creadoEnMs: Long,
)

@Immutable
data class ResultadoProductoUi(
    val producto: ProductoUi,
    val advertencias: List<String>,
)

@Immutable
data class InsumoUi(
    val id: String,
    val localId: String,
    val nombre: String,
    val unidad: String,
    val costoCentavos: Long,
    val cantidadMilesimas: Long,
    val activo: Boolean,
)

@Immutable
data class ServicioUi(
    val id: String,
    val localId: String,
    val nombre: String,
    val precioCentavos: Long,
    val activo: Boolean,
)

@Immutable
data class PrecioHistoricoUi(
    val id: String,
    val localId: String,
    val productoId: String,
    val precioCentavos: Long,
    val vigenteDesdeMs: Long,
)

@Immutable
data class DenominacionConteoUi(
    val pesos: Long,
    val cantidad: Int,
)

@Immutable
data class TurnoUi(
    val id: String,
    val localId: String,
    val estado: EstadoTurnoUi,
    val abiertoEnMs: Long,
    val abiertoPor: String,
    val cerradoEnMs: Long?,
    val cerradoPor: String?,
    val fondoInicialCentavos: Long,
    val totalContadoCentavos: Long?,
    val efectivoEsperadoCentavos: Long?,
)

@Immutable
sealed interface MetodoPagoUi {
    data object Efectivo : MetodoPagoUi
    data class Transferencia(
        val numeroTransaccion: String,
        val canal: String?,
        val telefonoOrigen: String?,
    ) : MetodoPagoUi
}

@Immutable
data class DetalleVentaUi(
    val productoId: String,
    val nombre: String,
    val categoria: String,
    val cantidadMilesimas: Long,
    val precioUnitarioCentavos: Long,
    val subtotalCentavos: Long,
)

@Immutable
data class VentaUi(
    val id: String,
    val operacionId: String,
    val localId: String,
    val turnoId: String,
    val fechaMs: Long,
    val metodoPago: MetodoPagoUi,
    val totalCentavos: Long,
    val gananciaBrutaCentavos: Long,
    val clienteFijoId: String?,
    val vendedor: String,
    val detalles: List<DetalleVentaUi>,
)

@Immutable
data class ClienteUi(
    val id: String,
    val localId: String,
    val nombre: String,
    val ci: String,
    val telefono: String?,
    val activo: Boolean,
)

@Immutable
data class PerfilUi(
    val nombre: String,
    val apellidos: String,
    val ci: String?,
    val telefono: String?,
    val nombreNegocio: String,
    val logoPath: String?,
    val tarjetaPagoId: String?,
    val telefonoPagoId: String?,
    val rol: RolUi,
    val modoUso: ModoUsoUi,
)

@Immutable
data class TarjetaUi(
    val id: String,
    val localId: String,
    val numeroEnmascarado: String,
    val etiqueta: String,
)

@Immutable
data class TelefonoUi(
    val id: String,
    val localId: String,
    val numero: String,
    val etiqueta: String,
)

@Immutable
sealed interface LicenciaUi {
    val bloquea: Boolean

    data class Trial(
        val diasRestantes: Int,
        val venceMs: Long,
        override val bloquea: Boolean,
    ) : LicenciaUi

    data class TrialExpired(
        val vencioEnMs: Long,
        override val bloquea: Boolean = true,
    ) : LicenciaUi

    data class Active(
        val tipo: TipoLicenciaUi,
        val venceMs: Long,
        val licId: String,
        val huellaEmisor: String,
        override val bloquea: Boolean,
    ) : LicenciaUi

    data class Expired(
        val tipo: TipoLicenciaUi,
        val vencioEnMs: Long,
        val licId: String,
        override val bloquea: Boolean = true,
    ) : LicenciaUi

    data class Perpetual(
        val licId: String,
        val huellaEmisor: String,
        override val bloquea: Boolean = false,
    ) : LicenciaUi

    data class Rejected(
        val motivo: String,
        override val bloquea: Boolean = true,
    ) : LicenciaUi

    data class None(
        override val bloquea: Boolean = true,
    ) : LicenciaUi
}

@Immutable
data class RespaldoUi(
    val nombreArchivo: String,
    val mensaje: String,
    val bytesTotales: Long,
    val cantidadLocales: Long,
    val advertencias: List<String>,
)

@Immutable
data class AuditoriaUi(
    val id: String,
    val entidad: String,
    val entidadId: String,
    val localId: String,
    val accion: String,
    val fechaMs: Long,
    val autor: String,
)

@Immutable
data class ItemCarritoUi(
    val productoId: String,
    val nombre: String,
    val categoria: String,
    val precioUnitarioCentavos: Long,
    val precioCostoCentavos: Long,
    val cantidadMilesimas: Long,
    val stockDisponibleMilesimas: Long,
)

@Immutable
data class OrdenRetenidaUi(
    val id: String,
    val etiqueta: String,
    val localId: String,
    val items: List<ItemCarritoUi>,
    val clienteFijoId: String?,
)

@Immutable
data class ToastUi(
    val id: String,
    val nivel: NivelToast,
    val titulo: String,
    val detalle: String? = null,
    val codigo: String? = null,
    val persistente: Boolean = nivel == NivelToast.ERROR || nivel == NivelToast.ADVERTENCIA,
)

@Immutable
data class SerieMensualUi(
    val etiqueta: String,
    val anioMes: String,
    val ventasCentavos: Long,
    val cantidadVentas: Int,
)
