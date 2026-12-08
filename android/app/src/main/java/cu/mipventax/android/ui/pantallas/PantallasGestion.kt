// MOD-09, MOD-10, MOD-11, Multi-local — Registros, Pago electrónico, Perfil y Locales.
package cu.mipventax.android.ui.pantallas

import cu.mipventax.android.datos.EstadoActualizacionUi

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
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
import cu.mipventax.android.datos.EstadoTurnoUi
import cu.mipventax.android.datos.MetodoPagoUi
import cu.mipventax.android.datos.ModoUsoUi
import cu.mipventax.android.datos.NivelToast
import cu.mipventax.android.datos.PerfilUi
import cu.mipventax.android.datos.RolUi
import cu.mipventax.android.datos.RutaApp
import cu.mipventax.android.datos.SeleccionLocalUi
import cu.mipventax.android.estado.AppViewModel
import cu.mipventax.android.estado.EstadoAppUi
import cu.mipventax.android.ui.componentes.BannerEstado
import cu.mipventax.android.ui.componentes.CabeceraPantalla
import cu.mipventax.android.ui.componentes.MatrizQrOffline
import cu.mipventax.android.ui.componentes.PildoraEstado
import cu.mipventax.android.ui.componentes.TarjetaMetrica
import cu.mipventax.android.ui.componentes.TipoBanner
import cu.mipventax.android.ui.componentes.VistaEstadoVacio
import cu.mipventax.android.util.formatearCantidad
import cu.mipventax.android.util.formatearCup
import cu.mipventax.android.util.formatearFecha
import cu.mipventax.android.util.formatearFechaHora
import cu.mipventax.designsystem.MIPVentaXEspaciado
import cu.mipventax.designsystem.MIPVentaXTactil

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun PantallaRegistros(estado: EstadoAppUi, vm: AppViewModel, modifier: Modifier = Modifier) {
    var pestana by rememberSaveable { mutableIntStateOf(0) } // 0=ventas, 1=turnos, 2=clientes, 3=auditoria
    var busqueda by rememberSaveable { mutableStateOf("") }
    var soloMetodo by rememberSaveable { mutableStateOf("todos") }
    var cliNombre by rememberSaveable { mutableStateOf("") }
    var cliCi by rememberSaveable { mutableStateOf("") }
    var cliTel by rememberSaveable { mutableStateOf("") }

    val ventasFiltradas = remember(estado.ventas, busqueda, soloMetodo) {
        val q = busqueda.trim().lowercase()
        estado.ventas.filter { v ->
            val okMetodo = when (soloMetodo) {
                "efectivo" -> v.metodoPago is MetodoPagoUi.Efectivo
                "transferencia" -> v.metodoPago is MetodoPagoUi.Transferencia
                else -> true
            }
            val ref = (v.metodoPago as? MetodoPagoUi.Transferencia)?.numeroTransaccion ?: ""
            okMetodo && (
                q.isEmpty() ||
                    v.vendedor.lowercase().contains(q) ||
                    ref.lowercase().contains(q) ||
                    v.detalles.any { it.nombre.lowercase().contains(q) }
                )
        }
    }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-registros"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla(
            titulo = "Registros",
            subtitulo = "Ventas, turnos, clientes fijos y auditoría (disponible en solo lectura)",
        )

        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf(
                0 to "Ventas (${estado.ventas.size})",
                1 to "Turnos (${estado.turnos.size})",
                2 to "Clientes (${estado.clientes.size})",
                3 to "Auditoría (${estado.auditoria.size})",
            ).forEach { (idx, etq) ->
                FilterChip(
                    selected = pestana == idx,
                    onClick = { pestana = idx },
                    label = { Text(etq) },
                    modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                )
            }
        }

        when (pestana) {
            0 -> {
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    TarjetaMetrica("Comprobantes", "${ventasFiltradas.size}", "Filtrados", Modifier.weight(1f))
                    TarjetaMetrica(
                        "Total",
                        formatearCup(ventasFiltradas.sumOf { it.totalCentavos }),
                        "Ganancia ${formatearCup(ventasFiltradas.sumOf { it.gananciaBrutaCentavos })}",
                        Modifier.weight(1f),
                    )
                }
                OutlinedTextField(
                    value = busqueda,
                    onValueChange = { busqueda = it },
                    label = { Text("Buscar por vendedor, producto o referencia") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf("todos" to "Todos", "efectivo" to "Efectivo", "transferencia" to "Transferencia").forEach { (k, l) ->
                        FilterChip(
                            selected = soloMetodo == k,
                            onClick = { soloMetodo = k },
                            label = { Text(l) },
                            modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                        )
                    }
                }
                if (ventasFiltradas.isEmpty()) {
                    VistaEstadoVacio("Sin ventas", "No hay comprobantes que coincidan con el filtro.")
                } else {
                    ventasFiltradas.take(100).forEach { v ->
                        OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                            Column(
                                modifier = Modifier.padding(MIPVentaXEspaciado.sm),
                                verticalArrangement = Arrangement.spacedBy(4.dp),
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(formatearFechaHora(v.fechaMs), style = MaterialTheme.typography.titleMedium)
                                    Text(
                                        formatearCup(v.totalCentavos),
                                        style = MaterialTheme.typography.titleMedium.copy(
                                            fontWeight = FontWeight.Bold,
                                            fontFeatureSettings = "tnum",
                                        ),
                                    )
                                }
                                Text(
                                    v.detalles.joinToString(", ") { "${formatearCantidad(it.cantidadMilesimas)}× ${it.nombre}" },
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                                val metodo = when (val m = v.metodoPago) {
                                    MetodoPagoUi.Efectivo -> "Efectivo"
                                    is MetodoPagoUi.Transferencia -> "${m.canal ?: "Transferencia"} · Ref ${m.numeroTransaccion}"
                                }
                                Text("$metodo · ${v.vendedor}", style = MaterialTheme.typography.labelSmall)
                            }
                        }
                    }
                }
            }
            1 -> {
                if (estado.turnos.isEmpty()) {
                    VistaEstadoVacio("Sin turnos", "Aún no se ha abierto ningún turno en este local.")
                } else {
                    estado.turnos.forEach { t ->
                        OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(MIPVentaXEspaciado.sm),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Column {
                                    Text(formatearFechaHora(t.abiertoEnMs), style = MaterialTheme.typography.bodyLarge)
                                    Text(
                                        "Abrió: ${t.abiertoPor} · Fondo ${formatearCup(t.fondoInicialCentavos)}",
                                        style = MaterialTheme.typography.labelSmall,
                                    )
                                }
                                PildoraEstado(
                                    when (t.estado) {
                                        EstadoTurnoUi.ABIERTO -> "Abierto"
                                        EstadoTurnoUi.PENDIENTE_CONFIRMACION_CIERRE -> "Pendiente"
                                        EstadoTurnoUi.CERRADO -> "Cerrado"
                                    },
                                    if (t.estado == EstadoTurnoUi.ABIERTO) TipoBanner.EXITO else TipoBanner.NEUTRO,
                                )
                            }
                        }
                    }
                }
            }
            2 -> {
                if (!estado.esVistaConsolidada && !estado.licenciaBloqueada) {
                    Card(
                        modifier = Modifier.fillMaxWidth(),
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
                    ) {
                        Column(
                            modifier = Modifier.padding(MIPVentaXEspaciado.md),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Text("Registrar cliente fijo", style = MaterialTheme.typography.titleMedium)
                            OutlinedTextField(cliNombre, { cliNombre = it }, label = { Text("Nombre completo *") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                            OutlinedTextField(cliCi, { cliCi = it }, label = { Text("Carné de identidad (11 dígitos) *") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                            OutlinedTextField(cliTel, { cliTel = it }, label = { Text("Teléfono (opcional)") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                            Button(
                                onClick = {
                                    if (cliNombre.isBlank() || cliCi.trim().length != 11) {
                                        vm.notificar(NivelToast.ERROR, "Datos inválidos", "El CI cubano debe tener 11 dígitos.")
                                    } else {
                                        vm.crearCliente(cliNombre, cliCi, cliTel.ifBlank { null })
                                        cliNombre = ""
                                        cliCi = ""
                                        cliTel = ""
                                    }
                                },
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                            ) {
                                Text("Guardar cliente")
                            }
                        }
                    }
                }
                if (estado.clientes.isEmpty()) {
                    VistaEstadoVacio("Sin clientes fijos", "Registra clientes habituales para asociarlos en POS.")
                } else {
                    estado.clientes.forEach { c ->
                        OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                            Column(modifier = Modifier.padding(MIPVentaXEspaciado.sm)) {
                                Text(c.nombre, style = MaterialTheme.typography.titleMedium)
                                Text(
                                    "CI ${c.ci}${c.telefono?.let { " · $it" } ?: ""}",
                                    style = MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace),
                                )
                            }
                        }
                    }
                }
            }
            else -> {
                if (estado.auditoria.isEmpty()) {
                    VistaEstadoVacio("Sin eventos de auditoría", "Aquí aparecerán las acciones registradas.")
                } else {
                    estado.auditoria.take(100).forEach { a ->
                        OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(MIPVentaXEspaciado.sm),
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Text("${a.entidad} · ${a.accion}", style = MaterialTheme.typography.bodyMedium)
                                    Text(formatearFechaHora(a.fechaMs), style = MaterialTheme.typography.labelSmall)
                                }
                                Text(a.autor, style = MaterialTheme.typography.labelSmall)
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun PantallaPagoElectronico(estado: EstadoAppUi, vm: AppViewModel, modifier: Modifier = Modifier) {
    var numTarjeta by rememberSaveable { mutableStateOf("") }
    var etqTarjeta by rememberSaveable { mutableStateOf("") }
    var numTel by rememberSaveable { mutableStateOf("") }
    var etqTel by rememberSaveable { mutableStateOf("") }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-pago-electronico"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla(
            titulo = "Pago electrónico",
            subtitulo = "Tarjetas (cifradas y enmascaradas), teléfonos y QR 100 % offline (Transfermóvil / EnZona)",
        )
        if (!estado.esPrincipal) {
            BannerEstado(TipoBanner.INFO, "Modo lectura", "Puedes mostrar los QR al cliente; solo Principal edita cuentas.")
        }
        if (estado.esVistaConsolidada) {
            BannerEstado(TipoBanner.INFO, "Selecciona un local", "Cada local configura sus cuentas de cobro.")
        } else {
            if (estado.esPrincipal) {
                Card(
                    modifier = Modifier.fillMaxWidth(),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
                ) {
                    Column(
                        modifier = Modifier.padding(MIPVentaXEspaciado.md),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Text("Agregar tarjeta CUP (16 dígitos)", style = MaterialTheme.typography.titleMedium)
                        OutlinedTextField(numTarjeta, { numTarjeta = it }, label = { Text("Número de tarjeta") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        OutlinedTextField(etqTarjeta, { etqTarjeta = it }, label = { Text("Etiqueta (ej. BPA Principal)") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        Button(
                            onClick = {
                                val limpio = numTarjeta.replace(Regex("\\s+"), "")
                                if (limpio.length != 16 || !limpio.all { it.isDigit() }) {
                                    vm.notificar(NivelToast.ERROR, "Tarjeta inválida", "Debe contener exactamente 16 dígitos.")
                                } else {
                                    vm.guardarTarjeta(limpio, etqTarjeta)
                                    numTarjeta = ""
                                    etqTarjeta = ""
                                }
                            },
                            modifier = Modifier
                                .fillMaxWidth()
                                .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                        ) {
                            Text("Guardar tarjeta")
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
                        Text("Agregar teléfono de confirmación", style = MaterialTheme.typography.titleMedium)
                        OutlinedTextField(numTel, { numTel = it }, label = { Text("Número (ej. 51234567)") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        OutlinedTextField(etqTel, { etqTel = it }, label = { Text("Etiqueta") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        Button(
                            onClick = {
                                if (numTel.isBlank()) {
                                    vm.notificar(NivelToast.ERROR, "Teléfono requerido", "Escribe un número cubano válido.")
                                } else {
                                    vm.guardarTelefono(numTel, etqTel)
                                    numTel = ""
                                    etqTel = ""
                                }
                            },
                            modifier = Modifier
                                .fillMaxWidth()
                                .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                        ) {
                            Text("Guardar teléfono")
                        }
                    }
                }
            }
            estado.tarjetas.forEach { t ->
                OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(MIPVentaXEspaciado.md),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(t.etiqueta, style = MaterialTheme.typography.titleMedium)
                            Text(
                                t.numeroEnmascarado,
                                style = MaterialTheme.typography.bodyLarge.copy(fontFamily = FontFamily.Monospace),
                            )
                            Text("Cifrada en SQLCipher (PAN completo oculto)", style = MaterialTheme.typography.labelSmall)
                        }
                        MatrizQrOffline(
                            contenido = "TRANSFERMOVIL|CARD|${t.numeroEnmascarado}|${t.etiqueta}",
                            etiqueta = t.etiqueta,
                            tamano = 96.dp,
                        )
                    }
                }
            }
            estado.telefonos.forEach { tel ->
                OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(MIPVentaXEspaciado.md),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(tel.etiqueta, style = MaterialTheme.typography.titleMedium)
                            Text(tel.numero, style = MaterialTheme.typography.bodyLarge.copy(fontFamily = FontFamily.Monospace))
                        }
                        MatrizQrOffline(
                            contenido = "TRANSFERMOVIL|TEL|${tel.numero}|${tel.etiqueta}",
                            etiqueta = tel.numero,
                            tamano = 96.dp,
                        )
                    }
                }
            }
            if (estado.tarjetas.isEmpty() && estado.telefonos.isEmpty()) {
                VistaEstadoVacio("Sin cuentas de cobro", "Registra una tarjeta o teléfono para mostrar QR offline en mostrador.")
            }
        }
    }
}

@Composable
fun BloqueoActualizacionOverlay(vm: AppViewModel, modifier: Modifier = Modifier) {
    val act by vm.actualizacion.collectAsState()
    if (act.obligatoria &&
        (act.estado == EstadoActualizacionUi.BLOQUEADA_OBLIGATORIA ||
            act.estado == EstadoActualizacionUi.LISTO_PARA_REINICIAR)
    ) {
        Surface(
            modifier = modifier.fillMaxSize().testTag("bloqueo-actualizacion"),
            color = MaterialTheme.colorScheme.surface,
        ) {
            Column(
                modifier = Modifier.fillMaxSize().padding(24.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically),
            ) {
                Text(
                    text = "Actualización obligatoria requerida",
                    style = MaterialTheme.typography.headlineSmall,
                )
                Text(
                    text = "Debes instalar esta versión para continuar usando MIPVentaX.",
                    style = MaterialTheme.typography.bodyMedium,
                )
                Text(
                    text = "v${act.versionActual} -> v${act.versionDisponible ?: "—"}",
                    style = MaterialTheme.typography.bodyMedium,
                )
                if (act.respaldoPrevioRuta != null) {
                    Text(
                        text = "Respaldo automático previo (SEC-09): ${act.respaldoPrevioRuta}",
                        style = MaterialTheme.typography.bodySmall,
                        modifier = Modifier.testTag("respaldo-previo-badge"),
                    )
                }
                if (act.estado == EstadoActualizacionUi.BLOQUEADA_OBLIGATORIA) {
                    BotonPrimario(
                        texto = "Descargar e instalar",
                        onClick = { vm.instalarActualizacion() },
                        modifier = Modifier.testTag("btn-blq-instalar-actualizacion"),
                    )
                } else {
                    BotonPrimario(
                        texto = "Reiniciar para aplicar",
                        onClick = { vm.reiniciarTrasActualizar() },
                        modifier = Modifier.testTag("btn-blq-reiniciar-actualizacion"),
                    )
                }
            }
        }
    }
}

@Composable
fun PantallaPerfil(estado: EstadoAppUi, vm: AppViewModel, modifier: Modifier = Modifier) {
    var nombre by rememberSaveable { mutableStateOf("") }
    var apellidos by rememberSaveable { mutableStateOf("") }
    var ci by rememberSaveable { mutableStateOf("") }
    var telefono by rememberSaveable { mutableStateOf("") }
    var negocio by rememberSaveable { mutableStateOf("") }

    LaunchedEffect(estado.perfil) {
        estado.perfil?.let { p ->
            nombre = p.nombre
            apellidos = p.apellidos
            ci = p.ci ?: ""
            telefono = p.telefono ?: ""
            negocio = p.nombreNegocio
        }
    }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-perfil"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla("Perfil", "Identidad del negocio y responsable en comprobantes locales")
        if (!estado.esPrincipal) {
            BannerEstado(
                tipo = TipoBanner.INFO,
                titulo = "Solo lectura",
                mensaje = "Solo lectura en dispositivo secundario. Únicamente el principal puede editar el perfil.",
            )
        }
        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
        ) {
            Column(
                modifier = Modifier.padding(MIPVentaXEspaciado.md),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                OutlinedTextField(
                    value = negocio,
                    onValueChange = { negocio = it },
                    label = { Text("Nombre del negocio *") },
                    singleLine = true,
                    enabled = estado.esPrincipal,
                    modifier = Modifier.fillMaxWidth(),
                )
                OutlinedTextField(
                    value = nombre,
                    onValueChange = { nombre = it },
                    label = { Text("Nombre *") },
                    singleLine = true,
                    enabled = estado.esPrincipal,
                    modifier = Modifier.fillMaxWidth(),
                )
                OutlinedTextField(
                    value = apellidos,
                    onValueChange = { apellidos = it },
                    label = { Text("Apellidos") },
                    singleLine = true,
                    enabled = estado.esPrincipal,
                    modifier = Modifier.fillMaxWidth(),
                )
                OutlinedTextField(
                    value = ci,
                    onValueChange = { ci = it },
                    label = { Text("Carné de identidad (opcional)") },
                    singleLine = true,
                    enabled = estado.esPrincipal,
                    modifier = Modifier.fillMaxWidth(),
                )
                OutlinedTextField(
                    value = telefono,
                    onValueChange = { telefono = it },
                    label = { Text("Teléfono (opcional)") },
                    singleLine = true,
                    enabled = estado.esPrincipal,
                    modifier = Modifier.fillMaxWidth(),
                )
                if (estado.esPrincipal) {
                    Button(
                        onClick = {
                            if (nombre.isBlank() || negocio.isBlank()) {
                                vm.notificar(
                                    NivelToast.ERROR,
                                    "Campos requeridos",
                                    "Completa nombre y nombre del negocio.",
                                )
                            } else {
                                vm.guardarPerfil(
                                    PerfilUi(
                                        nombre = nombre.trim(),
                                        apellidos = apellidos.trim(),
                                        ci = ci.trim().ifEmpty { null },
                                        telefono = telefono.trim().ifEmpty { null },
                                        nombreNegocio = negocio.trim(),
                                        logoPath = estado.perfil?.logoPath,
                                        tarjetaPagoId = estado.perfil?.tarjetaPagoId,
                                        telefonoPagoId = estado.perfil?.telefonoPagoId,
                                        rol = estado.info?.rol ?: RolUi.PRINCIPAL,
                                        modoUso = estado.info?.modoUso ?: ModoUsoUi.MONO_USUARIO,
                                    ),
                                )
                            }
                        },
                        modifier = Modifier
                            .fillMaxWidth()
                            .defaultMinSize(
                                minWidth = MIPVentaXTactil.minimo,
                                minHeight = MIPVentaXTactil.minimo,
                            )
                            .testTag("btn-guardar-perfil"),
                    ) {
                        Text("Guardar perfil")
                    }
                }
            }
        }
    }
}

@Composable
fun PantallaLocales(estado: EstadoAppUi, vm: AppViewModel, modifier: Modifier = Modifier) {
    var nuevoNombre by rememberSaveable { mutableStateOf("") }
    var nuevaDireccion by rememberSaveable { mutableStateOf("") }
    var editandoId by rememberSaveable { mutableStateOf<String?>(null) }
    var editNombre by rememberSaveable { mutableStateOf("") }
    var editDireccion by rememberSaveable { mutableStateOf("") }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-locales"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla(
            titulo = "Locales",
            subtitulo = "Gestión multi-local (tiendas, puntos de venta y almacenes)",
        )
        if (!estado.esPrincipal) {
            BannerEstado(TipoBanner.ADVERTENCIA, "Solo Principal", "Los locales solo se administran desde el dispositivo principal.")
        } else {
            Card(
                modifier = Modifier.fillMaxWidth(),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
            ) {
                Column(
                    modifier = Modifier.padding(MIPVentaXEspaciado.md),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Text("Crear nuevo local", style = MaterialTheme.typography.titleMedium)
                    OutlinedTextField(
                        nuevoNombre,
                        { nuevoNombre = it },
                        label = { Text("Nombre del local *") },
                        singleLine = true,
                        modifier = Modifier
                            .fillMaxWidth()
                            .testTag("input-local-nombre"),
                    )
                    OutlinedTextField(
                        nuevaDireccion,
                        { nuevaDireccion = it },
                        label = { Text("Dirección (opcional)") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Button(
                        onClick = {
                            if (nuevoNombre.isBlank()) {
                                vm.notificar(NivelToast.ERROR, "Nombre requerido", "Escribe el nombre del local.")
                            } else {
                                vm.crearLocal(nuevoNombre, nuevaDireccion.ifBlank { null })
                                nuevoNombre = ""
                                nuevaDireccion = ""
                            }
                        },
                        modifier = Modifier
                            .fillMaxWidth()
                            .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                            .testTag("btn-crear-local"),
                    ) {
                        Text("Crear local")
                    }
                }
            }

            estado.locales.forEach { loc ->
                val activoSel = (estado.localActivo as? SeleccionLocalUi.Unico)?.localId == loc.id
                OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                    Column(
                        modifier = Modifier.padding(MIPVentaXEspaciado.md),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        if (editandoId == loc.id) {
                            OutlinedTextField(editNombre, { editNombre = it }, label = { Text("Nombre") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                            OutlinedTextField(editDireccion, { editDireccion = it }, label = { Text("Dirección") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Button(
                                    onClick = {
                                        vm.editarLocal(loc.id, editNombre, editDireccion.ifBlank { null })
                                        editandoId = null
                                    },
                                    modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                                ) { Text("Guardar") }
                                TextButton(
                                    onClick = { editandoId = null },
                                    modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                                ) { Text("Cancelar") }
                            }
                        } else {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(loc.nombre, style = MaterialTheme.typography.titleMedium)
                                    Text(
                                        "${loc.direccion ?: "Sin dirección"} · Creado ${formatearFecha(loc.creadoEnMs)}",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    )
                                }
                                PildoraEstado(
                                    when {
                                        !loc.activo -> "Inactivo"
                                        activoSel -> "Activo"
                                        else -> "Disponible"
                                    },
                                    when {
                                        !loc.activo -> TipoBanner.NEUTRO
                                        activoSel -> TipoBanner.EXITO
                                        else -> TipoBanner.INFO
                                    },
                                )
                            }
                            if (loc.activo) {
                                HorizontalDivider()
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    if (!activoSel) {
                                        FilledTonalButton(
                                            onClick = { vm.seleccionarLocal(SeleccionLocalUi.Unico(loc.id)) },
                                            modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                                        ) { Text("Activar") }
                                    }
                                    OutlinedButton(
                                        onClick = {
                                            editandoId = loc.id
                                            editNombre = loc.nombre
                                            editDireccion = loc.direccion ?: ""
                                        },
                                        modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                                    ) { Text("Editar") }
                                    if (estado.locales.count { it.activo } > 1) {
                                        TextButton(
                                            onClick = { vm.desactivarLocal(loc.id, loc.nombre) },
                                            modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                                        ) { Text("Desactivar") }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/**
 * UI-11 / USR-02 / USR-05 / USR-06 / USR-07 — Gestión de empleados y dispositivos secundarios (solo Principal).
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun PantallaEmpleados(estado: EstadoAppUi, vm: AppViewModel, modifier: Modifier = Modifier) {
    val localesActivos = remember(estado.locales) { estado.locales.filter { it.activo } }
    var nombreEmp by rememberSaveable { mutableStateOf("") }
    var dispositivoId by rememberSaveable { mutableStateOf("") }
    var claveHex by rememberSaveable { mutableStateOf("") }
    var localSel by rememberSaveable(localesActivos.size) {
        mutableStateOf(localesActivos.firstOrNull()?.id ?: "")
    }
    var localQrSel by rememberSaveable(localesActivos.size) {
        mutableStateOf(localesActivos.firstOrNull()?.id ?: "")
    }
    var filtroLocalId by rememberSaveable { mutableStateOf("") }
    var busqueda by rememberSaveable { mutableStateOf("") }
    var filtroEstado by rememberSaveable { mutableStateOf("todas") }
    var reasignandoDisp by rememberSaveable { mutableStateOf<String?>(null) }
    var confirmRevocarDisp by rememberSaveable { mutableStateOf<String?>(null) }

    LaunchedEffect(localesActivos) {
        if (localSel.isEmpty() && localesActivos.isNotEmpty()) {
            localSel = localesActivos.first().id
        }
        if (localQrSel.isEmpty() && localesActivos.isNotEmpty()) {
            localQrSel = localesActivos.first().id
        }
    }

    val lista = remember(estado.vinculaciones, filtroEstado, filtroLocalId, busqueda) {
        val q = busqueda.trim().lowercase()
        estado.vinculaciones.filter { v ->
            val okEstado = when (filtroEstado) {
                "activas" -> v.activa
                "revocadas" -> !v.activa
                else -> true
            }
            val okLocal = filtroLocalId.isEmpty() || v.localId == filtroLocalId
            val okTexto = q.isEmpty() ||
                v.nombreEmpleado.lowercase().contains(q) ||
                v.dispositivoId.lowercase().contains(q) ||
                v.localNombre.lowercase().contains(q)
            okEstado && okLocal && okTexto
        }
    }
    val totalActivas = remember(estado.vinculaciones) { estado.vinculaciones.count { it.activa } }
    val totalRevocadas = remember(estado.vinculaciones) { estado.vinculaciones.count { !it.activa } }
    val totalRevPend = remember(estado.vinculaciones) {
        estado.vinculaciones.count { !it.activa && it.revocacionConfirmadaEnMs == null }
    }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-empleados"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla(
            "Empleados",
            "Vincula dispositivos secundarios, asigna su local y revoca el acceso cuando sea necesario.",
        )

        if (!estado.esPrincipal) {
            BannerEstado(
                tipo = TipoBanner.ADVERTENCIA,
                titulo = "Solo dispositivo principal",
                mensaje = "Tu dispositivo con rol Secundaria no tiene permiso para gestionar empleados.",
                codigo = "MVX-ROL-001",
            )
            return
        }

        if (!estado.esMultiusuario) {
            Card(
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("card-migrar-multi"),
                colors = CardDefaults.cardColors(
                    containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
                ),
            ) {
                Column(
                    modifier = Modifier.padding(MIPVentaXEspaciado.md),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    PildoraEstado("Un solo dispositivo", TipoBanner.INFO)
                    Text("Activa el modo varios dispositivos", style = MaterialTheme.typography.titleLarge)
                    Text(
                        "Ahora operas en un solo dispositivo. Puedes migrar a varios dispositivos sin perder " +
                            "ningún dato; la licencia del dueño cubre todas las secundarias.",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Button(
                        onClick = { vm.migrarAMultiusuario() },
                        modifier = Modifier
                            .defaultMinSize(
                                minWidth = MIPVentaXTactil.minimo,
                                minHeight = MIPVentaXTactil.minimo,
                            )
                            .testTag("btn-migrar-multi"),
                    ) {
                        Text("Activar varios dispositivos")
                    }
                }
            }
            return
        }

        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            PildoraEstado("$totalActivas activa(s)", TipoBanner.EXITO)
            if (totalRevocadas > 0) {
                PildoraEstado("$totalRevocadas revocada(s)", TipoBanner.ERROR)
            }
            if (totalRevPend > 0) {
                PildoraEstado("$totalRevPend pendiente(s) de sync", TipoBanner.ADVERTENCIA)
            }
        }

        Card(
            modifier = Modifier
                .fillMaxWidth()
                .testTag("card-invitar-qr-empleado"),
            colors = CardDefaults.cardColors(
                containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
            ),
        ) {
            Column(
                modifier = Modifier.padding(MIPVentaXEspaciado.md),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("Invitar empleado por código QR", style = MaterialTheme.typography.titleMedium)
                Text(
                    "Elige el local y genera un código QR efímero (15 min) para vincular la caja secundaria.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    localesActivos.forEach { loc ->
                        FilterChip(
                            selected = localQrSel == loc.id,
                            onClick = { localQrSel = loc.id },
                            label = { Text(loc.nombre) },
                            modifier = Modifier.defaultMinSize(
                                minWidth = MIPVentaXTactil.minimo,
                                minHeight = MIPVentaXTactil.minimo,
                            ),
                        )
                    }
                }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(
                        onClick = { if (localQrSel.isNotEmpty()) vm.generarQrVinculacion(localQrSel) },
                        enabled = localQrSel.isNotEmpty(),
                        modifier = Modifier
                            .defaultMinSize(
                                minWidth = MIPVentaXTactil.minimo,
                                minHeight = MIPVentaXTactil.minimo,
                            )
                            .testTag("btn-generar-qr-empleado"),
                    ) {
                        Text("Generar QR de vinculación")
                    }
                    OutlinedButton(
                        onClick = { vm.navegar(RutaApp.SINCRONIZACION) },
                        modifier = Modifier
                            .defaultMinSize(
                                minWidth = MIPVentaXTactil.minimo,
                                minHeight = MIPVentaXTactil.minimo,
                            )
                            .testTag("btn-emp-ir-sync"),
                    ) {
                        Text("Sincronización")
                    }
                }
                estado.qrSync?.let { qr ->
                    MatrizQrOffline(
                        contenido = qr.qrTexto,
                        etiqueta = "QR de invitación para ${qr.localNombre}",
                        tamano = 148.dp,
                    )
                    Text(
                        text = "${qr.localNombre} · Token ${qr.tokenResumen} · " +
                            "Expira: ${formatearFechaHora(qr.expiraEnMs)}",
                        style = MaterialTheme.typography.bodySmall,
                        modifier = Modifier.testTag("txt-emp-qr-info"),
                    )
                }
            }
        }

        Card(
            modifier = Modifier
                .fillMaxWidth()
                .testTag("form-vincular-empleado"),
            colors = CardDefaults.cardColors(
                containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
            ),
        ) {
            Column(
                modifier = Modifier.padding(MIPVentaXEspaciado.md),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("Registro manual de dispositivo", style = MaterialTheme.typography.titleMedium)
                OutlinedTextField(
                    value = nombreEmp,
                    onValueChange = { nombreEmp = it },
                    label = { Text("Nombre del empleado *") },
                    placeholder = { Text("Ej. Ana López (Caja 1)") },
                    singleLine = true,
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("campo-emp-nombre"),
                )
                OutlinedTextField(
                    value = dispositivoId,
                    onValueChange = { dispositivoId = it },
                    label = { Text("ID del dispositivo *") },
                    placeholder = { Text("Ej. android-ana-01") },
                    singleLine = true,
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("campo-emp-disp"),
                )
                OutlinedTextField(
                    value = claveHex,
                    onValueChange = { claveHex = it },
                    label = { Text("Clave pública (64 hex, opcional)") },
                    placeholder = { Text("Vacío = generar huella provisional") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                Text("Local asignado:", style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    localesActivos.forEach { loc ->
                        FilterChip(
                            selected = localSel == loc.id,
                            onClick = { localSel = loc.id },
                            label = { Text(loc.nombre) },
                            modifier = Modifier.defaultMinSize(
                                minWidth = MIPVentaXTactil.minimo,
                                minHeight = MIPVentaXTactil.minimo,
                            ),
                        )
                    }
                }
                Button(
                    onClick = {
                        if (nombreEmp.isNotBlank() && dispositivoId.isNotBlank() && localSel.isNotBlank()) {
                            vm.vincularSecundaria(
                                nombreEmp,
                                localSel,
                                dispositivoId,
                                claveHex.ifBlank { null },
                            )
                            nombreEmp = ""
                            dispositivoId = ""
                            claveHex = ""
                        }
                    },
                    enabled = nombreEmp.isNotBlank() && dispositivoId.isNotBlank() && localSel.isNotBlank(),
                    modifier = Modifier
                        .defaultMinSize(
                            minWidth = MIPVentaXTactil.minimo,
                            minHeight = MIPVentaXTactil.minimo,
                        )
                        .testTag("btn-vincular-empleado"),
                ) {
                    Text("Vincular dispositivo")
                }
            }
        }

        OutlinedTextField(
            value = busqueda,
            onValueChange = { busqueda = it },
            label = { Text("Buscar empleado o dispositivo") },
            singleLine = true,
            modifier = Modifier
                .fillMaxWidth()
                .testTag("campo-emp-buscar"),
        )

        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            FilterChip(
                selected = filtroEstado == "todas",
                onClick = { filtroEstado = "todas" },
                label = { Text("Todas (${estado.vinculaciones.size})") },
                modifier = Modifier.defaultMinSize(
                    minWidth = MIPVentaXTactil.minimo,
                    minHeight = MIPVentaXTactil.minimo,
                ),
            )
            FilterChip(
                selected = filtroEstado == "activas",
                onClick = { filtroEstado = "activas" },
                label = { Text("Activas ($totalActivas)") },
                modifier = Modifier.defaultMinSize(
                    minWidth = MIPVentaXTactil.minimo,
                    minHeight = MIPVentaXTactil.minimo,
                ),
            )
            FilterChip(
                selected = filtroEstado == "revocadas",
                onClick = { filtroEstado = "revocadas" },
                label = { Text("Revocadas ($totalRevocadas)") },
                modifier = Modifier.defaultMinSize(
                    minWidth = MIPVentaXTactil.minimo,
                    minHeight = MIPVentaXTactil.minimo,
                ),
            )
        }

        if (estado.locales.size > 1) {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                FilterChip(
                    selected = filtroLocalId.isEmpty(),
                    onClick = { filtroLocalId = "" },
                    label = { Text("Todos los locales") },
                    modifier = Modifier.defaultMinSize(
                        minWidth = MIPVentaXTactil.minimo,
                        minHeight = MIPVentaXTactil.minimo,
                    ),
                )
                estado.locales.forEach { loc ->
                    FilterChip(
                        selected = filtroLocalId == loc.id,
                        onClick = { filtroLocalId = loc.id },
                        label = { Text(loc.nombre) },
                        modifier = Modifier.defaultMinSize(
                            minWidth = MIPVentaXTactil.minimo,
                            minHeight = MIPVentaXTactil.minimo,
                        ),
                    )
                }
            }
        }

        if (lista.isEmpty()) {
            VistaEstadoVacio(
                titulo = "Sin dispositivos secundarios vinculados",
                descripcion = "Vincula el teléfono o equipo de un empleado y asígnale su local para comenzar.",
            )
        } else {
            lista.forEach { v ->
                OutlinedCard(
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("fila-emp-${v.dispositivoId}"),
                    border = BorderStroke(
                        1.dp,
                        if (v.activa) {
                            MaterialTheme.colorScheme.outlineVariant
                        } else {
                            MaterialTheme.colorScheme.error
                        },
                    ),
                ) {
                    Column(
                        modifier = Modifier.padding(MIPVentaXEspaciado.md),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = v.nombreEmpleado,
                                    style = MaterialTheme.typography.titleMedium,
                                    fontWeight = FontWeight.SemiBold,
                                )
                                Text(
                                    text = "${v.dispositivoId} · ${v.localNombre}",
                                    style = MaterialTheme.typography.labelSmall,
                                    fontFamily = FontFamily.Monospace,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            PildoraEstado(
                                texto = if (v.activa) "Activo" else "Revocado",
                                tipo = if (v.activa) TipoBanner.EXITO else TipoBanner.ERROR,
                            )
                        }
                        Text(
                            text = "Vinculado: ${formatearFecha(v.creadoEnMs)}" +
                                (v.revocadaEnMs?.let { " · Revocado: ${formatearFecha(it)}" } ?: ""),
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        if (!v.activa) {
                            val textoRev = v.revocacionConfirmadaEnMs?.let {
                                "Bloqueo confirmado en sync (${formatearFecha(it)})"
                            } ?: "Pendiente del próximo sync"
                            Text(
                                text = textoRev,
                                style = MaterialTheme.typography.labelSmall,
                                color = if (v.revocacionConfirmadaEnMs != null) {
                                    MaterialTheme.colorScheme.onSurfaceVariant
                                } else {
                                    MaterialTheme.colorScheme.error
                                },
                                modifier = Modifier.testTag("estado-rev-${v.dispositivoId}"),
                            )
                            if (v.revocacionConfirmadaEnMs == null) {
                                OutlinedButton(
                                    onClick = { vm.reenviarCierreRemoto(v.dispositivoId, v.nombreEmpleado) },
                                    modifier = Modifier
                                        .defaultMinSize(
                                            minWidth = MIPVentaXTactil.minimo,
                                            minHeight = MIPVentaXTactil.minimo,
                                        )
                                        .testTag("btn-reenviar-cierre-${v.dispositivoId}"),
                                ) {
                                    Text("Reenviar cierre remoto")
                                }
                            }
                        } else {
                            HorizontalDivider()
                            if (reasignandoDisp == v.dispositivoId) {
                                Text(
                                    "Elige el nuevo local (recibirá copia cifrada al sincronizar):",
                                    style = MaterialTheme.typography.labelLarge,
                                )
                                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    localesActivos.forEach { loc ->
                                        FilledTonalButton(
                                            onClick = {
                                                vm.reasignarLocalSecundaria(v.dispositivoId, loc.id)
                                                reasignandoDisp = null
                                            },
                                            modifier = Modifier
                                                .defaultMinSize(
                                                    minWidth = MIPVentaXTactil.minimo,
                                                    minHeight = MIPVentaXTactil.minimo,
                                                )
                                                .testTag("btn-mover-${v.dispositivoId}-${loc.id}"),
                                        ) {
                                            Text(loc.nombre)
                                        }
                                    }
                                    TextButton(
                                        onClick = { reasignandoDisp = null },
                                        modifier = Modifier.defaultMinSize(
                                            minWidth = MIPVentaXTactil.minimo,
                                            minHeight = MIPVentaXTactil.minimo,
                                        ),
                                    ) { Text("Cancelar") }
                                }
                            } else if (confirmRevocarDisp == v.dispositivoId) {
                                Text(
                                    text = "¿Confirmas revocar el acceso de ${v.nombreEmpleado}? " +
                                        "Se bloqueará en su próximo sync.",
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = MaterialTheme.colorScheme.error,
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    Button(
                                        onClick = {
                                            vm.revocarSecundaria(v.localId, v.dispositivoId, v.nombreEmpleado)
                                            confirmRevocarDisp = null
                                        },
                                        modifier = Modifier
                                            .defaultMinSize(
                                                minWidth = MIPVentaXTactil.minimo,
                                                minHeight = MIPVentaXTactil.minimo,
                                            )
                                            .testTag("btn-confirmar-revocar-${v.dispositivoId}"),
                                    ) { Text("Revocar acceso") }
                                    TextButton(
                                        onClick = { confirmRevocarDisp = null },
                                        modifier = Modifier.defaultMinSize(
                                            minWidth = MIPVentaXTactil.minimo,
                                            minHeight = MIPVentaXTactil.minimo,
                                        ),
                                    ) { Text("Cancelar") }
                                }
                            } else {
                                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    if (localesActivos.size > 1) {
                                        OutlinedButton(
                                            onClick = { reasignandoDisp = v.dispositivoId },
                                            modifier = Modifier
                                                .defaultMinSize(
                                                    minWidth = MIPVentaXTactil.minimo,
                                                    minHeight = MIPVentaXTactil.minimo,
                                                )
                                                .testTag("btn-reasignar-${v.dispositivoId}"),
                                        ) { Text("Reasignar local") }
                                    }
                                    TextButton(
                                        onClick = { confirmRevocarDisp = v.dispositivoId },
                                        modifier = Modifier
                                            .defaultMinSize(
                                                minWidth = MIPVentaXTactil.minimo,
                                                minHeight = MIPVentaXTactil.minimo,
                                            )
                                            .testTag("btn-revocar-${v.dispositivoId}"),
                                    ) { Text("Revocar acceso") }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
