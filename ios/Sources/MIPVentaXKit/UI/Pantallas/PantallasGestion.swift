// MOD-09 Registros, MOD-10 Perfil, MOD-11 Pago electrónico, y Locales (solo Principal).
import SwiftUI

// MARK: - MOD-09: Registros (Ventas, Auditoría y Clientes fijos)

public struct PantallaRegistros: View {
    @Environment(\.colorScheme) private var colorScheme
    @ObservedObject private var estado: AppEstado

    @State private var seccion = "Ventas"
    @State private var cliNombre = ""
    @State private var cliCi = ""
    @State private var cliTel = ""

    public init(estado: AppEstado) {
        self.estado = estado
    }

    public var body: some View {
        let paleta = MIPVentaXTheme.paleta(para: colorScheme)
        ScrollView {
            VStack(alignment: .leading, spacing: MIPVentaXEspaciado.md) {
                HStack(spacing: MIPVentaXEspaciado.xs) {
                    ForEach(["Ventas", "Auditoría", "Clientes"], id: \.self) { tab in
                        ChipFiltro(tab, seleccionado: seccion == tab) {
                            seccion = tab
                        }
                    }
                }

                switch seccion {
                case "Auditoría":
                    TarjetaSeccion(titulo: "Bitácora inmutable (\(estado.auditoria.count))") {
                        if estado.auditoria.isEmpty {
                            VistaEstadoVacio(
                                icono: "doc.text.magnifyingglass",
                                titulo: "Sin eventos de auditoría",
                                descripcion: "Cada operación relevante se registra automáticamente."
                            )
                        } else {
                            ForEach(estado.auditoria) { ev in
                                VStack(alignment: .leading, spacing: 2) {
                                    HStack {
                                        Text("\(ev.entidad.capitalized) · \(ev.accion)")
                                            .font(.subheadline.weight(.semibold))
                                        Spacer()
                                        Text(FormatoCup.formatearFechaHora(epochMs: ev.fechaMs))
                                            .font(.caption2)
                                            .foregroundStyle(paleta.textoApagado)
                                    }
                                    Text("Autor: \(ev.autor) · ID: \(ev.entidadId.prefix(8))")
                                        .font(.caption)
                                        .foregroundStyle(paleta.textoSecundario)
                                }
                                if ev.id != estado.auditoria.last?.id { Divider() }
                            }
                        }
                    }
                case "Clientes":
                    TarjetaSeccion(titulo: "Registrar cliente fijo") {
                        CampoTextoEstilizado("Nombre completo", placeholder: "Ej. Carlos Pérez", texto: $cliNombre)
                        CampoTextoEstilizado(
                            Textos.t("cliente_ci_etiqueta"),
                            placeholder: Textos.t("cliente_ci_ejemplo"),
                            texto: $cliCi
                        )
                        CampoTextoEstilizado("Teléfono (opcional)", placeholder: Textos.t("cliente_telefono_ejemplo"), texto: $cliTel)
                        BotonPrimario(Textos.t("accion_agregar"), icono: "person.badge.plus", cargando: estado.mutando) {
                            Task {
                                if await estado.crearCliente(nombre: cliNombre, ci: cliCi, telefono: cliTel) {
                                    cliNombre = ""
                                    cliCi = ""
                                    cliTel = ""
                                }
                            }
                        }
                    }
                    TarjetaSeccion(titulo: "Clientes fijos (\(estado.clientes.count))") {
                        if estado.clientes.isEmpty {
                            VistaEstadoVacio(
                                icono: "person.2",
                                titulo: "Sin clientes registrados",
                                descripcion: "Valida carné de identidad cubano de 11 dígitos sin conexión."
                            )
                        } else {
                            ForEach(estado.clientes) { c in
                                HStack {
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(c.nombre).font(.subheadline.weight(.semibold))
                                        Text("CI: \(c.ci)\(c.telefono.map { " · \($0)" } ?? "")")
                                            .font(.caption.monospacedDigit())
                                            .foregroundStyle(paleta.textoSecundario)
                                    }
                                    Spacer()
                                    InsigniaEstado(c.activo ? "Activo" : "Inactivo", tono: c.activo ? .exito : .neutro)
                                }
                                if c.id != estado.clientes.last?.id { Divider() }
                            }
                        }
                    }
                default:
                    TarjetaSeccion(titulo: "Ventas registradas (\(estado.ventas.count))") {
                        if estado.ventas.isEmpty {
                            VistaEstadoVacio(
                                icono: "receipt",
                                titulo: "Todavía no hay ventas",
                                descripcion: "Las ventas cobradas desde el POS aparecerán aquí."
                            )
                        } else {
                            ForEach(estado.ventas) { v in
                                VStack(alignment: .leading, spacing: 4) {
                                    HStack {
                                        Text(FormatoCup.formatear(v.totalCentavos))
                                            .font(.headline.monospacedDigit())
                                        Spacer()
                                        switch v.metodoPago {
                                        case .efectivo:
                                            InsigniaEstado("Efectivo", tono: .exito)
                                        case let .transferencia(num, canal, _):
                                            InsigniaEstado("\(canal ?? "Transf.") \(num)", tono: .info)
                                        }
                                    }
                                    Text("\(FormatoCup.formatearFechaHora(epochMs: v.fechaMs)) · \(v.vendedor) · \(v.detalles.count) línea(s)")
                                        .font(.caption)
                                        .foregroundStyle(paleta.textoSecundario)
                                    Text("Ganancia bruta: \(FormatoCup.formatear(v.gananciaBrutaCentavos))")
                                        .font(.caption.monospacedDigit())
                                        .foregroundStyle(paleta.textoApagado)
                                }
                                if v.id != estado.ventas.last?.id { Divider() }
                            }
                        }
                    }
                }
            }
            .padding(MIPVentaXEspaciado.md)
        }
        .background(paleta.fondo)
        .navigationTitle(Textos.t("nav_registros"))
    }
}

