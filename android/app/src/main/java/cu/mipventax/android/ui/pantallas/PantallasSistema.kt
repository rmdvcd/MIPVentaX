// MOD-12, MOD-13, MOD-16, SEC-05, UI-05..07, UI-09 — Licencia, Respaldo cifrado, Ajustes y Ayuda.
package cu.mipventax.android.ui.pantallas

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Download
import androidx.compose.material.icons.outlined.Key
import androidx.compose.material.icons.outlined.Shield
import androidx.compose.material.icons.outlined.Upload
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import cu.mipventax.android.datos.LicenciaUi
import cu.mipventax.android.datos.ModoUsoUi
import cu.mipventax.android.datos.NivelToast
import cu.mipventax.android.datos.PreferenciaTema
import cu.mipventax.android.datos.RolUi
import cu.mipventax.android.estado.AppViewModel
import cu.mipventax.android.estado.EstadoAppUi
import cu.mipventax.android.ui.componentes.BannerEstado
import cu.mipventax.android.ui.componentes.CabeceraPantalla
import cu.mipventax.android.ui.componentes.PildoraEstado
import cu.mipventax.android.ui.componentes.TipoBanner
import cu.mipventax.android.util.formatearBytes
import cu.mipventax.android.util.formatearFecha
import cu.mipventax.designsystem.MIPVentaXEspaciado
import cu.mipventax.designsystem.MIPVentaXTactil

@Composable
fun PantallaLicencia(estado: EstadoAppUi, vm: AppViewModel, modifier: Modifier = Modifier) {
    var clave by rememberSaveable { mutableStateOf("") }
    val lic = estado.licencia

    val (etq, tipo, detalle) = when (lic) {
        is LicenciaUi.Trial -> Triple("Prueba (${lic.diasRestantes} días)", TipoBanner.INFO, "Vence el ${formatearFecha(lic.venceMs)}.")
        is LicenciaUi.TrialExpired -> Triple("Prueba vencida", TipoBanner.ERROR, "Venció el ${formatearFecha(lic.vencioEnMs)}.")
        is LicenciaUi.Active -> Triple("Activa · ${lic.tipo.name.lowercase()}", TipoBanner.EXITO, "ID ${lic.licId} · Vence el ${formatearFecha(lic.venceMs)}.")
        is LicenciaUi.Expired -> Triple("Licencia vencida", TipoBanner.ERROR, "ID ${lic.licId} · Venció el ${formatearFecha(lic.vencioEnMs)}.")
        is LicenciaUi.Perpetual -> Triple("Perpetua", TipoBanner.EXITO, "ID ${lic.licId} · Sin fecha de vencimiento.")
        is LicenciaUi.Rejected -> Triple("Rechazada", TipoBanner.ERROR, lic.motivo)
        else -> Triple("Sin licencia", TipoBanner.ADVERTENCIA, "Inicia 15 días de prueba o pega una licencia firmada.")
    }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-licencia"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla("Licencia", "Verificación criptográfica asimétrica 100 % sin conexión (núcleo Rust)")
        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
        ) {
            Column(
                modifier = Modifier.padding(MIPVentaXEspaciado.md),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                PildoraEstado(etq, tipo, icono = Icons.Outlined.Key)
                Text(detalle, style = MaterialTheme.typography.bodyLarge)
                estado.info?.let { info ->
                    Text(
                        "Dispositivo: ${info.resumenDispositivo}",
                        style = MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace),
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                if (lic is LicenciaUi.None && estado.esPrincipal) {
                    Button(
                        onClick = { vm.iniciarTrial() },
                        modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                    ) {
                        Text("Iniciar prueba de 15 días")
                    }
                }
            }
        }

        if (estado.esPrincipal) {
            Card(
                modifier = Modifier.fillMaxWidth(),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
            ) {
                Column(
                    modifier = Modifier.padding(MIPVentaXEspaciado.md),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Text("Activar clave de licencia", style = MaterialTheme.typography.titleMedium)
                    OutlinedTextField(
                        value = clave,
                        onValueChange = { clave = it },
                        label = { Text("MVX1-… o JSON firmado") },
                        minLines = 3,
                        modifier = Modifier
                            .fillMaxWidth()
                            .testTag("input-licencia"),
                    )
                    Button(
                        onClick = {
                            if (clave.isBlank()) {
                                vm.notificar(NivelToast.ADVERTENCIA, "Licencia vacía", "Pega la clave entregada por soporte.")
                            } else {
                                vm.activarLicencia(clave)
                            }
                        },
                        modifier = Modifier
                            .fillMaxWidth()
                            .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                            .testTag("btn-activar-licencia"),
                    ) {
                        Text("Verificar y activar")
                    }
                }
            }
        } else {
            BannerEstado(TipoBanner.INFO, "Solo lectura", "La activación de licencias corresponde al dispositivo principal.")
        }
    }
}

