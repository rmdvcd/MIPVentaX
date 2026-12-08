// ARQ-01, ARQ-06 — Modelos inmutables de UI alineados 1:1 con `mipventax-ffi`.
// Todos los importes viajan como `Int64` en centavos CUP y las cantidades como `Int64` en milésimas.
import Foundation

public let denominacionesCup: [Int64] = [1_000, 500, 200, 100, 50, 20, 10, 5, 3, 1]

public enum RolUi: String, Sendable, Hashable, CaseIterable, Codable {
    case principal = "PRINCIPAL"
    case secundaria = "SECUNDARIA"

    public var etiqueta: String {
        switch self {
        case .principal: return Textos.t("rol_principal")
        case .secundaria: return Textos.t("rol_secundaria")
        }
    }
}

public enum ModoUsoUi: String, Sendable, Hashable, CaseIterable, Codable {
    case monoUsuario = "MONO_USUARIO"
    case multiusuario = "MULTIUSUARIO"

    public var etiqueta: String {
        switch self {
        case .monoUsuario: return Textos.t("modo_monousuario")
        case .multiusuario: return Textos.t("modo_multiusuario")
        }
    }
}

public enum EstadoTurnoUi: String, Sendable, Hashable, Codable {
    case abierto
    case pendienteConfirmacionCierre
    case cerrado

    public var etiqueta: String {
        switch self {
        case .abierto: return Textos.t("turno_abierto")
        case .pendienteConfirmacionCierre: return "Pendiente de confirmación"
        case .cerrado: return Textos.t("turno_cerrado")
        }
    }
}

public enum TipoLicenciaUi: String, Sendable, Hashable, Codable {
    case mensual = "Mensual"
    case trimestral = "Trimestral"
    case anual = "Anual"
    case perpetua = "Perpetua"
}

public enum PreferenciaTema: String, Sendable, Hashable, CaseIterable, Codable {
    case sistema
    case claro
    case oscuro

    public var etiqueta: String {
        switch self {
        case .sistema: return "Sistema"
        case .claro: return "Claro"
        case .oscuro: return "Oscuro"
        }
    }
}

public enum NivelToast: String, Sendable, Hashable {
    case exito
    case info
    case advertencia
    case error

    public var iconoSistema: String {
        switch self {
        case .exito: return "checkmark.circle.fill"
        case .info: return "info.circle.fill"
        case .advertencia: return "exclamationmark.triangle.fill"
        case .error: return "xmark.octagon.fill"
        }
    }
}

public enum RutaApp: String, Sendable, Hashable, CaseIterable, Identifiable {
    case inicio
    case venta
    case turno
    case inventario
    case productos
    case insumos
    case servicios
    case precios
    case registros
    case pagoElectronico
    case locales
    case empleados
    case perfil
    case licencia
    case respaldo
    case ajustes
    case ayuda

    public var id: String { rawValue }

    public var soloPrincipal: Bool {
        switch self {
        case .locales, .empleados, .licencia, .respaldo:
            return true
        default:
            return false
        }
    }

    public var etiqueta: String {
        switch self {
        case .inicio: return Textos.t("nav_inicio")
        case .venta: return Textos.t("nav_venta")
        case .turno: return Textos.t("nav_turno")
        case .inventario: return Textos.t("nav_inventario")
        case .productos: return Textos.t("nav_productos")
        case .insumos: return Textos.t("nav_insumos")
        case .servicios: return Textos.t("nav_servicios")
        case .precios: return Textos.t("nav_precios")
        case .registros: return Textos.t("nav_registros")
        case .pagoElectronico: return Textos.t("nav_pago_electronico")
        case .locales: return Textos.t("nav_locales")
        case .empleados: return Textos.t("nav_empleados")
        case .perfil: return Textos.t("nav_perfil")
        case .licencia: return Textos.t("nav_licencia")
        case .respaldo: return Textos.t("nav_respaldo")
        case .ajustes: return Textos.t("nav_ajustes")
        case .ayuda: return Textos.t("nav_ayuda")
        }
    }

