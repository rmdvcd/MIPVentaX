// MOD-12 Licencia, MOD-13 Respaldo, MOD-16 Ajustes, UI-08 Onboarding, UI-09 Ayuda (UI-05..09, SEC-05).
import SwiftUI
import UniformTypeIdentifiers

public struct DocumentoRespaldoTemporal: FileDocument {
    public static var readableContentTypes: [UTType] { [.data] }
    public var datos: Data

    public init(datos: Data = Data()) {
        self.datos = datos
    }

    public init(configuration: ReadConfiguration) throws {
        self.datos = configuration.file.regularFileContents ?? Data()
    }

    public func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: datos)
    }
}

// MARK: - MOD-12 / UI-05: Licencia (solo Principal)

public struct PantallaLicencia: View {
    @Environment(\.colorScheme) private var colorScheme
    @ObservedObject private var estado: AppEstado
    @State private var codigoLicencia = ""

    public init(estado: AppEstado) {
        self.estado = estado
    }

    private var tonoLicencia: TonoInsignia {
        switch estado.licencia {
        case .perpetual, .active: return .exito
        case let .trial(dias, _, _): return dias <= 3 ? .advertencia : .info
        case .trialExpired, .expired, .rejected, .none: return .error
        }
    }

    public var body: some View {
        let paleta = MIPVentaXTheme.paleta(para: colorScheme)
        ScrollView {
            VStack(alignment: .leading, spacing: MIPVentaXEspaciado.md) {
                if !estado.esPrincipal {
                    BannerAviso(
                        titulo: "Solo dispositivo principal",
                        detalle: "La licencia del dispositivo principal cubre todas las secundarias vinculadas.",
                        icono: "checkmark.seal.fill",
                        tono: .info
                    )
                } else {
                    TarjetaSeccion(
                        titulo: "Estado de la licencia",
                        subtitulo: "Verificación criptográfica sin conexión en el núcleo Rust"
                    ) {
                        InsigniaEstado(estado.licencia.resumenCorto, icono: "checkmark.seal.fill", tono: tonoLicencia)
                            .accessibilityIdentifier("badge-estado-licencia")

                        if let info = estado.info {
                            HStack {
                                Text("Resumen de dispositivo:")
                                    .font(.caption)
                                    .foregroundStyle(paleta.textoSecundario)
                                Text(info.resumenDispositivo)
                                    .font(.caption.monospaced())
                                    .foregroundStyle(paleta.textoPrimario)
                            }
                        }

                        if estado.licencia.bloquea {
                            BannerAviso(
                                titulo: "Operación pausada por licencia",
                                detalle: "Tus datos siguen cifrados e intactos. Puedes exportar un respaldo en cualquier momento.",
                                icono: "externaldrive.fill",
                                tono: .advertencia,
                                textoAccion: Textos.t("nav_respaldo")
                            ) {
                                estado.navegar(a: .respaldo)
                            }
                        }

                        if case .none = estado.licencia {
                            BotonSecundario("Iniciar prueba gratuita (15 días)", icono: "clock.fill", expandir: true) {
                                Task { _ = await estado.iniciarTrial() }
                            }
                            .accessibilityIdentifier("btn-iniciar-trial")
                        }
                    }

                    TarjetaSeccion(
                        titulo: Textos.t("accion_activar_licencia"),
                        subtitulo: "Pega el código o el mensaje completo recibido del emisor oficial"
                    ) {
                        CampoTextoEstilizado(
                            "Código de licencia",
                            placeholder: "MVX-LIC-...",
                            texto: $codigoLicencia,
                            identificador: "licencia-input"
                        )
                        BotonPrimario(
                            Textos.t("accion_activar_licencia"),
                            icono: "key.fill",
                            cargando: estado.mutando,
                            deshabilitado: codigoLicencia.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
                        ) {
                            Task {
                                if await estado.activarLicencia(codigo: codigoLicencia) {
                                    codigoLicencia = ""
                                }
                            }
                        }
                        .accessibilityIdentifier("btn-activar-licencia")
                    }
                }
            }
            .padding(MIPVentaXEspaciado.md)
        }
        .background(paleta.fondo)
        .navigationTitle(Textos.t("nav_licencia"))
    }
}

// MARK: - MOD-13 / UI-06: Respaldo .mipventax (solo Principal)