@Composable
fun PantallaRespaldo(
    estado: EstadoAppUi,
    vm: AppViewModel,
    rutaSugerida: String,
    modifier: Modifier = Modifier,
) {
    var rutaExport by rememberSaveable { mutableStateOf(rutaSugerida) }
    var passExport by rememberSaveable { mutableStateOf("") }
    var passConfirm by rememberSaveable { mutableStateOf("") }
    var rutaImport by rememberSaveable { mutableStateOf(rutaSugerida) }
    var passImport by rememberSaveable { mutableStateOf("") }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-respaldo"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla(
            titulo = "Respaldo cifrado",
            subtitulo = "Exportación e importación atómica .mipventax (Argon2id + AES-256-GCM)",
        )
        BannerEstado(
            TipoBanner.EXITO,
            "Siempre disponible (LIC-08)",
            "Tus respaldos nunca se bloquean, incluso si la licencia está vencida.",
        )

        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
        ) {
            Column(
                modifier = Modifier.padding(MIPVentaXEspaciado.md),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text("Exportar respaldo (.mipventax)", style = MaterialTheme.typography.titleMedium)
                OutlinedTextField(rutaExport, { rutaExport = it }, label = { Text("Ruta de destino") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                OutlinedTextField(
                    passExport,
                    { passExport = it },
                    label = { Text("Contraseña (mín. 8 caracteres)") },
                    visualTransformation = PasswordVisualTransformation(),
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                OutlinedTextField(
                    passConfirm,
                    { passConfirm = it },
                    label = { Text("Confirmar contraseña") },
                    visualTransformation = PasswordVisualTransformation(),
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                Button(
                    onClick = {
                        when {
                            passExport.length < 8 -> vm.notificar(NivelToast.ERROR, "Contraseña corta", "Usa al menos 8 caracteres.")
                            passExport != passConfirm -> vm.notificar(NivelToast.ERROR, "No coinciden", "Verifica la confirmación.")
                            else -> {
                                vm.exportarRespaldo(rutaExport, passExport)
                                passExport = ""
                                passConfirm = ""
                            }
                        }
                    },
                    modifier = Modifier
                        .fillMaxWidth()
                        .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                        .testTag("btn-exportar-respaldo"),
                ) {
                    Icon(Icons.Outlined.Download, contentDescription = null)
                    Spacer(Modifier.width(8.dp))
                    Text("Exportar respaldo cifrado")
                }
                estado.ultimoExport?.let { res ->
                    BannerEstado(
                        TipoBanner.EXITO,
                        res.nombreArchivo,
                        "${formatearBytes(res.bytesTotales)} · ${res.cantidadLocales} local(es)",
                    )
                }
            }
        }

        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
        ) {
            Column(
                modifier = Modifier.padding(MIPVentaXEspaciado.md),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text("Importar respaldo", style = MaterialTheme.typography.titleMedium)
                OutlinedTextField(rutaImport, { rutaImport = it }, label = { Text("Ruta de origen (.mipventax)") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                OutlinedTextField(
                    passImport,
                    { passImport = it },
                    label = { Text("Contraseña (si está cifrado)") },
                    visualTransformation = PasswordVisualTransformation(),
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                OutlinedButton(
                    onClick = {
                        vm.importarRespaldo(rutaImport, passImport)
                        passImport = ""
                    },
                    modifier = Modifier
                        .fillMaxWidth()
                        .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                        .testTag("btn-importar-respaldo"),
                ) {
                    Icon(Icons.Outlined.Upload, contentDescription = null)
                    Spacer(Modifier.width(8.dp))
                    Text("Importar y validar")
                }
                estado.ultimoImport?.let { res ->
                    BannerEstado(TipoBanner.INFO, res.nombreArchivo, res.mensaje)
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun PantallaAjustes(estado: EstadoAppUi, vm: AppViewModel, modifier: Modifier = Modifier) {
    val localesActivos = remember(estado.locales) { estado.locales.filter { it.activo } }
    var modoSel by rememberSaveable(estado.info?.modoUso) { mutableStateOf(estado.info?.modoUso ?: ModoUsoUi.MONO_USUARIO) }
    var rolSel by rememberSaveable(estado.info?.rol) { mutableStateOf(estado.info?.rol ?: RolUi.PRINCIPAL) }
    var localAsig by rememberSaveable(localesActivos.size, estado.info?.localAsignadoId) {
        mutableStateOf(estado.info?.localAsignadoId ?: localesActivos.firstOrNull()?.id ?: "")
    }
    var confirmarRevincular by rememberSaveable { mutableStateOf(false) }
    val requiereRevincular = estado.info?.rolPersistido == true && (
        estado.info.rol != rolSel ||
            (estado.info.rol == RolUi.SECUNDARIA && ((estado.info.localAsignadoId ?: "") != localAsig || modoSel != ModoUsoUi.MULTIUSUARIO)) ||
            estado.accesoRevocado
        )

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-ajustes"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla("Ajustes", "Apariencia, privacidad FLAG_SECURE, modo/rol y diagnóstico UniFFI")

        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
        ) {
            Column(
                modifier = Modifier.padding(MIPVentaXEspaciado.md),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text("Tema visual", style = MaterialTheme.typography.titleMedium)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf(
                        PreferenciaTema.CLARO to "Claro",
                        PreferenciaTema.OSCURO to "Oscuro",
                        PreferenciaTema.SISTEMA to "Sistema",
                    ).forEach { (pref, etq) ->
                        FilterChip(
                            selected = estado.tema == pref,
                            onClick = { vm.cambiarTema(pref) },
                            label = { Text(etq) },
                            modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                        )
                    }
                }
            }
        }

        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(MIPVentaXEspaciado.md),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        Icon(Icons.Outlined.Shield, contentDescription = null)
                        Text("Protección de pantalla (SEC-05)", style = MaterialTheme.typography.titleMedium)
                    }
                    Text(
                        "Activa FLAG_SECURE por defecto para bloquear capturas y vistas previas en recientes.",
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                Switch(
                    checked = estado.flagSecureActivo,
                    onCheckedChange = { vm.cambiarFlagSecure(it) },
                    modifier = Modifier.testTag("switch-flag-secure"),
                )
            }
        }

        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
        ) {
            Column(
                modifier = Modifier.padding(MIPVentaXEspaciado.md),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text("Modo de uso y rol (ARQ-12, USR-01..07)", style = MaterialTheme.typography.titleMedium)
                Text(
                    "Cambiar el rol persistido requiere una re-vinculación explícita (no necesita reinstalar la app).",
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (estado.esPrincipal && !estado.esMultiusuario) {
                    Button(
                        onClick = { vm.migrarAMultiusuario() },
                        modifier = Modifier
                            .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                            .testTag("btn-migrar-multi-ajustes"),
                    ) { Text("Activar varios dispositivos (sin perder datos)") }
                }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilterChip(
                        selected = modoSel == ModoUsoUi.MONO_USUARIO,
                        onClick = {
                            modoSel = ModoUsoUi.MONO_USUARIO
                            rolSel = RolUi.PRINCIPAL
                        },
                        label = { Text("Un solo dispositivo") },
                        modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                    )
                    FilterChip(
                        selected = modoSel == ModoUsoUi.MULTIUSUARIO,
                        onClick = { modoSel = ModoUsoUi.MULTIUSUARIO },
                        label = { Text("Varios dispositivos") },
                        modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                    )
                }
                if (modoSel == ModoUsoUi.MULTIUSUARIO) {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        FilterChip(
                            selected = rolSel == RolUi.PRINCIPAL,
                            onClick = { rolSel = RolUi.PRINCIPAL },
                            label = { Text("Principal (dueño)") },
                            modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                        )
                        FilterChip(
                            selected = rolSel == RolUi.SECUNDARIA,
                            enabled = localesActivos.isNotEmpty(),
                            onClick = { rolSel = RolUi.SECUNDARIA },
                            label = { Text("Secundaria (empleado)") },
                            modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                        )
                    }
                    if (rolSel == RolUi.SECUNDARIA && localesActivos.isNotEmpty()) {
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            localesActivos.forEach { loc ->
                                FilterChip(
                                    selected = localAsig == loc.id,
                                    onClick = { localAsig = loc.id },
                                    label = { Text(loc.nombre) },
                                    modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                                )
                            }
                        }
                    }
                }
                if (requiereRevincular) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = "Confirmo la re-vinculación explícita y cambio de rol",
                            style = MaterialTheme.typography.bodyMedium,
                            modifier = Modifier.weight(1f),
                        )
                        Switch(
                            checked = confirmarRevincular,
                            onCheckedChange = { confirmarRevincular = it },
                            modifier = Modifier.testTag("switch-confirmar-revincular"),
                        )
                    }
                }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(
                        onClick = {
                            if (requiereRevincular) {
                                vm.revincularDispositivo(modoSel, rolSel, localAsig.ifEmpty { null }, confirmarRevincular)
                            } else {
                                vm.cambiarRolYModo(modoSel, rolSel, localAsig.ifEmpty { null })
                            }
                            confirmarRevincular = false
                        },
                        enabled = !requiereRevincular || confirmarRevincular,
                        modifier = Modifier
                            .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                            .testTag("btn-aplicar-rol"),
                    ) { Text(if (requiereRevincular) "Re-vincular dispositivo" else "Aplicar cambio") }
                    OutlinedButton(
                        onClick = { vm.abrirOnboarding(true) },
                        modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                    ) { Text("Asistente inicial") }
                    if (!estado.esPrincipal && !estado.accesoRevocado) {
                        OutlinedButton(
                            onClick = { vm.aplicarRevocacionLocal("Diagnóstico local") },
                            modifier = Modifier
                                .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                                .testTag("btn-simular-revocacion"),
                        ) { Text("Simular acceso revocado") }
                    }
                }
            }
        }

        OutlinedCard(modifier = Modifier.fillMaxWidth()) {
            Column(
                modifier = Modifier.padding(MIPVentaXEspaciado.md),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Text("Diagnóstico del núcleo Rust", style = MaterialTheme.typography.titleMedium)
                estado.info?.let { i ->
                    Text("Versión: ${i.version} · Esquema v${i.versionEsquema} · ${i.zonaHoraria}", style = MaterialTheme.typography.bodyMedium)
                    Text("Keystore: AndroidKeyStore AES-256-GCM (sin permiso INTERNET)", style = MaterialTheme.typography.labelSmall)
                    Text(
                        "Dispositivo: ${i.resumenDispositivo}",
                        style = MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace),
                    )
                }
                if (estado.diagnosticoIpc.isNotBlank()) {
                    HorizontalDivider()
                    Text(
                        estado.diagnosticoIpc,
                        style = MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace),
                    )
                }
                OutlinedButton(
                    onClick = { vm.probarPanicSafety() },
                    modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                ) { Text("Verificar puente UniFFI") }
            }
        }
    }
}

