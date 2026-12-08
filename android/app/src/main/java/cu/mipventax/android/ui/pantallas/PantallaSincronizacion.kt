// MOD-14 — Sincronización cifrada (SYN-01..15, ARQ-17, USR-08, SEC-04, SEC-11).
package cu.mipventax.android.ui.pantallas

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Sync
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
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
import androidx.compose.ui.unit.dp
import cu.mipventax.android.datos.AvisoSyncUi
import cu.mipventax.android.datos.EstadoTurnoUi
import cu.mipventax.android.datos.ModoTransporteUi
import cu.mipventax.android.datos.ModoUsoUi
import cu.mipventax.android.datos.PoliticaConflictoUi
import cu.mipventax.android.datos.ResolucionConflictoUi
import cu.mipventax.android.estado.AppViewModel
import cu.mipventax.android.estado.EstadoAppUi
import cu.mipventax.android.ui.componentes.CabeceraPantalla
import cu.mipventax.android.ui.componentes.MatrizQrOffline
import cu.mipventax.android.ui.componentes.PildoraEstado
import cu.mipventax.android.ui.componentes.TipoBanner
import cu.mipventax.designsystem.MIPVentaXEspaciado
import cu.mipventax.designsystem.MIPVentaXTactil

@Composable
fun PantallaSincronizacion(
    estado: EstadoAppUi,
    vm: AppViewModel,
    modifier: Modifier = Modifier,
) {
    val sync = estado.estadoSync
    val localesActivos = remember(estado.locales) { estado.locales.filter { it.activo } }
    val turnosPendientes = remember(estado.turnos) {
        estado.turnos.filter { it.estado == EstadoTurnoUi.PENDIENTE_CONFIRMACION_CIERRE }
    }
    val esMultiusuario = estado.info?.modoUso == ModoUsoUi.MULTIUSUARIO

    var transporte by rememberSaveable { mutableStateOf(sync.transportePreferido) }
    var politica by rememberSaveable { mutableStateOf(sync.politicaConflicto) }
    var relayUrl by rememberSaveable { mutableStateOf(sync.relayUrl ?: "") }
    var relaySala by rememberSaveable { mutableStateOf(sync.relaySala ?: "") }
    var localQrId by rememberSaveable { mutableStateOf(localesActivos.firstOrNull()?.id ?: "") }
    var ssidCustom by rememberSaveable { mutableStateOf("") }
    var qrEntrada by rememberSaveable { mutableStateOf("") }
    var nombreCaja by rememberSaveable { mutableStateOf("") }
    var dirManual by rememberSaveable { mutableStateOf("") }

    LaunchedEffect(localesActivos) {
        if (localQrId.isEmpty() && localesActivos.isNotEmpty()) {
            localQrId = localesActivos.first().id
        }
    }

    LaunchedEffect(sync.transportePreferido, sync.politicaConflicto, sync.relayUrl, sync.relaySala) {
        transporte = sync.transportePreferido
        politica = sync.politicaConflicto
        relayUrl = sync.relayUrl ?: ""
        relaySala = sync.relaySala ?: ""
    }

    Column(
        modifier = modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("pantalla-sincronizacion"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla(
            titulo = "Sincronización",
            subtitulo = "Hotspot móvil, Wi-Fi local (mDNS) y relay cifrado extremo a extremo.",
            accion = {
                PildoraEstado(
                    texto = sync.aviso.etiqueta,
                    tipo = tipoBannerAviso(sync.aviso),
                    icono = Icons.Outlined.Sync,
                    modifier = Modifier.testTag("sync-aviso-pildora"),
                )
            },
        )

        // Contadores de bandeja (`SYN-12`)
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
        ) {
            MiniContadorSync("Pendientes", sync.pendientes.toString(), Modifier.weight(1f))
            MiniContadorSync("Aplicados", sync.aplicados.toString(), Modifier.weight(1f))
            MiniContadorSync("Conflictos", sync.conflictosPendientes.toString(), Modifier.weight(1f))
            MiniContadorSync("Cierres", sync.turnosPorConfirmar.toString(), Modifier.weight(1f))
        }

        if (sync.clavePublicaLocalHex.isNotEmpty()) {
            Text(
                text = "Clave pública local (64 hex): ${sync.clavePublicaLocalHex.take(16)}…",
                style = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }

        if (estado.esPrincipal && !esMultiusuario) {
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(
                    modifier = Modifier.padding(MIPVentaXEspaciado.md),
                    verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
                ) {
                    Text(
                        text = "Activa el modo varios dispositivos",
                        style = MaterialTheme.typography.titleMedium,
                        fontWeight = FontWeight.SemiBold,
                    )
                    Text(
                        text = "Activa multiusuario sin perder datos para vincular cajas secundarias.",
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Button(
                        onClick = { vm.migrarAMultiusuario() },
                        modifier = Modifier
                            .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                            .testTag("btn-sync-migrar-multi"),
                    ) {
                        Text("Activar varios dispositivos")
                    }
                }
            }
        }

        // Transporte y política (`SYN-01..04`, `SYN-13`)
        Card(modifier = Modifier.fillMaxWidth()) {
            Column(
                modifier = Modifier.padding(MIPVentaXEspaciado.md),
                verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
            ) {
                Text(
                    text = "Transporte y política de conflictos",
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                )
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
                ) {
                    ModoTransporteUi.entries.forEach { modo ->
                        FilterChip(
                            selected = transporte == modo,
                            onClick = { transporte = modo },
                            label = { Text(modo.etiqueta) },
                            modifier = Modifier.defaultMinSize(
                                minWidth = MIPVentaXTactil.minimo,
                                minHeight = MIPVentaXTactil.minimo,
                            ),
                        )
                    }
                }
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
                ) {
                    PoliticaConflictoUi.entries.forEach { pol ->
                        FilterChip(
                            selected = politica == pol,
                            onClick = { politica = pol },
                            label = { Text(pol.etiqueta) },
                            modifier = Modifier.defaultMinSize(
                                minWidth = MIPVentaXTactil.minimo,
                                minHeight = MIPVentaXTactil.minimo,
                            ),
                        )
                    }
                }
                if (transporte == ModoTransporteUi.RELAY_E2EE) {
                    OutlinedTextField(
                        value = relayUrl,
                        onValueChange = { relayUrl = it },
                        label = { Text("Servidor relay (host:puerto)") },
                        placeholder = { Text("192.168.1.10:47890") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    OutlinedTextField(
                        value = relaySala,
                        onValueChange = { relaySala = it },
                        label = { Text("Sala opaca (64 hex, opcional)") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                Button(
                    onClick = { vm.configurarSync(transporte, politica, relayUrl, relaySala) },
                    modifier = Modifier
                        .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                        .testTag("btn-sync-guardar-config"),
                ) {
                    Text("Guardar preferencias")
                }
            }
        }

        if (estado.esPrincipal && esMultiusuario) {
            SeccionPrincipalSync(
                estado = estado,
                vm = vm,
                localesActivos = localesActivos.map { it.id to it.nombre },
                localQrId = localQrId,
                onSeleccionarLocalQr = { localQrId = it },
                ssidCustom = ssidCustom,
                onCambiarSsid = { ssidCustom = it },
            )
        }

        if (!estado.esPrincipal) {
            SeccionSecundariaSync(
                estado = estado,
                vm = vm,
                dirManual = dirManual,
                onCambiarDir = { dirManual = it },
                qrEntrada = qrEntrada,
                onCambiarQr = { qrEntrada = it },
                nombreCaja = nombreCaja,
                onCambiarNombreCaja = { nombreCaja = it },
            )
        }

        if (estado.esPrincipal && turnosPendientes.isNotEmpty()) {
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(
                    modifier = Modifier.padding(MIPVentaXEspaciado.md),
                    verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
                ) {
                    Text(
                        text = "Cierres de turno por confirmar",
                        style = MaterialTheme.typography.titleMedium,
                        fontWeight = FontWeight.SemiBold,
                    )
                    turnosPendientes.forEach { turno ->
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text("Turno #${turno.id.take(8)} · ${turno.abiertoPor}")
                            Button(
                                onClick = { vm.confirmarCierreTurno(turno.localId, turno.id) },
                                modifier = Modifier.defaultMinSize(
                                    minWidth = MIPVentaXTactil.minimo,
                                    minHeight = MIPVentaXTactil.minimo,
                                ),
                            ) {
                                Text("Confirmar cierre")
                            }
                        }
                    }
                }
            }
        }

        // Conflictos (`SYN-13`)
        Card(modifier = Modifier.fillMaxWidth()) {
            Column(
                modifier = Modifier.padding(MIPVentaXEspaciado.md),
                verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
            ) {
                Text(
                    text = "Conflictos por resolver",
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                )
                if (estado.conflictosSync.isEmpty()) {
                    Text(
                        text = "Sin conflictos pendientes.",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                } else {
                    estado.conflictosSync.forEach { conf ->
                        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Text("${conf.descripcion} (${conf.tipoEntidad})", fontWeight = FontWeight.Medium)
                            if (estado.esPrincipal) {
                                Row(horizontalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm)) {
                                    OutlinedButton(
                                        onClick = {
                                            vm.resolverConflictoSync(
                                                conf.id,
                                                ResolucionConflictoUi.CONSERVAR_PRINCIPAL,
                                            )
                                        },
                                        modifier = Modifier.defaultMinSize(
                                            minWidth = MIPVentaXTactil.minimo,
                                            minHeight = MIPVentaXTactil.minimo,
                                        ),
                                    ) {
                                        Text("Conservar Principal")
                                    }
                                    Button(
                                        onClick = {
                                            vm.resolverConflictoSync(
                                                conf.id,
                                                ResolucionConflictoUi.APLICAR_SECUNDARIA,
                                            )
                                        },
                                        modifier = Modifier.defaultMinSize(
                                            minWidth = MIPVentaXTactil.minimo,
                                            minHeight = MIPVentaXTactil.minimo,
                                        ),
                                    ) {
                                        Text("Aplicar Secundaria")
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Bandeja persistente (`SYN-07`, `SYN-15`)
        Card(modifier = Modifier.fillMaxWidth()) {
            Column(
                modifier = Modifier.padding(MIPVentaXEspaciado.md),
                verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.xs),
            ) {
                Text(
                    text = "Bandeja de comandos",
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                )
                if (estado.bandejaSync.isEmpty()) {
                    Text(
                        text = "Sin comandos registrados en la bandeja de sincronización.",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                } else {
                    estado.bandejaSync.forEach { cmd ->
                        Text(
                            text = "${cmd.tipoComando} · ${cmd.huella.take(10)}… · ${cmd.estado.etiqueta}",
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun MiniContadorSync(titulo: String, valor: String, modifier: Modifier = Modifier) {
    Card(modifier = modifier) {
        Column(
            modifier = Modifier.padding(MIPVentaXEspaciado.sm),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Text(titulo, style = MaterialTheme.typography.labelSmall, maxLines = 1)
            Text(valor, style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
        }
    }
}

@Composable
private fun SeccionPrincipalSync(
    estado: EstadoAppUi,
    vm: AppViewModel,
    localesActivos: List<Pair<String, String>>,
    localQrId: String,
    onSeleccionarLocalQr: (String) -> Unit,
    ssidCustom: String,
    onCambiarSsid: (String) -> Unit,
) {
    val sync = estado.estadoSync
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.padding(MIPVentaXEspaciado.md),
            verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
        ) {
            Text(
                text = "Receptor y vinculación por QR",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
            )
            Button(
                onClick = { vm.alternarServidorSync() },
                modifier = Modifier
                    .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                    .testTag("btn-sync-servidor"),
            ) {
                Text(if (sync.servidorActivo) "Detener receptor" else "Iniciar receptor LAN")
            }
            sync.direccionServidor?.let { dir ->
                Text(
                    text = "Escuchando en $dir",
                    style = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
                    modifier = Modifier.testTag("txt-sync-dir"),
                )
            }
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
            ) {
                localesActivos.forEach { (id, nombre) ->
                    FilterChip(
                        selected = localQrId == id,
                        onClick = { onSeleccionarLocalQr(id) },
                        label = { Text(nombre) },
                        modifier = Modifier.defaultMinSize(
                            minWidth = MIPVentaXTactil.minimo,
                            minHeight = MIPVentaXTactil.minimo,
                        ),
                    )
                }
            }
            OutlinedButton(
                onClick = { if (localQrId.isNotEmpty()) vm.generarQrVinculacion(localQrId) },
                enabled = localQrId.isNotEmpty(),
                modifier = Modifier
                    .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                    .testTag("btn-sync-generar-qr"),
            ) {
                Text("Generar QR de vinculación")
            }
            estado.qrSync?.let { qr ->
                MatrizQrOffline(
                    contenido = qr.qrTexto,
                    etiqueta = "QR de vinculación para ${qr.localNombre}",
                    tamano = 144.dp,
                )
                Text(
                    text = "${qr.localNombre} · Token ${qr.tokenResumen}",
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.testTag("txt-sync-qr-info"),
                )
            }
            HorizontalDivider()
            OutlinedTextField(
                value = ssidCustom,
                onValueChange = onCambiarSsid,
                label = { Text("SSID sugerido (opcional)") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
            )
            OutlinedButton(
                onClick = { vm.prepararHotspotSync(ssidCustom) },
                modifier = Modifier
                    .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                    .testTag("btn-sync-hotspot"),
            ) {
                Text("Asistente de hotspot")
            }
            estado.hotspotSync?.let { hs ->
                Text(
                    text = "SSID: ${hs.ssid} · Clave WPA2: ${hs.claveWpa2}",
                    style = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
                    modifier = Modifier.testTag("txt-sync-hotspot"),
                )
                hs.pasos.forEachIndexed { i, paso ->
                    Text("${i + 1}. $paso", style = MaterialTheme.typography.bodySmall)
                }
            }
        }
    }
}

@Composable
private fun SeccionSecundariaSync(
    estado: EstadoAppUi,
    vm: AppViewModel,
    dirManual: String,
    onCambiarDir: (String) -> Unit,
    qrEntrada: String,
    onCambiarQr: (String) -> Unit,
    nombreCaja: String,
    onCambiarNombreCaja: (String) -> Unit,
) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.padding(MIPVentaXEspaciado.md),
            verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
        ) {
            Text(
                text = "Conexión con el dispositivo Principal",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
            )
            OutlinedTextField(
                value = dirManual,
                onValueChange = onCambiarDir,
                label = { Text("Dirección host:puerto (opcional)") },
                placeholder = { Text(estado.estadoSync.direccionRemota ?: "192.168.43.1:47832") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
            )
            Row(
                modifier = Modifier.horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.sm),
            ) {
                Button(
                    onClick = { vm.sincronizarAhora(dirManual, false) },
                    modifier = Modifier.defaultMinSize(
                        minWidth = MIPVentaXTactil.minimo,
                        minHeight = MIPVentaXTactil.minimo,
                    ),
                ) {
                    Text("Sincronizar ahora")
                }
                OutlinedButton(
                    onClick = { vm.sincronizarAhora(dirManual, true) },
                    modifier = Modifier.defaultMinSize(
                        minWidth = MIPVentaXTactil.minimo,
                        minHeight = MIPVentaXTactil.minimo,
                    ),
                ) {
                    Text("Copia inicial")
                }
                OutlinedButton(
                    onClick = { vm.descubrirPrincipalesSync() },
                    modifier = Modifier.defaultMinSize(
                        minWidth = MIPVentaXTactil.minimo,
                        minHeight = MIPVentaXTactil.minimo,
                    ),
                ) {
                    Text("Buscar en red")
                }
            }
            HorizontalDivider()
            OutlinedTextField(
                value = qrEntrada,
                onValueChange = onCambiarQr,
                label = { Text("Código QR (MVXSYNC1:…)") },
                modifier = Modifier.fillMaxWidth(),
            )
            OutlinedTextField(
                value = nombreCaja,
                onValueChange = onCambiarNombreCaja,
                label = { Text("Nombre de esta caja / empleado") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
            )
            OutlinedButton(
                onClick = { vm.vincularConQr(qrEntrada, nombreCaja) },
                enabled = qrEntrada.isNotBlank(),
                modifier = Modifier.defaultMinSize(
                    minWidth = MIPVentaXTactil.minimo,
                    minHeight = MIPVentaXTactil.minimo,
                ),
            ) {
                Text("Vincular con código QR")
            }
        }
    }
}

private fun tipoBannerAviso(aviso: AvisoSyncUi): TipoBanner = when (aviso) {
    AvisoSyncUi.AL_DIA -> TipoBanner.EXITO
    AvisoSyncUi.ESPERANDO_PARES, AvisoSyncUi.CONECTANDO, AvisoSyncUi.SINCRONIZANDO -> TipoBanner.INFO
    AvisoSyncUi.CON_CONFLICTOS -> TipoBanner.ADVERTENCIA
    AvisoSyncUi.ERROR, AvisoSyncUi.REVOCADO -> TipoBanner.ERROR
    AvisoSyncUi.SIN_CONEXION -> TipoBanner.OFFLINE
}