// MARK: - MOD-10: Perfil del negocio

public struct PantallaPerfil: View {
    @Environment(\.colorScheme) private var colorScheme
    @ObservedObject private var estado: AppEstado

    @State private var nombreNegocio = ""
    @State private var nombre = ""
    @State private var apellidos = ""
    @State private var ci = ""
    @State private var telefono = ""

    public init(estado: AppEstado) {
        self.estado = estado
    }

    public var body: some View {
        let paleta = MIPVentaXTheme.paleta(para: colorScheme)
        ScrollView {
            VStack(alignment: .leading, spacing: MIPVentaXEspaciado.md) {
                TarjetaSeccion(
                    titulo: "Perfil del negocio",
                    subtitulo: estado.esPrincipal ? "Información del titular y punto de venta" : "Solo lectura en dispositivo secundario"
                ) {
                    CampoTextoEstilizado("Nombre del negocio", placeholder: "Ej. Cafetería El Parque", texto: $nombreNegocio)
                        .disabled(!estado.esPrincipal)
                    CampoTextoEstilizado("Nombre del titular", placeholder: "Ej. Ana", texto: $nombre)
                        .disabled(!estado.esPrincipal)
                    CampoTextoEstilizado("Apellidos", placeholder: "Ej. García López", texto: $apellidos)
                        .disabled(!estado.esPrincipal)
                    CampoTextoEstilizado("Carné de identidad (opcional)", placeholder: Textos.t("cliente_ci_ejemplo"), texto: $ci)
                        .disabled(!estado.esPrincipal)
                    CampoTextoEstilizado("Teléfono (opcional)", placeholder: Textos.t("cliente_telefono_ejemplo"), texto: $telefono)
                        .disabled(!estado.esPrincipal)

                    if estado.esPrincipal {
                        BotonPrimario(Textos.t("accion_guardar"), icono: "checkmark.circle.fill", cargando: estado.mutando) {
                            let nuevo = PerfilUi(
                                nombre: nombre.trimmingCharacters(in: .whitespacesAndNewlines),
                                apellidos: apellidos.trimmingCharacters(in: .whitespacesAndNewlines),
                                ci: ci.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? nil : ci.trimmingCharacters(in: .whitespacesAndNewlines),
                                telefono: telefono.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? nil : telefono.trimmingCharacters(in: .whitespacesAndNewlines),
                                nombreNegocio: nombreNegocio.trimmingCharacters(in: .whitespacesAndNewlines),
                                logoPath: estado.perfil?.logoPath,
                                tarjetaPagoId: estado.perfil?.tarjetaPagoId,
                                telefonoPagoId: estado.perfil?.telefonoPagoId,
                                rol: estado.info?.rol ?? .principal,
                                modoUso: estado.info?.modoUso ?? .monoUsuario
                            )
                            Task { _ = await estado.guardarPerfil(nuevo) }
                        }
                    }
                }
            }
            .padding(MIPVentaXEspaciado.md)
        }
        .background(paleta.fondo)
        .navigationTitle(Textos.t("nav_perfil"))
        .onAppear {
            if let p = estado.perfil {
                nombreNegocio = p.nombreNegocio
                nombre = p.nombre
                apellidos = p.apellidos
                ci = p.ci ?? ""
                telefono = p.telefono ?? ""
            }
        }
    }
}