@Composable
fun PantallaAyuda(
    estado: EstadoAppUi,
    modifier: Modifier = Modifier,
    vm: cu.mipventax.android.estado.AppViewModel? = null,
) {
    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-ayuda"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla("Ayuda y soporte", "Guía rápida para operación offline en Android")
        listOf(
            "100 % sin conexión (ARQ-05)" to
                "Esta versión no declara permiso INTERNET. Todas las ventas, turnos, precios y licencias se ejecutan localmente en el núcleo Rust con SQLCipher AES-256.",
            "Exactitud en centavos CUP (ARQ-06)" to
                "Los montos viajan como enteros de centavos y las cantidades en milésimas (0.001). Nunca se usan números de punto flotante para dinero.",
            "Privacidad en mostrador (SEC-05)" to
                "FLAG_SECURE viene activo por defecto para evitar capturas accidentales y miniaturas en recientes. Puedes ajustarlo en Ajustes.",
            "Respaldos siempre accesibles (LIC-08)" to
                "Aunque expire tu prueba o licencia, siempre puedes exportar un respaldo cifrado .mipventax (Argon2id + AES-256-GCM) y consultar tu historial.",
            "Roles Principal y Secundaria" to
                "El dueño (Principal) gestiona locales, precios, licencias y respaldos. El empleado (Secundaria) opera únicamente su local asignado y cierra turno con confirmación pendiente.",
        ).forEach { (titulo, cuerpo) ->
            OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                Column(
                    modifier = Modifier.padding(MIPVentaXEspaciado.md),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Text(titulo, style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold))
                    Text(cuerpo, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }
        estado.info?.let {
            Text(
                "MIPVentaX v${it.version} · Motor SQLCipher (esquema v${it.versionEsquema})",
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.testTag("ficha-tecnica-soporte"),
            )
        }
        if (vm != null) {
            val pasosOnboarding = listOf(
                "Ventas / POS" to "Selecciona productos y cobra en efectivo CUP o transferencia.",
                "Turno y Caja" to "Abre el turno con fondo inicial y cierra con arqueo de billetes.",
                "Inventario" to "Controla existencias por local, insumos, mermas y alertas.",
                "Respaldo cifrado" to "Exporta copias cifradas con AEAD/Argon2id hacia USB.",
                "Sincronización LAN" to "Conecta dispositivos secundarios al Principal sin internet.",
            )
            val paso by vm.onboardingPaso.collectAsState()
            val completado by vm.onboardingCompletado.collectAsState()
            val notificaciones by vm.centroNotificaciones.collectAsState()

            Column(
                modifier = Modifier.fillMaxWidth().testTag("onboarding-panel"),
                verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
            ) {
                Text("Recorrido guiado por módulos", style = MaterialTheme.typography.titleMedium)
                if (completado) {
                    Text(
                        "Recorrido completado",
                        modifier = Modifier.testTag("onboarding-badge-completado"),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                } else {
                    val (mod, det) = pasosOnboarding[paso.coerceIn(0, pasosOnboarding.lastIndex)]
                    Text("$mod: $det", style = MaterialTheme.typography.bodyMedium)
                    if (paso + 1 < pasosOnboarding.size) {
                        androidx.compose.material3.Button(
                            onClick = { vm.avanzarOnboarding(pasosOnboarding.size) },
                            modifier = Modifier.testTag("btn-onboarding-siguiente"),
                        ) {
                            Text("Siguiente paso")
                        }
                    } else {
                        androidx.compose.material3.Button(
                            onClick = { vm.completarOnboarding() },
                            modifier = Modifier.testTag("btn-onboarding-completar"),
                        ) {
                            Text("Completar recorrido")
                        }
                    }
                }
            }

            Column(
                modifier = Modifier.fillMaxWidth().testTag("centro-notificaciones"),
                verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
            ) {
                Text("Centro de notificaciones", style = MaterialTheme.typography.titleMedium)
                if (notificaciones.isEmpty()) {
                    Text(
                        "Sin notificaciones recientes.",
                        style = MaterialTheme.typography.bodySmall,
                    )
                } else {
                    notificaciones.forEach { n ->
                        Text("[${n.tipo}] ${n.titulo}: ${n.mensaje}")
                    }
                }
            }
        }
    }
}