    public var iconoSistema: String {
        switch self {
        case .inicio: return "chart.bar.xaxis"
        case .venta: return "cart.fill"
        case .turno: return "banknote.fill"
        case .inventario: return "shippingbox.fill"
        case .productos: return "cube.box.fill"
        case .insumos: return "scalemass.fill"
        case .servicios: return "wrench.and.screwdriver.fill"
        case .precios: return "tag.fill"
        case .registros: return "list.bullet.rectangle.portrait.fill"
        case .pagoElectronico: return "qrcode"
        case .locales: return "storefront.fill"
        case .empleados: return "person.2.fill"
        case .perfil: return "person.crop.circle.fill"
        case .licencia: return "checkmark.seal.fill"
        case .respaldo: return "externaldrive.fill.badge.checkmark"
        case .ajustes: return "gearshape.fill"
        case .ayuda: return "questionmark.circle.fill"
        }
    }

    public var seccion: String {
        switch self {
        case .inicio, .venta, .turno:
            return "Operación"
        case .inventario, .productos, .insumos, .servicios, .precios:
            return "Catálogo"
        case .registros, .pagoElectronico, .locales, .empleados, .perfil:
            return "Gestión"
        case .licencia, .respaldo, .ajustes, .ayuda:
            return "Sistema"
        }
    }
}

public struct ErrorUi: Sendable, Hashable {
    public let code: String
    public let categoria: String
    public let mensaje: String
    public let reintentable: Bool

    public init(code: String, categoria: String, mensaje: String, reintentable: Bool = false) {
        self.code = code
        self.categoria = categoria
        self.mensaje = mensaje
        self.reintentable = reintentable
    }
}

public struct ExcepcionNucleoUi: Error, Sendable, Hashable, LocalizedError {
    public let error: ErrorUi

    public init(error: ErrorUi) {
        self.error = error
    }

    public var errorDescription: String? {
        "[\(error.code)] \(error.mensaje)"
    }
}

public struct InfoUi: Sendable, Hashable {
    public let version: String
    public let versionEsquema: Int
    public let rol: RolUi
    public let modoUso: ModoUsoUi
    public let cerrado: Bool
    public let zonaHoraria: String
    public let modoDesarrolloDisponible: Bool
    public let resumenDispositivo: String
    public let localAsignadoId: String?
    public let rolPersistido: Bool
    public let accesoRevocado: Bool
    public let accesoRevocadoEnMs: Int64?

    public init(
        version: String,
        versionEsquema: Int,
        rol: RolUi,
        modoUso: ModoUsoUi,
        cerrado: Bool,
        zonaHoraria: String,
        modoDesarrolloDisponible: Bool,
        resumenDispositivo: String,
        localAsignadoId: String? = nil,
        rolPersistido: Bool = false,
        accesoRevocado: Bool = false,
        accesoRevocadoEnMs: Int64? = nil
    ) {
        self.version = version
        self.versionEsquema = versionEsquema
        self.rol = rol
        self.modoUso = modoUso
        self.cerrado = cerrado
        self.zonaHoraria = zonaHoraria
        self.modoDesarrolloDisponible = modoDesarrolloDisponible
        self.resumenDispositivo = resumenDispositivo
        self.localAsignadoId = localAsignadoId
        self.rolPersistido = rolPersistido
        self.accesoRevocado = accesoRevocado
        self.accesoRevocadoEnMs = accesoRevocadoEnMs
    }
}

public struct VinculacionUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let rol: RolUi
    public let nombreEmpleado: String
    public let localId: String
    public let localNombre: String
    public let dispositivoId: String
    public let clavePublicaHex: String
    public let creadoEnMs: Int64
    public let revocadaEnMs: Int64?
    public let activa: Bool

    public init(
        id: String,
        rol: RolUi,
        nombreEmpleado: String,
        localId: String,
        localNombre: String,
        dispositivoId: String,
        clavePublicaHex: String,
        creadoEnMs: Int64,
        revocadaEnMs: Int64?,
        activa: Bool
    ) {
        self.id = id
        self.rol = rol
        self.nombreEmpleado = nombreEmpleado
        self.localId = localId
        self.localNombre = localNombre
        self.dispositivoId = dispositivoId
        self.clavePublicaHex = clavePublicaHex
        self.creadoEnMs = creadoEnMs
        self.revocadaEnMs = revocadaEnMs
        self.activa = activa
    }
}

public struct LocalUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let nombre: String
    public let direccion: String?
    public let activo: Bool
    public let creadoEnMs: Int64

    public init(id: String, nombre: String, direccion: String?, activo: Bool, creadoEnMs: Int64) {
        self.id = id
        self.nombre = nombre
        self.direccion = direccion
        self.activo = activo
        self.creadoEnMs = creadoEnMs
    }
}