public struct PantallaRespaldo: View {
    @Environment(\.colorScheme) private var colorScheme
    @ObservedObject private var estado: AppEstado

    @State private var contrasenaExportar = ""
    @State private var contrasenaImportar = ""
    @State private var mostrarExportador = false
    @State private var mostrarImportador = false
    @State private var documentoExportado = DocumentoRespaldoTemporal()
    @State private var nombreSugerido = "respaldo.mipventax"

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
                    TarjetaSeccion(
                        titulo: Textos.t("accion_exportar_respaldo"),
                        subtitulo: Textos.t("respaldo_contrasena_obligatoria")
                    ) {
                        CampoTextoEstilizado(
                            Textos.t("respaldo_contrasena_etiqueta"),
                            placeholder: "Mínimo 8 caracteres",
                            texto: $contrasenaExportar,
                            seguro: true,
                            identificador: "respaldo-pass-export"
                        )
                        BotonPrimario(
                            Textos.t("accion_exportar_respaldo"),
                            icono: "square.and.arrow.up.fill",
                            cargando: estado.mutando,
                            deshabilitado: contrasenaExportar.isEmpty
                        ) {
                            Task { await generarRespaldoLocal() }
                        }
                        .accessibilityIdentifier("btn-exportar-respaldo")
                    }

                    TarjetaSeccion(
                        titulo: Textos.t("accion_importar_respaldo"),
                        subtitulo: "Restaura un archivo .mipventax validado de forma atómica"
                    ) {
                        CampoTextoEstilizado(
                            "Contraseña del archivo",
                            placeholder: "Contraseña usada al exportar",
                            texto: $contrasenaImportar,
                            seguro: true,
                            identificador: "respaldo-pass-import"
                        )
                        BotonSecundario(
                            "Seleccionar archivo .mipventax",
                            icono: "square.and.arrow.down.fill",
                            expandir: true
                        ) {
                            mostrarImportador = true
                        }
                        .accessibilityIdentifier("btn-importar-respaldo")
                    }

                    if let ult = estado.ultimoRespaldo {
                        TarjetaSeccion(titulo: "Última operación") {
                            Text(ult.nombreArchivo).font(.subheadline.weight(.semibold))
                            Text(ult.mensaje).font(.caption).foregroundStyle(paleta.textoSecundario)
                            Text("\(FormatoCup.formatearBytes(ult.bytesTotales)) · \(ult.cantidadLocales) local(es)")
                                .font(.caption.monospacedDigit())
                                .foregroundStyle(paleta.textoApagado)
                        }
                    }
                }
            }
            .padding(MIPVentaXEspaciado.md)
        }
        .background(paleta.fondo)
        .navigationTitle(Textos.t("nav_respaldo"))
        .fileExporter(
            isPresented: $mostrarExportador,
            document: documentoExportado,
            contentType: .data,
            defaultFilename: nombreSugerido
        ) { resultado in
            if case .failure = resultado {
                estado.publicarToast(nivel: .advertencia, titulo: "No se pudo compartir el archivo")
            }
        }
        .fileImporter(
            isPresented: $mostrarImportador,
            allowedContentTypes: [.data]
        ) { resultado in
            guard case let .success(url) = resultado else { return }
            Task {
                let accedio = url.startAccessingSecurityScopedResource()
                defer { if accedio { url.stopAccessingSecurityScopedResource() } }
                _ = await estado.importarRespaldo(rutaOrigen: url.path, contrasena: contrasenaImportar)
                contrasenaImportar = ""
            }
        }
    }

    private func generarRespaldoLocal() async {
        let dir = FileManager.default.temporaryDirectory
        let nombre = "mipventax-\(FormatoCup.ahoraEpochMs()).mipventax"
        let ruta = dir.appendingPathComponent(nombre)
        if let res = await estado.exportarRespaldo(rutaDestino: ruta.path, contrasena: contrasenaExportar) {
            contrasenaExportar = ""
            if let bytes = try? Data(contentsOf: ruta) {
                documentoExportado = DocumentoRespaldoTemporal(datos: bytes)
                nombreSugerido = res.nombreArchivo
                mostrarExportador = true
            }
        }
    }
}

// MARK: - MOD-16 / UI-07: Ajustes básicos + Tema (UI-14) + Blur SEC-05