// MARK: - MOD-11: Pago electrónico offline (QR + SMS Cuba)

public struct PantallaPagoElectronico: View {
    @Environment(\.colorScheme) private var colorScheme
    @ObservedObject private var estado: AppEstado

    @State private var numTarjeta = ""
    @State private var etqTarjeta = "Principal CUP"
    @State private var numTel = ""
    @State private var etqTel = "Transfermóvil"
    @State private var montoQrTexto = ""
    @State private var smsPrueba = ""

    public init(estado: AppEstado) {
        self.estado = estado
    }

    private var payloadQr: String {
        let tarjeta = estado.tarjetas.first?.numeroEnmascarado ?? "SIN-TARJETA"
        let tel = estado.telefonos.first?.numero ?? "SIN-TEL"
        let monto = FormatoCup.parsear(montoQrTexto).map { FormatoCup.formatear($0, conSufijo: false) } ?? "0.00"
        return "TRANSFERMOVIL_ETECSA,TRANSFERENCIA,\(tarjeta),\(tel),\(monto)"
    }

    public var body: some View {
        let paleta = MIPVentaXTheme.paleta(para: colorScheme)
        ScrollView {
            VStack(alignment: .leading, spacing: MIPVentaXEspaciado.md) {
                TarjetaSeccion(
                    titulo: "QR de cobro sin conexión",
                    subtitulo: "Patrón 21×21 determinista local (sin servicios externos)"
                ) {
                    CampoTextoEstilizado("Importe sugerido (CUP, opcional)", placeholder: "250.00", texto: $montoQrTexto, decimal: true)
                    HStack {
                        Spacer()
                        MatrizQrView(contenido: payloadQr, lado: 196)
                        Spacer()
                    }
                    Text(payloadQr)
                        .font(.caption.monospaced())
                        .foregroundStyle(paleta.textoSecundario)
                        .frame(maxWidth: .infinity, alignment: .center)
                }

                if estado.esPrincipal {
                    TarjetaSeccion(titulo: "Tarjetas de cobro (\(estado.tarjetas.count))") {
                        CampoTextoEstilizado("Número de tarjeta (16 dígitos)", placeholder: "9205069912345678", texto: $numTarjeta)
                        CampoTextoEstilizado("Etiqueta", placeholder: "BPA / Bandec / Metropolitano", texto: $etqTarjeta)
                        BotonSecundario("Guardar tarjeta", icono: "creditcard.fill", expandir: true) {
                            Task {
                                if await estado.guardarTarjeta(numero: numTarjeta, etiqueta: etqTarjeta) {
                                    numTarjeta = ""
                                }
                            }
                        }
                        ForEach(estado.tarjetas) { t in
                            HStack {
                                Text(t.etiqueta).font(.subheadline.weight(.semibold))
                                Spacer()
                                Text(t.numeroEnmascarado).font(.subheadline.monospaced())
                            }
                        }
                    }

                    TarjetaSeccion(titulo: "Teléfonos de confirmación (\(estado.telefonos.count))") {
                        CampoTextoEstilizado("Teléfono cubano", placeholder: "51234567", texto: $numTel)
                        CampoTextoEstilizado("Etiqueta", placeholder: "Transfermóvil", texto: $etqTel)
                        BotonSecundario("Guardar teléfono", icono: "phone.fill", expandir: true) {
                            Task {
                                if await estado.guardarTelefono(numero: numTel, etiqueta: etqTel) {
                                    numTel = ""
                                }
                            }
                        }
                        ForEach(estado.telefonos) { t in
                            HStack {
                                Text(t.etiqueta).font(.subheadline.weight(.semibold))
                                Spacer()
                                Text(t.numero).font(.subheadline.monospaced())
                            }
                        }
                    }
                }

                TarjetaSeccion(titulo: "Probador offline de SMS (Cuba)") {
                    CampoTextoEstilizado(
                        "Texto del SMS recibido",
                        placeholder: "Pega un SMS de Transfermóvil o EnZona",
                        texto: $smsPrueba
                    )
                    let res = FormatoCup.extraerDatosSmsCuba(smsPrueba)
                    if !smsPrueba.isEmpty {
                        HStack(spacing: MIPVentaXEspaciado.xs) {
                            InsigniaEstado("Canal: \(res.canal ?? "—")", tono: .info)
                            InsigniaEstado("ID: \(res.numero ?? "—")", tono: res.numero != nil ? .exito : .advertencia)
                            if let tel = res.telefono {
                                InsigniaEstado("Tel: \(tel)", tono: .neutro)
                            }
                        }
                    }
                }
            }
            .padding(MIPVentaXEspaciado.md)
        }
        .background(paleta.fondo)
        .navigationTitle(Textos.t("nav_pago_electronico"))
    }
}