public enum SeleccionLocalUi: Sendable, Hashable {
    case unico(localId: String)
    case todosLosLocales
}

public struct ResumenLocalUi: Sendable, Hashable, Identifiable {
    public var id: String { localId }
    public let localId: String
    public let nombre: String
    public let activo: Bool
    public let ventasTotalCentavos: Int64
    public let ventasEfectivoCentavos: Int64
    public let ventasTransferenciaCentavos: Int64
    public let cantidadVentas: Int64
    public let productosActivos: Int64
    public let stockTotalMilesimas: Int64
    public let valorInventarioCostoCentavos: Int64
    public let valorInventarioVentaCentavos: Int64
    public let tieneTurnoAbierto: Bool

    public init(
        localId: String,
        nombre: String,
        activo: Bool,
        ventasTotalCentavos: Int64,
        ventasEfectivoCentavos: Int64,
        ventasTransferenciaCentavos: Int64,
        cantidadVentas: Int64,
        productosActivos: Int64,
        stockTotalMilesimas: Int64,
        valorInventarioCostoCentavos: Int64,
        valorInventarioVentaCentavos: Int64,
        tieneTurnoAbierto: Bool
    ) {
        self.localId = localId
        self.nombre = nombre
        self.activo = activo
        self.ventasTotalCentavos = ventasTotalCentavos
        self.ventasEfectivoCentavos = ventasEfectivoCentavos
        self.ventasTransferenciaCentavos = ventasTransferenciaCentavos
        self.cantidadVentas = cantidadVentas
        self.productosActivos = productosActivos
        self.stockTotalMilesimas = stockTotalMilesimas
        self.valorInventarioCostoCentavos = valorInventarioCostoCentavos
        self.valorInventarioVentaCentavos = valorInventarioVentaCentavos
        self.tieneTurnoAbierto = tieneTurnoAbierto
    }
}

public struct ConsolidadoUi: Sendable, Hashable {
    public let ventasTotalCentavos: Int64
    public let ventasEfectivoCentavos: Int64
    public let ventasTransferenciaCentavos: Int64
    public let cantidadVentas: Int64
    public let productosActivos: Int64
    public let stockTotalMilesimas: Int64
    public let valorInventarioCostoCentavos: Int64
    public let valorInventarioVentaCentavos: Int64
    public let turnosAbiertos: Int64
    public let porLocal: [ResumenLocalUi]

    public init(
        ventasTotalCentavos: Int64,
        ventasEfectivoCentavos: Int64,
        ventasTransferenciaCentavos: Int64,
        cantidadVentas: Int64,
        productosActivos: Int64,
        stockTotalMilesimas: Int64,
        valorInventarioCostoCentavos: Int64,
        valorInventarioVentaCentavos: Int64,
        turnosAbiertos: Int64,
        porLocal: [ResumenLocalUi]
    ) {
        self.ventasTotalCentavos = ventasTotalCentavos
        self.ventasEfectivoCentavos = ventasEfectivoCentavos
        self.ventasTransferenciaCentavos = ventasTransferenciaCentavos
        self.cantidadVentas = cantidadVentas
        self.productosActivos = productosActivos
        self.stockTotalMilesimas = stockTotalMilesimas
        self.valorInventarioCostoCentavos = valorInventarioCostoCentavos
        self.valorInventarioVentaCentavos = valorInventarioVentaCentavos
        self.turnosAbiertos = turnosAbiertos
        self.porLocal = porLocal
    }
}

public struct ProductoUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let localId: String
    public let categoria: String
    public let nombre: String
    public let codigoBarras: String?
    public let precioCostoCentavos: Int64
    public let precioVentaCentavos: Int64
    public let cantidadMilesimas: Int64
    public let activo: Bool
    public let creadoEnMs: Int64

    public init(
        id: String,
        localId: String,
        categoria: String,
        nombre: String,
        codigoBarras: String?,
        precioCostoCentavos: Int64,
        precioVentaCentavos: Int64,
        cantidadMilesimas: Int64,
        activo: Bool,
        creadoEnMs: Int64
    ) {
        self.id = id
        self.localId = localId
        self.categoria = categoria
        self.nombre = nombre
        self.codigoBarras = codigoBarras
        self.precioCostoCentavos = precioCostoCentavos
        self.precioVentaCentavos = precioVentaCentavos
        self.cantidadMilesimas = cantidadMilesimas
        self.activo = activo
        self.creadoEnMs = creadoEnMs
    }
}