public struct PantallaAjustes: View {
    @Environment(\.colorScheme) private var colorScheme
    @ObservedObject private var estado: AppEstado

    @State private var modoSel: ModoUsoUi = .monoUsuario
    @State private var rolSel: RolUi = .principal
    @State private var localAsigId = ""
    @State private var confirmarRevincular = false

    public init(estado: AppEstado) {
        self.estado = estado
    }

    private var localesActivos: [LocalUi] {
        estado.locales.filter(\.activo)
    }

    private var requiereRevincular: Bool {
        guard let info = estado.info, info.rolPersistido else { return false }
        if info.rol != rolSel || estado.accesoRevocado { return true }
        if info.rol == .secundaria {
            return (info.localAsignadoId ?? "") != localAsigId || modoSel != .multiusuario
        }
        return false
    }

    public var body: some View {
        let paleta = MIPVentaXTheme.paleta(para: colorScheme)
        ScrollView {
            VStack(alignment: .leading, spacing: MIPVentaXEspaciado.md) {
                TarjetaSeccion(titulo: "Apariencia", subtitulo: "Tokens WCAG AA claro y oscuro (UI-14)") {
                    HStack(spacing: MIPVentaXEspaciado.xs) {
                        ForEach(PreferenciaTema.allCases, id: \.self) { tema in
                            ChipFiltro(tema.etiqueta, seleccionado: estado.preferenciaTema == tema) {
                                estado.preferenciaTema = tema
                            }
                            .accessibilityIdentifier("tema-\(tema.rawValue)")
                        }
                    }
                }

                TarjetaSeccion(
                    titulo: "Privacidad y pantalla (SEC-05)",
                    subtitulo: "Difumina la información comercial al cambiar de app o grabar pantalla"
                ) {
                    Toggle(isOn: $estado.proteccionPantallaActiva) {
                        VStack(alignment: .leading, spacing: 2) {
                            Text("Proteger pantalla automáticamente")
                                .font(.subheadline.weight(.semibold))
                            Text(estado.proteccionPantallaActiva ? "Activa (blur en fondo y captura)" : "Desactivada")
                                .font(.caption)
                                .foregroundStyle(paleta.textoSecundario)
                        }
                    }
                    .frame(minHeight: MIPVentaXTactil.minimo)
                    .accessibilityIdentifier("toggle-sec05-blur")
                }

                TarjetaSeccion(
                    titulo: "Modo de uso y rol (ARQ-12)",
                    subtitulo: Textos.t("revincular_advertencia")
                ) {
                    if estado.esPrincipal && !estado.esMultiusuario {
                        BotonPrimario(
                            Textos.t("accion_migrar_multiusuario"),
                            icono: "person.2.fill",
                            cargando: estado.mutando
                        ) {
                            Task { _ = await estado.migrarAMultiusuario() }
                        }
                        .accessibilityIdentifier("btn-migrar-multi-ajustes")
                    }

                    ScrollView(.horizontal, showsIndicators: false) {
                        HStack(spacing: MIPVentaXEspaciado.xs) {
                            ChipFiltro(Textos.t("modo_monousuario"), seleccionado: modoSel == .monoUsuario) {
                                modoSel = .monoUsuario
                                rolSel = .principal
                            }
                            ChipFiltro(Textos.t("modo_multiusuario"), seleccionado: modoSel == .multiusuario) {
                                modoSel = .multiusuario
                            }
                        }
                    }

                    if modoSel == .multiusuario {
                        ScrollView(.horizontal, showsIndicators: false) {
                            HStack(spacing: MIPVentaXEspaciado.xs) {
                                ChipFiltro(Textos.t("rol_principal"), seleccionado: rolSel == .principal) {
                                    rolSel = .principal
                                }
                                ChipFiltro(Textos.t("rol_secundaria"), seleccionado: rolSel == .secundaria) {
                                    rolSel = .secundaria
                                }
                            }
                        }
                        if rolSel == .secundaria && !localesActivos.isEmpty {
                            ScrollView(.horizontal, showsIndicators: false) {
                                HStack(spacing: MIPVentaXEspaciado.xs) {
                                    ForEach(localesActivos) { loc in
                                        ChipFiltro(loc.nombre, seleccionado: localAsigId == loc.id) {
                                            localAsigId = loc.id
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if requiereRevincular {
                        Toggle(isOn: $confirmarRevincular) {
                            Text("Confirmo la re-vinculación explícita y cambio de rol")
                                .font(.subheadline)
                        }
                        .frame(minHeight: MIPVentaXTactil.minimo)
                        .accessibilityIdentifier("toggle-confirmar-revincular")
                    }

                    BotonPrimario(
                        requiereRevincular ? Textos.t("accion_revincular") : "Aplicar modo / rol",
                        icono: "arrow.triangle.2.circlepath",
                        cargando: estado.mutando,
                        deshabilitado: (requiereRevincular && !confirmarRevincular)
                            || (rolSel == .secundaria && localAsigId.isEmpty)
                    ) {
                        let destino = rolSel == .secundaria ? localAsigId : nil
                        Task {
                            let ok = await estado.revincularDispositivo(
                                nuevoModo: modoSel,
                                nuevoRol: rolSel,
                                localAsignadoId: destino,
                                confirmarCambioRol: true
                            )
                            if ok {
                                confirmarRevincular = false
                            }
                        }
                    }
                    .accessibilityIdentifier("btn-aplicar-rol")

                    if !estado.esPrincipal && !estado.accesoRevocado {
                        BotonSecundario("Simular acceso revocado", tono: .error, expandir: true) {
                            Task { _ = await estado.aplicarRevocacionLocal(motivo: "Diagnóstico local") }
                        }
                        .accessibilityIdentifier("btn-simular-revocacion")
                    }
                }

                TarjetaSeccion(
                    titulo: "Diagnóstico seguro del núcleo",
                    subtitulo: "Sin contraseñas ni claves privadas (SEC-07)"
                ) {
                    if let info = estado.info {
                        filaDiagnostico("Versión", info.version, paleta: paleta)
                        filaDiagnostico("Esquema SQLCipher", "v\(info.versionEsquema)", paleta: paleta)
                        filaDiagnostico("Zona horaria", info.zonaHoraria, paleta: paleta)
                        filaDiagnostico("Rol activo", info.rol.etiqueta, paleta: paleta)
                        filaDiagnostico("Modo de uso", info.modoUso.etiqueta, paleta: paleta)
                        filaDiagnostico("Dispositivo", info.resumenDispositivo, paleta: paleta)
                    }
                    BotonSecundario("Verificar aislamiento FFI", icono: "shield.checkered", expandir: true) {
                        Task { await estado.probarPanicSafety() }
                    }
                    .accessibilityIdentifier("btn-panic-safety")
                }
            }
            .padding(MIPVentaXEspaciado.md)
        }
        .background(paleta.fondo)
        .navigationTitle(Textos.t("nav_ajustes"))
        .onAppear {
            if let info = estado.info {
                modoSel = info.modoUso
                rolSel = info.rol
                localAsigId = info.localAsignadoId ?? localesActivos.first?.id ?? ""
            } else if localAsigId.isEmpty {
                localAsigId = localesActivos.first?.id ?? ""
            }
        }
    }

    private func filaDiagnostico(_ clave: String, _ valor: String, paleta: MIPVentaXPaleta) -> some View {
        HStack {
            Text(clave)
                .font(.subheadline)
                .foregroundStyle(paleta.textoSecundario)
            Spacer()
            Text(valor)
                .font(.subheadline.weight(.medium).monospaced())
                .foregroundStyle(paleta.textoPrimario)
        }
        .padding(.vertical, 2)
    }
}

// MARK: - USR-07 / ARQ-12: Bloqueo por acceso revocado

public struct PantallaBloqueoRevocado: View {
    @Environment(\.colorScheme) private var colorScheme
    @ObservedObject private var estado: AppEstado

    public init(estado: AppEstado) {
        self.estado = estado
    }

    public var body: some View {
        let paleta = MIPVentaXTheme.paleta(para: colorScheme)
        ScrollView {
            VStack(alignment: .leading, spacing: MIPVentaXEspaciado.md) {
                BannerAviso(
                    titulo: Textos.t("acceso_revocado_titulo"),
                    detalle: Textos.t("acceso_revocado_detalle"),
                    icono: "lock.octagon.fill",
                    tono: .error
                )
                TarjetaSeccion(
                    titulo: "Código MVX-ROL-003",
                    subtitulo: "No necesitas reinstalar la app."
                ) {
                    if let ms = estado.info?.accesoRevocadoEnMs {
                        Text("Revocado el \(FormatoCup.formatearFecha(epochMs: ms))")
                            .font(.caption)
                            .foregroundStyle(paleta.textoSecundario)
                    }
                    BotonPrimario(Textos.t("accion_revincular"), icono: "shield.fill") {
                        estado.navegar(a: .ajustes)
                    }
                    .accessibilityIdentifier("btn-ir-revincular")
                }
            }
            .padding(MIPVentaXEspaciado.md)
        }
        .background(paleta.fondo)
        .navigationTitle(Textos.t("acceso_revocado_titulo"))
        .accessibilityIdentifier("bloqueo-acceso-revocado")
    }
}

// MARK: - UI-08: Onboarding con elección de modo y rol

public struct PantallaOnboarding: View {
    @Environment(\.colorScheme) private var colorScheme
    @ObservedObject private var estado: AppEstado

    @State private var modo: ModoUsoUi = .monoUsuario
    @State private var rol: RolUi = .principal
    @State private var nombreNegocio = ""
    @State private var nombreTitular = ""
    @State private var apellidos = ""
    @State private var nombreLocal = "Local Principal"
    @State private var direccion = ""
    @State private var iniciarPrueba = true

    public init(estado: AppEstado) {
        self.estado = estado
    }

    public var body: some View {
        let paleta = MIPVentaXTheme.paleta(para: colorScheme)
        ScrollView {
            VStack(alignment: .leading, spacing: MIPVentaXEspaciado.md) {
                VStack(alignment: .leading, spacing: MIPVentaXEspaciado.xs) {
                    Image(systemName: "storefront.circle.fill")
                        .font(.system(size: 48))
                        .foregroundStyle(paleta.acento)
                        .accessibilityHidden(true)
                    Text(Textos.t("app_nombre"))
                        .font(.largeTitle.weight(.bold))
                        .foregroundStyle(paleta.textoPrimario)
                    Text(Textos.t("app_subtitulo"))
                        .font(.body)
                        .foregroundStyle(paleta.textoSecundario)
                }
                .padding(.top, MIPVentaXEspaciado.sm)

                TarjetaSeccion(
                    titulo: "¿Cómo usarás este dispositivo?",
                    subtitulo: "Tus datos se guardan cifrados localmente en este iPhone o iPad."
                ) {
                    ScrollView(.horizontal, showsIndicators: false) {
                        HStack(spacing: MIPVentaXEspaciado.xs) {
                            ChipFiltro(Textos.t("modo_monousuario"), seleccionado: modo == .monoUsuario) {
                                modo = .monoUsuario
                                rol = .principal
                            }
                            .accessibilityIdentifier("onb-modo-mono")
                            ChipFiltro(Textos.t("modo_multiusuario"), seleccionado: modo == .multiusuario) {
                                modo = .multiusuario
                            }
                            .accessibilityIdentifier("onb-modo-multi")
                        }
                    }

                    if modo == .multiusuario {
                        ScrollView(.horizontal, showsIndicators: false) {
                            HStack(spacing: MIPVentaXEspaciado.xs) {
                                ChipFiltro(Textos.t("rol_principal"), seleccionado: rol == .principal) {
                                    rol = .principal
                                }
                                .accessibilityIdentifier("onb-rol-principal")
                                ChipFiltro(Textos.t("rol_secundaria"), seleccionado: rol == .secundaria) {
                                    rol = .secundaria
                                }
                                .accessibilityIdentifier("onb-rol-secundaria")
                            }
                        }
                    }

                    if rol == .principal {
                        CampoTextoEstilizado("Nombre del negocio", placeholder: "Ej. Cafetería La Rampa", texto: $nombreNegocio, identificador: "onb-negocio")
                        CampoTextoEstilizado("Tu nombre", placeholder: "Ej. Ana", texto: $nombreTitular, identificador: "onb-titular")
                        CampoTextoEstilizado("Apellidos (opcional)", placeholder: "Ej. García", texto: $apellidos, identificador: "onb-apellidos")
                        CampoTextoEstilizado("Primer local", placeholder: "Local Principal", texto: $nombreLocal, identificador: "onb-local")
                        CampoTextoEstilizado("Dirección (opcional)", placeholder: "Ej. Calle 23 y L, Vedado", texto: $direccion)

                        Toggle("Activar período de prueba gratuito (15 días)", isOn: $iniciarPrueba)
                            .frame(minHeight: MIPVentaXTactil.minimo)
                    } else {
                        CampoTextoEstilizado("Local asignado", placeholder: "Ej. Caja Vedado", texto: $nombreLocal, identificador: "onb-local")
                        Text("Esta caja secundaria queda cubierta por la licencia del dispositivo principal.")
                            .font(.caption)
                            .foregroundStyle(paleta.textoSecundario)
                    }

                    BotonPrimario(
                        "Comenzar a operar",
                        icono: "arrow.right.circle.fill",
                        cargando: estado.mutando
                    ) {
                        Task {
                            _ = await estado.completarOnboarding(
                                nombreNegocio: nombreNegocio,
                                nombreTitular: nombreTitular,
                                apellidosTitular: apellidos,
                                nombreLocal: nombreLocal,
                                direccionLocal: direccion,
                                iniciarPrueba: iniciarPrueba,
                                modo: modo,
                                rol: rol
                            )
                        }
                    }
                    .accessibilityIdentifier("btn-onboarding-completar")
                }
            }
            .padding(MIPVentaXEspaciado.md)
        }
        .background(paleta.fondo)
        .navigationTitle("Bienvenida")
    }
}

// MARK: - UI-09: Ayuda y soporte offline

public struct PantallaAyuda: View {
    @Environment(\.colorScheme) private var colorScheme
    @ObservedObject private var estado: AppEstado

    public init(estado: AppEstado) {
        self.estado = estado
    }

    public var body: some View {
        let paleta = MIPVentaXTheme.paleta(para: colorScheme)
        ScrollView {
            VStack(alignment: .leading, spacing: MIPVentaXEspaciado.md) {
                TarjetaSeccion(titulo: "Primeros pasos sin conexión") {
                    paso("1", "Abre un turno", "En Turno y caja registra tu fondo inicial en CUP antes de cobrar.", paleta: paleta)
                    paso("2", "Agrega productos", "En Inventario define costo, precio de venta y existencia inicial.", paleta: paleta)
                    paso("3", "Cobra en el POS", "Acepta efectivo con vuelto exacto o transferencia extrayendo SMS de Transfermóvil / EnZona.", paleta: paleta)
                    paso("4", "Respalda tu negocio", "Exporta archivos .mipventax cifrados con contraseña y guárdalos en un lugar seguro.", paleta: paleta)
                }

                TarjetaSeccion(titulo: "Privacidad y seguridad") {
                    Text("MIPVentaX opera 100 % sin conexión a internet. La base de datos usa cifrado local y la llave se resguarda en el Keychain de este dispositivo sin sincronizarse a la nube.")
                        .font(.subheadline)
                        .foregroundStyle(paleta.textoSecundario)
                }

                TarjetaSeccion(titulo: "Información de soporte") {
                    Text("Versión \(estado.info?.version ?? "0.1.0") · Zona \(estado.info?.zonaHoraria ?? "America/Havana")")
                        .font(.footnote.monospaced())
                        .foregroundStyle(paleta.textoSecundario)
                    if let res = estado.info?.resumenDispositivo {
                        Text("ID soporte: \(res)")
                            .font(.footnote.monospaced())
                            .foregroundStyle(paleta.textoPrimario)
                    }
                }
            }
            .padding(MIPVentaXEspaciado.md)
        }
        .background(paleta.fondo)
        .navigationTitle(Textos.t("nav_ayuda"))
    }

    private func paso(_ num: String, _ titulo: String, _ texto: String, paleta: MIPVentaXPaleta) -> some View {
        HStack(alignment: .top, spacing: MIPVentaXEspaciado.sm) {
            Text(num)
                .font(.footnote.weight(.bold))
                .foregroundStyle(paleta.sobreAcento)
                .frame(width: 26, height: 26)
                .background(paleta.acento)
                .clipShape(Circle())
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 2) {
                Text(titulo).font(.subheadline.weight(.semibold))
                Text(texto).font(.caption).foregroundStyle(paleta.textoSecundario)
            }
        }
    }
}
