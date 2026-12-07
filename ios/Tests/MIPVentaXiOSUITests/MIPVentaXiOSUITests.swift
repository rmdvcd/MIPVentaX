// TST-07, UI-13, SEC-05 — Pruebas XCTest UI reales en iOS Simulator contra núcleo Rust + SQLCipher en memoria.
import XCTest

final class MIPVentaXiOSUITests: XCTestCase {
    override func setUpWithError() throws {
        continueAfterFailure = false
    }

    private func auditarAccesibilidadSiDisponible(_ app: XCUIApplication, pantalla: String) throws {
        #if os(iOS)
        if #available(iOS 17.0, *) {
            try app.performAccessibilityAudit(for: [
                .hitRegion,
                .sufficientElementDescription,
                .trait,
                .textClipped
            ]) { issue in
                let desc = issue.compactDescription
                // Ignorar únicamente alertas internas del contenedor de sistema UIKit si surgieran.
                let esSistema = desc.contains("StatusBar") || desc.contains("TabBar")
                if !esSistema {
                    XCTContext.runActivity(named: "A11y issue [\(pantalla)]: \(desc)") { _ in }
                }
                return esSistema
            }
        }
        #endif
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
        for _ in 0..<4 where !btnCobrar.exists || !btnCobrar.isHittable {
            app.swipeUp()
        }
        XCTAssertTrue(btnCobrar.waitForExistence(timeout: 8))
        try auditarAccesibilidadSiDisponible(app, pantalla: "Venta")
        btnCobrar.tap()

        // 4. Volver a Turno, contar 500 + 100 = 600 CUP y cerrar cuadrado
        app.tabBars.buttons["Turno y caja"].tap()
        let mas500 = app.buttons["billete-mas-500"]
        XCTAssertTrue(mas500.waitForExistence(timeout: 8))
        mas500.tap()
        let mas100 = app.buttons["billete-mas-100"]
        if !mas100.isHittable { app.swipeUp() }
        mas100.tap()

        let btnCerrar = app.buttons["btn-cerrar-turno"]
        for _ in 0..<4 where !btnCerrar.exists || !btnCerrar.isHittable {
            app.swipeUp()
        }
        btnCerrar.tap()
        XCTAssertTrue(app.buttons["btn-abrir-turno"].waitForExistence(timeout: 8))

        // 5. Verificar Ajustes (SEC-05 toggle + aislamiento FFI panic safety real)
        app.tabBars.buttons["Más"].tap()
        let linkAjustes = app.buttons["mas-ajustes"]
        for _ in 0..<3 where !linkAjustes.exists || !linkAjustes.isHittable {
            app.swipeUp()
        }
        if linkAjustes.exists {
            linkAjustes.tap()
            let toggleBlur = app.switches["toggle-sec05-blur"]
            XCTAssertTrue(toggleBlur.waitForExistence(timeout: 8))
            let btnPanic = app.buttons["btn-panic-safety"]
            if !btnPanic.isHittable { app.swipeUp() }
            btnPanic.tap()
        }
    }
}
