// LOC-03, LOC-04, UI-15 — Selector de local activo en barra superior.
import SwiftUI

public struct SelectorLocalBar: View {
    @Environment(\.colorScheme) private var colorScheme
    @ObservedObject private var estado: AppEstado

    public init(estado: AppEstado) {
        self.estado = estado
    }

    public var body: some View {
        let paleta = MIPVentaXTheme.paleta(para: colorScheme)
        if estado.esPrincipal && estado.locales.count > 1 {
            Menu {
                ForEach(estado.locales.filter(\.activo)) { local in
                    Button {
                        Task { await estado.seleccionarLocal(.unico(localId: local.id)) }
                    } label: {
                        Label(
                            local.nombre,
                            systemImage: esLocalSeleccionado(local.id) ? "checkmark" : "storefront"
                        )
                    }
                }
                Divider()
                Button {
                    Task { await estado.seleccionarLocal(.todosLosLocales) }
                } label: {
                    Label(
                        Textos.t("local_todos"),
                        systemImage: esTodosSeleccionado ? "checkmark" : "square.grid.2x2"
                    )
                }
            } label: {
                HStack(spacing: MIPVentaXEspaciado.xxs) {
                    Image(systemName: "storefront.fill")
                        .font(.caption)
                        .accessibilityHidden(true)
                    Text(estado.nombreLocalActivo)
                        .font(.footnote.weight(.semibold))
                        .lineLimit(1)
                    Image(systemName: "chevron.down")
                        .font(.caption2)
                        .accessibilityHidden(true)
                }
                .foregroundStyle(paleta.sobreAcentoContenedor)
                .padding(.horizontal, MIPVentaXEspaciado.sm)
                .frame(minWidth: MIPVentaXTactil.minimo, minHeight: MIPVentaXTactil.minimo)
                .background(paleta.acentoContenedor)
                .clipShape(Capsule())
                .contentShape(Rectangle())
            }
            .accessibilityLabel(Textos.t("local_selector_etiqueta"))
            .accessibilityValue(estado.nombreLocalActivo)
            .accessibilityIdentifier("selector-local-activo")
        } else {
            InsigniaEstado(estado.nombreLocalActivo, icono: "storefront.fill", tono: .acento)
                .accessibilityLabel(Textos.t("local_selector_etiqueta"))
                .accessibilityValue(estado.nombreLocalActivo)
        }
    }

    private func esLocalSeleccionado(_ id: String) -> Bool {
        if case let .unico(actual) = estado.seleccionLocal {
            return actual == id
        }
        return false
    }

    private var esTodosSeleccionado: Bool {
        if case .todosLosLocales = estado.seleccionLocal {
            return true
        }
        return false
    }
}