public struct ResultadoProductoUi: Sendable, Hashable {
    public let producto: ProductoUi
    public let advertencias: [String]

    public init(producto: ProductoUi, advertencias: [String]) {
        self.producto = producto
        self.advertencias = advertencias
    }
}

public struct InsumoUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let localId: String
    public let nombre: String
    public let unidad: String
    public let costoCentavos: Int64
    public let cantidadMilesimas: Int64
    public let activo: Bool

    public init(
        id: String,
        localId: String,
        nombre: String,
        unidad: String,
        costoCentavos: Int64,
        cantidadMilesimas: Int64,
        activo: Bool
    ) {
        self.id = id
        self.localId = localId
        self.nombre = nombre
        self.unidad = unidad
        self.costoCentavos = costoCentavos
        self.cantidadMilesimas = cantidadMilesimas
        self.activo = activo
    }
}

public struct ServicioUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let localId: String
    public let nombre: String
    public let precioCentavos: Int64
    public let activo: Bool

    public init(id: String, localId: String, nombre: String, precioCentavos: Int64, activo: Bool) {
        self.id = id
        self.localId = localId
        self.nombre = nombre
        self.precioCentavos = precioCentavos
        self.activo = activo
    }
}

public struct PrecioHistoricoUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let localId: String
    public let productoId: String
    public let precioCentavos: Int64
    public let vigenteDesdeMs: Int64

    public init(id: String, localId: String, productoId: String, precioCentavos: Int64, vigenteDesdeMs: Int64) {
        self.id = id
        self.localId = localId
        self.productoId = productoId
        self.precioCentavos = precioCentavos
        self.vigenteDesdeMs = vigenteDesdeMs
    }
}

public struct DenominacionConteoUi: Sendable, Hashable, Identifiable {
    public var id: Int64 { pesos }
    public let pesos: Int64
    public let cantidad: Int

    public init(pesos: Int64, cantidad: Int) {
        self.pesos = pesos
        self.cantidad = cantidad
    }
}

public struct TurnoUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let localId: String
    public let estado: EstadoTurnoUi
    public let abiertoEnMs: Int64
    public let abiertoPor: String
    public let cerradoEnMs: Int64?
    public let cerradoPor: String?
    public let fondoInicialCentavos: Int64
    public let totalContadoCentavos: Int64?
    public let efectivoEsperadoCentavos: Int64?

    public init(
        id: String,
        localId: String,
        estado: EstadoTurnoUi,
        abiertoEnMs: Int64,
        abiertoPor: String,
        cerradoEnMs: Int64?,
        cerradoPor: String?,
        fondoInicialCentavos: Int64,
        totalContadoCentavos: Int64?,
        efectivoEsperadoCentavos: Int64?
    ) {
        self.id = id
        self.localId = localId
        self.estado = estado
        self.abiertoEnMs = abiertoEnMs
        self.abiertoPor = abiertoPor
        self.cerradoEnMs = cerradoEnMs
        self.cerradoPor = cerradoPor
        self.fondoInicialCentavos = fondoInicialCentavos
        self.totalContadoCentavos = totalContadoCentavos
        self.efectivoEsperadoCentavos = efectivoEsperadoCentavos
    }
}

public enum MetodoPagoUi: Sendable, Hashable {
    case efectivo
    case transferencia(numeroTransaccion: String, canal: String?, telefonoOrigen: String?)
}

public struct DetalleVentaUi: Sendable, Hashable, Identifiable {
    public var id: String { "\(productoId)-\(cantidadMilesimas)-\(subtotalCentavos)" }
    public let productoId: String
    public let nombre: String
    public let categoria: String
    public let cantidadMilesimas: Int64
    public let precioUnitarioCentavos: Int64
    public let subtotalCentavos: Int64

    public init(
        productoId: String,
        nombre: String,
        categoria: String,
        cantidadMilesimas: Int64,
        precioUnitarioCentavos: Int64,
        subtotalCentavos: Int64
    ) {
        self.productoId = productoId
        self.nombre = nombre
        self.categoria = categoria
        self.cantidadMilesimas = cantidadMilesimas
        self.precioUnitarioCentavos = precioUnitarioCentavos
        self.subtotalCentavos = subtotalCentavos
    }
}

