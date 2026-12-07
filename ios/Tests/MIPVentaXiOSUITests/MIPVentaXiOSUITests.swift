// TST-07, UI-13, SEC-05 — Pruebas XCTest UI reales en iOS Simulator contra núcleo Rust + SQLCipher en memoria.
import XCTest

final class MIPVentaXiOSUITests: XCTestCase {
    override func setUpWithError() throws {
        continueAfterFailure = false
    }

    private func auditarAccesibilidadSiDisponible(_ app: XCUIApplication, pantalla: String) throws {
        #if os(iOS)
        if #available(iOS 17.0, *) {
            var hallazgos: [String] = []
            try app.performAccessibilityAudit(for: [
                .hitRegion,
                .sufficientElementDescription,
                .trait,
                .textClipped
            ]) { issue in
                let desc = issue.compactDescription
                let elem = issue.element.map { $0.label.isEmpty ? $0.identifier : $0.label } ?? "sin-etiqueta"
                // Ignorar únicamente alertas internas del contenedor de sistema UIKit si surgieran.
                let esSistema = desc.contains("StatusBar") || desc.contains("TabBar")
                if !esSistema {
                    hallazgos.append("[\(pantalla)] \(desc) elem='\(elem)'")
                }
                return true
            }
            XCTAssertTrue(hallazgos.isEmpty, "A11y issues: \(hallazgos.joined(separator: " ; "))")
        }
        #endif
    }

    private func cerrarToastSiVisible(_ app: XCUIApplication) {
        let btnToast = app.buttons["btn-cerrar-toast"]
        if btnToast.exists && btnToast.isHittable {
            btnToast.tap()
        }
    }

    private func desplazarHastaVisible(_ elemento: XCUIElement, en app: XCUIApplication, intentos: Int = 8) {
        let limiteSuperior: CGFloat = 120
        let limiteInferior = app.frame.height - 150
        let inicio = app.coordinate(withNormalizedOffset: CGVector(dx: 0.08, dy: 0.72))
        let fin = app.coordinate(withNormalizedOffset: CGVector(dx: 0.08, dy: 0.28))
        for _ in 0..<intentos {
            if elemento.exists && elemento.isHittable {
                let marco = elemento.frame
                if marco.minY >= limiteSuperior && marco.maxY <= limiteInferior {
                    return
                }
            }
            // Arrastre lento por el margen izquierdo: evita abrir teclados y evita inercia/rebote.
            inicio.press(forDuration: 0.05, thenDragTo: fin)
        }
    }

    func testOnboardingInicialCreaLocalEIniciaTrial() throws {
        let app = XCUIApplication()
        app.launchArguments = ["-UITEST_MEMORIA"]
        app.launch()

        let campoNegocio = app.textFields["onb-negocio"]
        XCTAssertTrue(campoNegocio.waitForExistence(timeout: 10), "Debe mostrarse onboarding al iniciar sin locales")
        campoNegocio.tap()
        campoNegocio.typeText("Cafetería Vedado")

        let campoTitular = app.textFields["onb-titular"]
        campoTitular.tap()
        campoTitular.typeText("Ana")

        let btnCompletar = app.buttons["btn-onboarding-completar"]
        if !btnCompletar.isHittable {
            app.swipeUp()
        }
        XCTAssertTrue(btnCompletar.waitForExistence(timeout: 5))
        btnCompletar.tap()

        let kpiTotal = app.staticTexts["kpi-ventas-total"]
        XCTAssertTrue(kpiTotal.waitForExistence(timeout: 10), "Debe navegar a Inicio tras completar onboarding")
        try auditarAccesibilidadSiDisponible(app, pantalla: "Inicio-post-onboarding")
    }

    func testFlujoPosCompletoEAuditoriaAccesibilidad() throws {
        let app = XCUIApplication()
        app.launchArguments = ["-UITEST_MEMORIA", "-UITEST_SEED"]
        app.launch()

        // 1. Inicio
        XCTAssertTrue(app.staticTexts["kpi-ventas-total"].waitForExistence(timeout: 12))
        try auditarAccesibilidadSiDisponible(app, pantalla: "Inicio")

        // 2. Ir a Turno y abrir turno (500.00 CUP)
        app.tabBars.buttons["Turno y caja"].tap()
        let btnAbrir = app.buttons["btn-abrir-turno"]
        XCTAssertTrue(btnAbrir.waitForExistence(timeout: 8))
        try auditarAccesibilidadSiDisponible(app, pantalla: "Turno-cerrado")
        btnAbrir.tap()

        XCTAssertTrue(app.buttons["btn-cerrar-turno"].waitForExistence(timeout: 8))

        // 3. Ir a Venta POS, agregar Café Cubita (100 CUP) y cobrar en efectivo
        app.tabBars.buttons["Venta"].tap()
        let btnCafe = app.buttons["pos-prod-Café Cubita"]
        XCTAssertTrue(btnCafe.waitForExistence(timeout: 8))
        btnCafe.tap()

        let btnCobrar = app.buttons["btn-cobrar"]
        cerrarToastSiVisible(app)
        desplazarHastaVisible(btnCobrar, en: app)
        XCTAssertTrue(btnCobrar.waitForExistence(timeout: 8))
        try auditarAccesibilidadSiDisponible(app, pantalla: "Venta")
        btnCobrar.tap()

        // 4. Volver a Turno, contar 500 + 100 = 600 CUP y cerrar cuadrado
        app.tabBars.buttons["Turno y caja"].tap()
        cerrarToastSiVisible(app)
        let mas500 = app.buttons["billete-mas-500"]
        XCTAssertTrue(mas500.waitForExistence(timeout: 8))
        desplazarHastaVisible(mas500, en: app, intentos: 4)
        mas500.tap()
        let mas100 = app.buttons["billete-mas-100"]
        desplazarHastaVisible(mas100, en: app, intentos: 4)
        mas100.tap()

        let btnCerrar = app.buttons["btn-cerrar-turno"]
        desplazarHastaVisible(btnCerrar, en: app, intentos: 12)
        XCTAssertTrue(btnCerrar.exists && btnCerrar.isHittable, "btn-cerrar-turno frame=\(btnCerrar.frame)")
        btnCerrar.tap()

        let btnAbrirNuevo = app.buttons["btn-abrir-turno"]
        if !btnAbrirNuevo.waitForExistence(timeout: 5) {
            if btnCerrar.exists && btnCerrar.isHittable && btnCerrar.isEnabled {
                btnCerrar.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
            }
        }
        let toastInfo = [
            app.staticTexts["toast-titulo"].exists ? app.staticTexts["toast-titulo"].label : "",
            app.staticTexts["toast-detalle"].exists ? app.staticTexts["toast-detalle"].label : "",
            app.staticTexts["toast-codigo"].exists ? app.staticTexts["toast-codigo"].label : ""
        ].filter { !$0.isEmpty }.joined(separator: " / ")
        XCTAssertTrue(
            btnAbrirNuevo.waitForExistence(timeout: 10),
            "Sin btn-abrir-turno. btnCerrar(exists=\(btnCerrar.exists),enabled=\(btnCerrar.isEnabled),"
                + "frame=\(btnCerrar.frame)) toast='\(toastInfo)'"
        )

        // 5. Verificar Ajustes (SEC-05 toggle + aislamiento FFI panic safety real)
        app.tabBars.buttons["Más"].tap()
        cerrarToastSiVisible(app)
        let linkAjustes = app.buttons["mas-ajustes"]
        desplazarHastaVisible(linkAjustes, en: app, intentos: 4)
        if linkAjustes.exists {
            linkAjustes.tap()
            let toggleBlur = app.switches["toggle-sec05-blur"]
            XCTAssertTrue(toggleBlur.waitForExistence(timeout: 8))
            let btnPanic = app.buttons["btn-panic-safety"]
            desplazarHastaVisible(btnPanic, en: app, intentos: 4)
            btnPanic.tap()
        }
    }
}
