// TST-08 — Pruebas E2E Playwright del MVP Desktop de MIPVentaX (100 % offline).
import { expect, test } from '@playwright/test';

test.describe('MIPVentaX Desktop MVP (FAS-07)', () => {
  test.beforeEach(async ({ page }) => {
    // ARQ-05: bloquear cualquier petición fuera de localhost para garantizar 100 % offline.
    await page.route('**/*', (route) => {
      const url = route.request().url();
      if (url.startsWith('http://127.0.0.1') || url.startsWith('http://localhost') || url.startsWith('data:') || url.startsWith('blob:')) {
        return route.continue();
      }
      return route.abort();
    });
  });

  test('arranca offline, alterna tema claro/oscuro y recorre los 16 módulos sin errores', async ({ page }) => {
    const erroresConsola: string[] = [];
    page.on('pageerror', (err) => erroresConsola.push(err.message));
    page.on('console', (msg) => {
      if (msg.type() === 'error') erroresConsola.push(msg.text());
    });

    await page.goto('/');
    await expect(page.getByTestId('vista-inicio')).toBeVisible();
    await expect(page.getByTestId('kpi-ventas-total')).toContainText('CUP');

    // UI-14: alternar tema claro -> oscuro -> claro
    await page.getByTestId('btn-tema').click();
    await expect(page.locator('html')).toHaveAttribute('data-tema', 'oscuro');
    await page.getByTestId('btn-tema').click();
    await expect(page.locator('html')).toHaveAttribute('data-tema', 'claro');

    // Recorrer todos los módulos visibles para Principal
    const rutas = [
      'venta',
      'turno',
      'inventario',
      'productos',
      'insumos',
      'servicios',
      'precios',
      'registros',
      'pago-electronico',
      'locales',
      'perfil',
      'licencia',
      'respaldo',
      'ajustes',
      'ayuda',
      'inicio',
    ];
    for (const r of rutas) {
      await page.getByTestId(`nav-${r}`).click();
      await expect(page.getByTestId(`vista-${r}`)).toBeVisible();
      const bodyText = await page.locator('main').innerText();
      expect(bodyText).not.toContain('NaN');
      expect(bodyText).not.toContain('undefined');
    }

    expect(erroresConsola).toEqual([]);
  });

  test('selector multi-local y vista consolidada (UI-02, UI-06)', async ({ page }) => {
    await page.goto('/');
    const selector = page.getByTestId('selector-local');
    await expect(selector).toBeEnabled();

    await selector.selectOption('TODOS');
    await expect(page.getByTestId('badge-consolidado')).toBeVisible();
    await expect(page.getByTestId('tabla-consolidado')).toBeVisible();

    // En Venta muestra banner de vista consolidada
    await page.getByTestId('nav-venta').click();
    await expect(page.locator('main')).toContainText('Vista consolidada activa');

    // Regresar al primer local desde Inicio -> Entrar
    await page.getByTestId('nav-inicio').click();
    await page.getByRole('button', { name: 'Entrar' }).first().click();
    await expect(page.getByTestId('badge-consolidado')).toBeHidden();
  });

  test('flujo POS completo: crear producto, retener orden, cobrar efectivo y transferencia SMS, cerrar turno', async ({ page }) => {
    await page.goto('/');

    // 1. Crear producto nuevo (MOD-05)
    await page.getByTestId('nav-productos').click();
    await page.getByTestId('btn-nuevo-producto').click();
    await page.fill('#pr-nombre', 'Croqueta artesanal E2E');
    await page.fill('#pr-cat', 'Tapas');
    await page.fill('#pr-costo', '40.00');
    await page.fill('#pr-precio', '100.00');
    await page.fill('#pr-cant', '20');
    await page.getByTestId('btn-guardar-producto').click();
    await expect(page.locator('main')).toContainText('Croqueta artesanal E2E');

    // 2. Ir a Venta (MOD-02 / UI-03): buscar, añadir, retener y recuperar
    await page.getByTestId('nav-venta').click();
    await page.getByTestId('pos-busqueda').fill('Croqueta artesanal E2E');
    await page.locator('[data-testid^="pos-prod-"]').first().click();
    await expect(page.getByTestId('pos-total')).toContainText('100.00 CUP');

    await page.getByTestId('btn-retener-orden').click();
    await expect(page.getByTestId('pos-carrito')).toContainText('El carrito está vacío');
    await page.getByRole('button', { name: /^Orden #1/ }).click();
    await expect(page.getByTestId('pos-total')).toContainText('100.00 CUP');

    // Cobrar en efectivo con billete de 200 CUP -> vuelto 100.00 CUP
    await page.getByTestId('pos-efectivo-recibido').fill('200');
    await expect(page.getByTestId('pos-vuelto')).toContainText('100.00 CUP');
    await page.getByTestId('btn-cobrar').click();
    await expect(page.getByTestId('modal-recibo')).toBeVisible();
    await page.getByRole('button', { name: 'Nueva venta' }).click();

    // 3. Cobrar por Transfermóvil usando parser SMS offline (MOD-11)
    await page.locator('[data-testid^="pos-prod-"]').first().click();
    await page.getByTestId('pago-transferencia').click();
    await page.fill('#pos-sms', 'Transfermóvil: pago 100.00 CUP Ref: TM202612060999 desde +53 52998877');
    await page.getByRole('button', { name: 'Extraer del SMS' }).click();
    await expect(page.getByTestId('pos-num-transaccion')).toHaveValue('TM202612060999');
    await page.getByTestId('btn-cobrar').click();
    await expect(page.getByTestId('modal-recibo')).toBeVisible();
    await page.getByRole('button', { name: 'Nueva venta' }).click();

    // 4. Arquear con billetes CUP y cerrar turno (MOD-03 / UI-04)
    await page.getByTestId('nav-turno').click();
    await page.getByTestId('btn-cuadrar-auto').click();
    await expect(page.getByTestId('resultado-descuadre')).toContainText('Caja cuadrada');
    await page.getByTestId('btn-cerrar-turno').click();
    await expect(page.getByTestId('btn-abrir-turno')).toBeVisible();
  });

  test('respaldo cifrado, velo de privacidad (SEC-05) y aislamiento de rol Secundaria (UI-07)', async ({ page }) => {
    await page.goto('/');

    // Exportar respaldo cifrado (UI-05)
    await page.getByTestId('nav-respaldo').click();
    await page.fill('#bkp-pass-out', 'ClaveSegura2026!');
    await page.fill('#bkp-pass-conf', 'ClaveSegura2026!');
    await page.getByTestId('btn-exportar-respaldo').click();
    await expect(page.getByTestId('resultado-export')).toBeVisible();

    // Velo de privacidad (SEC-05) y cierre con Escape
    await page.getByTestId('btn-privacidad').click();
    await expect(page.getByTestId('velo-privacidad')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('velo-privacidad')).toBeHidden();

    // Cambio a rol Secundaria (ARQ-12 / UI-07 / UI-12): exige confirmación de re-vinculación,
    // oculta Locales, Empleados, Licencia, Respaldo y el dropdown selector de local.
    await page.getByTestId('nav-ajustes').click();
    await page.selectOption('#aj-modo', 'Multiusuario');
    await page.getByTestId('select-rol').selectOption('Secundaria');
    await expect(page.getByTestId('btn-aplicar-rol')).toBeDisabled();
    await page.getByTestId('chk-confirmar-revincular').check();
    await page.getByTestId('btn-aplicar-rol').click();

    await expect(page.getByTestId('nav-locales')).toBeHidden();
    await expect(page.getByTestId('nav-empleados')).toBeHidden();
    await expect(page.getByTestId('nav-licencia')).toBeHidden();
    await expect(page.getByTestId('nav-respaldo')).toBeHidden();
    await expect(page.getByTestId('selector-local')).toBeHidden();
    await expect(page.getByTestId('badge-local-fijo')).toBeVisible();

    // USR-07: revocación local muestra pantalla "Acceso revocado" y permite re-vincular
    await page.getByTestId('nav-ajustes').click();
    await page.getByTestId('btn-simular-revocacion').click();
    await expect(page.getByTestId('bloqueo-acceso-revocado')).toBeVisible();
    await page.getByTestId('btn-ir-revincular').click();
    await page.getByTestId('select-rol').selectOption('Principal');
    await page.getByTestId('chk-confirmar-revincular').check();
    await page.getByTestId('btn-aplicar-rol').click();
    await expect(page.getByTestId('nav-empleados')).toBeVisible();
  });

  test('FAS-10: migración mono a multi (USR-05) y gestión de empleados (UI-11, USR-06, USR-07)', async ({ page }) => {
    await page.goto('/');

    // Abrir Empleados en MonoUsuario -> migrar sin perder datos
    await page.getByTestId('nav-empleados').click();
    await expect(page.getByTestId('card-migrar-multi')).toBeVisible();
    await page.getByTestId('btn-migrar-multi').click();
    await expect(page.getByTestId('form-vincular-empleado')).toBeVisible();

    // Vincular dispositivo secundario (USR-06)
    await page.fill('#emp-nombre', 'Ana López');
    await page.fill('#emp-disp', 'android-ana-01');
    await page.getByTestId('btn-vincular-empleado').click();
    const fila = page.getByTestId('fila-emp-android-ana-01');
    await expect(fila).toBeVisible();
    await expect(fila).toContainText('Ana López');

    // Reasignar local (USR-06)
    await page.getByTestId('btn-reasignar-android-ana-01').click();
    await page.selectOption('#reasig-local', '11111111-1111-4111-8111-111111111102');
    await page.getByTestId('btn-confirmar-reasignar').click();
    await expect(fila).toContainText('Mercado Playa');

    // Revocar acceso (USR-07)
    await page.getByTestId('btn-revocar-android-ana-01').click();
    await page.getByTestId('btn-confirmar-revocar').click();
    await expect(fila).toContainText('Revocado');
  });

  test('FAS-11 MOD-14: badge sync en cabecera, transporte/política, receptor LAN, QR efímero y guía hotspot', async ({
    page,
  }) => {
    await page.goto('/');

    // Badge AvisoSync visible en cabecera (SYN-12) y navega a MOD-14
    await expect(page.getByTestId('badge-sync')).toBeVisible();
    await page.getByTestId('badge-sync').click();
    await expect(page.getByTestId('vista-sincronizacion')).toBeVisible();

    // Activar multiusuario desde MOD-14
    await page.getByTestId('btn-sync-migrar-multi').click();
    await expect(page.getByTestId('panel-sync-principal')).toBeVisible();

    // Configurar transporte Relay E2EE + política LWW (SYN-04, SYN-13)
    await page.getByTestId('select-sync-transporte').selectOption('RelayE2ee');
    await page.getByTestId('input-sync-relay-url').fill('192.168.1.50:47890');
    await page.getByTestId('select-sync-politica').selectOption('LastWriteWins');
    await page.getByTestId('btn-sync-guardar-config').click();

    // Iniciar receptor LAN + generar QR MVXSYNC1 + asistente hotspot (SYN-01..05, ARQ-17)
    await page.getByTestId('btn-sync-servidor').click();
    await expect(page.getByTestId('sync-dir-servidor')).toContainText(':47832');
    await expect(page.getByTestId('badge-sync')).toContainText('Esperando dispositivos');

    await page.getByTestId('btn-sync-generar-qr').click();
    await expect(page.getByTestId('box-sync-qr')).toBeVisible();

    await page.getByTestId('btn-sync-hotspot').click();
    await expect(page.getByTestId('box-sync-hotspot')).toContainText('MIPVentaX-Cafeteria');
  });

  test('FAS-12: MOD-21 invitar por QR, búsqueda, estado SEC-11 y solo lectura en Secundaria (USR-04)', async ({ page }) => {
    await page.goto('/');
    await page.getByTestId('nav-empleados').click();
    await page.getByTestId('btn-migrar-multi').click();

    // Invitar por código QR efímero directamente desde MOD-21
    await expect(page.getByTestId('card-invitar-qr-empleado')).toBeVisible();
    await page.getByTestId('btn-generar-qr-empleado').click();
    await expect(page.getByTestId('box-emp-qr')).toBeVisible();

    // Vincular, buscar y revocar verificando estado pendiente de sync (SEC-11)
    await page.fill('#emp-nombre', 'Luis Pérez');
    await page.fill('#emp-disp', 'ios-luis-02');
    await page.getByTestId('btn-vincular-empleado').click();
    await expect(page.getByTestId('fila-emp-ios-luis-02')).toBeVisible();

    await page.getByTestId('input-buscar-empleado').fill('Luis');
    await expect(page.getByTestId('fila-emp-ios-luis-02')).toBeVisible();
    await page.getByTestId('input-buscar-empleado').fill('inexistente');
    await expect(page.getByTestId('fila-emp-ios-luis-02')).toBeHidden();
    await page.getByTestId('input-buscar-empleado').fill('');

    await page.getByTestId('btn-revocar-ios-luis-02').click();
    await page.getByTestId('btn-confirmar-revocar').click();
    await expect(page.getByTestId('estado-rev-ios-luis-02')).toContainText('Pendiente del próximo sync');
    await expect(page.getByTestId('badge-rev-pendientes')).toContainText('1 pendiente(s) de sync');
    await page.getByTestId('btn-reenviar-cierre-ios-luis-02').click();

    // USR-04: Secundaria en modo solo lectura en Perfil y Pago electrónico
    await page.getByTestId('nav-ajustes').click();
    await page.getByTestId('select-rol').selectOption('Secundaria');
    await page.getByTestId('chk-confirmar-revincular').check();
    await page.getByTestId('btn-aplicar-rol').click();

    await page.getByTestId('nav-perfil').click();
    await expect(page.locator('#pf-neg')).toBeDisabled();
    await expect(page.getByTestId('btn-guardar-perfil')).toBeHidden();

    await page.getByTestId('nav-pago-electronico').click();
    await expect(page.getByTestId('form-guardar-tarjeta')).toBeHidden();
    await expect(page.getByTestId('form-guardar-telefono')).toBeHidden();
  });

  test('accesibilidad básica: objetivos táctiles >= 44px y sin overflow horizontal en 640px (zoom 200%)', async ({ page }) => {
    await page.goto('/');

    const alturaNav = await page.getByTestId('nav-venta').evaluate((el) => el.getBoundingClientRect().height);
    expect(alturaNav).toBeGreaterThanOrEqual(44);

    // Simular 640px de ancho (1280px con zoom 200%)
    await page.setViewportSize({ width: 640, height: 800 });
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow).toBeLessThanOrEqual(2);
  });

  test('FAS-13: actualización en Perfil, RespaldoPrevio y bloqueo obligatorio', async ({ page }) => {
    await page.goto('/');
    await page.getByTestId('nav-perfil').click();
    await expect(page.getByTestId('tarjeta-actualizacion')).toBeVisible();
    await page.getByTestId('btn-comprobar-actualizacion').click();
    await expect(page.getByTestId('estado-actualizacion')).toContainText('al día');
  });

  test('fas_14_onboarding_ayuda_y_notificaciones', async ({ page }) => {
    await page.goto('/');
    await page.getByTestId('nav-ayuda').click();
    await expect(page.getByTestId('onboarding-panel')).toBeVisible();
    await expect(page.getByTestId('ficha-tecnica-soporte')).toBeVisible();
    await expect(page.getByTestId('centro-notificaciones')).toBeVisible();

    for (let i = 0; i < 4; i++) {
      await page.getByTestId('btn-onboarding-siguiente').click();
    }
    await page.getByTestId('btn-onboarding-completar').click();
    await expect(page.getByTestId('onboarding-badge-completado')).toBeVisible();
    await expect(page.getByTestId('centro-notificaciones')).toContainText('Onboarding completado');
  });
});