public struct VentaUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let operacionId: String
    public let localId: String
    public let turnoId: String
    public let fechaMs: Int64
    public let metodoPago: MetodoPagoUi
    public let totalCentavos: Int64
    public let gananciaBrutaCentavos: Int64
    public let clienteFijoId: String?
    public let vendedor: String
    public let detalles: [DetalleVentaUi]

    public init(
        id: String,
        operacionId: String,
        localId: String,
        turnoId: String,
        fechaMs: Int64,
        metodoPago: MetodoPagoUi,
        totalCentavos: Int64,
        gananciaBrutaCentavos: Int64,
        clienteFijoId: String?,
        vendedor: String,
        detalles: [DetalleVentaUi]
    ) {
        self.id = id
        self.operacionId = operacionId
        self.localId = localId
        self.turnoId = turnoId
        self.fechaMs = fechaMs
        self.metodoPago = metodoPago
        self.totalCentavos = totalCentavos
        self.gananciaBrutaCentavos = gananciaBrutaCentavos
        self.clienteFijoId = clienteFijoId
        self.vendedor = vendedor
        self.detalles = detalles
    }
}

public struct ClienteUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let localId: String
    public let nombre: String
    public let ci: String
    public let telefono: String?
    public let activo: Bool

    public init(id: String, localId: String, nombre: String, ci: String, telefono: String?, activo: Bool) {
        self.id = id
        self.localId = localId
        self.nombre = nombre
        self.ci = ci
        self.telefono = telefono
        self.activo = activo
    }
}

public struct PerfilUi: Sendable, Hashable {
    public let nombre: String
    public let apellidos: String
    public let ci: String?
    public let telefono: String?
    public let nombreNegocio: String
    public let logoPath: String?
    public let tarjetaPagoId: String?
    public let telefonoPagoId: String?
    public let rol: RolUi
    public let modoUso: ModoUsoUi

    public init(
        nombre: String,
        apellidos: String,
        ci: String?,
        telefono: String?,
        nombreNegocio: String,
        logoPath: String?,
        tarjetaPagoId: String?,
        telefonoPagoId: String?,
        rol: RolUi,
        modoUso: ModoUsoUi
    ) {
        self.nombre = nombre
        self.apellidos = apellidos
        self.ci = ci
        self.telefono = telefono
        self.nombreNegocio = nombreNegocio
        self.logoPath = logoPath
        self.tarjetaPagoId = tarjetaPagoId
        self.telefonoPagoId = telefonoPagoId
        self.rol = rol
        self.modoUso = modoUso
    }
}

public struct TarjetaUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let localId: String
    public let numeroEnmascarado: String
    public let etiqueta: String

    public init(id: String, localId: String, numeroEnmascarado: String, etiqueta: String) {
        self.id = id
        self.localId = localId
        self.numeroEnmascarado = numeroEnmascarado
        self.etiqueta = etiqueta
    }
}

public struct TelefonoUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let localId: String
    public let numero: String
    public let etiqueta: String

    public init(id: String, localId: String, numero: String, etiqueta: String) {
        self.id = id
        self.localId = localId
        self.numero = numero
        self.etiqueta = etiqueta
    }
}

public enum LicenciaUi: Sendable, Hashable {
    case trial(diasRestantes: Int, venceMs: Int64, bloquea: Bool)
    case trialExpired(vencioEnMs: Int64, bloquea: Bool)
    case active(tipo: TipoLicenciaUi, venceMs: Int64, licId: String, huellaEmisor: String, bloquea: Bool)
    case expired(tipo: TipoLicenciaUi, vencioEnMs: Int64, licId: String, bloquea: Bool)
    case perpetual(licId: String, huellaEmisor: String)
    case rejected(motivo: String, bloquea: Bool)
    case none(bloquea: Bool)

    public var bloquea: Bool {
        switch self {
        case let .trial(_, _, bloquea): return bloquea
        case let .trialExpired(_, bloquea): return bloquea
        case let .active(_, _, _, _, bloquea): return bloquea
        case let .expired(_, _, _, bloquea): return bloquea
        case .perpetual: return false
        case let .rejected(_, bloquea): return bloquea
        case let .none(bloquea): return bloquea
        }
    }

