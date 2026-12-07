// SEC-05 — Protección de pantalla en iOS: difuminado automático al pasar a segundo plano/selector
// de apps (`scenePhase`) y al detectar grabación o duplicación de pantalla (`UIScreen.isCaptured`).
import SwiftUI
#if canImport(UIKit)
import UIKit
#endif

public struct EvaluadorProteccionPantalla: Sendable, Equatable {
    public static func debeOcultar(
        proteccionActiva: Bool,
        estaInactivaOFondo: Bool,
        pantallaCapturada: Bool
    ) -> Bool {
        proteccionActiva && (estaInactivaOFondo || pantallaCapturada)
    }
}

public struct ModificadorProteccionPantalla: ViewModifier {
    @Environment(\.scenePhase) private var scenePhase
    @Environment(\.colorScheme) private var colorScheme
    let activa: Bool
    @State private var pantallaCapturada = false

    public init(activa: Bool) {
        self.activa = activa
    }

    private var ocultar: Bool {
        EvaluadorProteccionPantalla.debeOcultar(
            proteccionActiva: activa,
            estaInactivaOFondo: scenePhase != .active,
            pantallaCapturada: pantallaCapturada
        )
    }

    public func body(content: Content) -> some View {
        let paleta = MIPVentaXTheme.paleta(para: colorScheme)
        ZStack {
            content
                .blur(radius: ocultar ? 24 : 0)
                .accessibilityHidden(ocultar)
            if ocultar {
                paleta.fondo
                    .opacity(0.92)
                    .ignoresSafeArea()
                    .overlay {
                        VStack(spacing: MIPVentaXEspaciado.sm) {
                            Image(systemName: "lock.shield.fill")
                                .font(.system(size: 44))
                                .foregroundStyle(paleta.acento)
                                .accessibilityHidden(true)
                            Text(Textos.t("app_nombre"))
                                .font(.title2.weight(.bold))
                                .foregroundStyle(paleta.textoPrimario)
                            Text("Contenido protegido (SEC-05)")
                                .font(.subheadline)
                                .foregroundStyle(paleta.textoSecundario)
                        }
                        .padding(MIPVentaXEspaciado.lg)
                        .accessibilityElement(children: .combine)
                        .accessibilityLabel("MIPVentaX: contenido protegido")
                    }
                    .transition(.opacity)
            }
        }
        .animation(.easeOut(duration: MIPVentaXMovimiento.microSeg), value: ocultar)
        #if os(iOS)
        .onAppear {
            pantallaCapturada = detectarCapturaPantalla()
        }
        .onReceive(NotificationCenter.default.publisher(for: UIScreen.capturedDidChangeNotification)) { _ in
            pantallaCapturada = detectarCapturaPantalla()
        }
        #endif
    }

    #if os(iOS)
    private func detectarCapturaPantalla() -> Bool {
        UIApplication.shared.connectedScenes
            .compactMap { $0 as? UIWindowScene }
            .contains { $0.screen.isCaptured }
    }
    #endif
}

public extension View {
    func proteccionPantallaSegura(activa: Bool) -> some View {
        modifier(ModificadorProteccionPantalla(activa: activa))
    }
}