// MARK: - Locales (solo Principal)

public struct PantallaLocales: View {
    @Environment(\.colorScheme) private var colorScheme
    @ObservedObject private var estado: AppEstado

    @State private var nombre = ""
    @State private var direccion = ""

    public init(estado: AppEstado) {
        self.estado = estado
    }

    public var body: some View {
        let paleta = MIPVentaXTheme.paleta(para: colorScheme)
        ScrollView {
            VStack(alignment: .leading, spacing: MIPVentaXEspaciado.md) {
                if !estado.esPrincipal {
                    BannerAviso(
                        titulo: "Solo dispositivo principal",
                        detalle: Textos.f("error_permiso_denegado", RolUi.secundaria.etiqueta),
                        icono: "lock.fill",
                        tono: .advertencia
                    )
                } else {
                    TarjetaSeccion(titulo: "Crear nuevo local") {
                        CampoTextoEstilizado("Nombre del local", placeholder: "Ej. Sucursal Playa", texto: $nombre)
                        CampoTextoEstilizado("Dirección (opcional)", placeholder: "Ej. 5ta Ave #1204", texto: $direccion)
                        BotonPrimario(Textos.t("accion_agregar"), icono: "storefront.fill", cargando: estado.mutando) {
                            Task {
                                if await estado.crearLocal(nombre: nombre, direccion: direccion) {
                                    nombre = ""
                                    direccion = ""
                                }
                            }
                        }
                    }

                    TarjetaSeccion(titulo: "Locales (\(estado.locales.count))") {
                        ForEach(estado.locales) { loc in
                            HStack {
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(loc.nombre).font(.subheadline.weight(.semibold))
                                    if let dir = loc.direccion, !dir.isEmpty {
                                        Text(dir).font(.caption).foregroundStyle(paleta.textoSecundario)
                                    }
                                }
                                Spacer()
                                if loc.activo {
                                    BotonSecundario("Activar") {
                                        Task { await estado.seleccionarLocal(.unico(localId: loc.id)) }
                                    }
                                    if estado.locales.filter(\.activo).count > 1 {
                                        BotonSecundario("Baja", tono: .error) {
                                            Task { _ = await estado.desactivarLocal(localId: loc.id) }
                                        }
                                    }
                                } else {
                                    InsigniaEstado("Inactivo", tono: .neutro)
                                }
                            }
                            if loc.id != estado.locales.last?.id { Divider() }
                        }
                    }
                }
            }
            .padding(MIPVentaXEspaciado.md)
        }
        .background(paleta.fondo)
        .navigationTitle(Textos.t("nav_locales"))
    }
}