    public var resumenCorto: String {
        switch self {
        case let .trial(dias, _, _):
            return Textos.f("licencia_trial_dias", "\(dias)")
        case .trialExpired:
            return Textos.t("licencia_trial_vencida")
        case let .active(_, venceMs, _, _, _):
            return Textos.f("licencia_activa", FormatoCup.formatearFecha(epochMs: venceMs))
        case .expired:
            return Textos.t("licencia_vencida")
        case .perpetual:
            return Textos.t("licencia_perpetua")
        case let .rejected(motivo, _):
            return motivo.isEmpty ? Textos.t("licencia_rechazada") : motivo
        case .none:
            return "Sin licencia activada"
        }
    }
}

public struct RespaldoUi: Sendable, Hashable {
    public let nombreArchivo: String
    public let mensaje: String
    public let bytesTotales: Int64
    public let cantidadLocales: Int64
    public let advertencias: [String]

    public init(
        nombreArchivo: String,
        mensaje: String,
        bytesTotales: Int64,
        cantidadLocales: Int64,
        advertencias: [String]
    ) {
        self.nombreArchivo = nombreArchivo
        self.mensaje = mensaje
        self.bytesTotales = bytesTotales
        self.cantidadLocales = cantidadLocales
        self.advertencias = advertencias
    }
}

public struct AuditoriaUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let entidad: String
    public let entidadId: String
    public let localId: String
    public let accion: String
    public let fechaMs: Int64
    public let autor: String

    public init(
        id: String,
        entidad: String,
        entidadId: String,
        localId: String,
        accion: String,
        fechaMs: Int64,
        autor: String
    ) {
        self.id = id
        self.entidad = entidad
        self.entidadId = entidadId
        self.localId = localId
        self.accion = accion
        self.fechaMs = fechaMs
        self.autor = autor
    }
}

public struct ItemCarritoUi: Sendable, Hashable, Identifiable {
    public var id: String { productoId }
    public let productoId: String
    public let nombre: String
    public let categoria: String
    public let precioUnitarioCentavos: Int64
    public let precioCostoCentavos: Int64
    public let cantidadMilesimas: Int64
    public let stockDisponibleMilesimas: Int64

    public init(
        productoId: String,
        nombre: String,
        categoria: String,
        precioUnitarioCentavos: Int64,
        precioCostoCentavos: Int64,
        cantidadMilesimas: Int64,
        stockDisponibleMilesimas: Int64
    ) {
        self.productoId = productoId
        self.nombre = nombre
        self.categoria = categoria
        self.precioUnitarioCentavos = precioUnitarioCentavos
        self.precioCostoCentavos = precioCostoCentavos
        self.cantidadMilesimas = cantidadMilesimas
        self.stockDisponibleMilesimas = stockDisponibleMilesimas
    }

    public var subtotalCentavos: Int64 {
        FormatoCup.multiplicarPorMilesimas(precioCentavos: precioUnitarioCentavos, cantidadMilesimas: cantidadMilesimas)
    }
}

public struct OrdenRetenidaUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let etiqueta: String
    public let localId: String
    public let items: [ItemCarritoUi]
    public let clienteFijoId: String?

    public init(id: String, etiqueta: String, localId: String, items: [ItemCarritoUi], clienteFijoId: String?) {
        self.id = id
        self.etiqueta = etiqueta
        self.localId = localId
        self.items = items
        self.clienteFijoId = clienteFijoId
    }
}

public struct ToastUi: Sendable, Hashable, Identifiable {
    public let id: String
    public let nivel: NivelToast
    public let titulo: String
    public let detalle: String?
    public let codigo: String?
    public let persistente: Bool

    public init(
        id: String = UUID().uuidString,
        nivel: NivelToast,
        titulo: String,
        detalle: String? = nil,
        codigo: String? = nil,
        persistente: Bool? = nil
    ) {
        self.id = id
        self.nivel = nivel
        self.titulo = titulo
        self.detalle = detalle
        self.codigo = codigo
        self.persistente = persistente ?? (nivel == .error || nivel == .advertencia)
    }
}

public struct SerieMensualUi: Sendable, Hashable, Identifiable {
    public var id: String { anioMes }
    public let etiqueta: String
    public let anioMes: String
    public let ventasCentavos: Int64
    public let cantidadVentas: Int

    public init(etiqueta: String, anioMes: String, ventasCentavos: Int64, cantidadVentas: Int) {
        self.etiqueta = etiqueta
        self.anioMes = anioMes
        self.ventasCentavos = ventasCentavos
        self.cantidadVentas = cantidadVentas
    }
}

public enum EstadoCarga<Valor: Sendable>: Sendable {
    case cargando
    case listo(Valor)
    case error(ErrorUi)
}
