// MOD-05..08 — Pantallas de catálogo: Productos, Insumos, Servicios y Precios (con historial y % BigInt).
package cu.mipventax.android.ui.pantallas

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.History
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import cu.mipventax.android.datos.NivelToast
import cu.mipventax.android.estado.AppViewModel
import cu.mipventax.android.estado.EstadoAppUi
import cu.mipventax.android.ui.componentes.BannerEstado
import cu.mipventax.android.ui.componentes.CabeceraPantalla
import cu.mipventax.android.ui.componentes.PildoraEstado
import cu.mipventax.android.ui.componentes.TipoBanner
import cu.mipventax.android.ui.componentes.VistaEstadoVacio
import cu.mipventax.android.util.aplicarPorcentajeEntero
import cu.mipventax.android.util.formatearCantidad
import cu.mipventax.android.util.formatearCup
import cu.mipventax.android.util.formatearFechaHora
import cu.mipventax.android.util.multiplicarCupPorMilesimas
import cu.mipventax.android.util.parsearCantidadMilesimas
import cu.mipventax.android.util.parsearCupEntero
import cu.mipventax.designsystem.MIPVentaXEspaciado
import cu.mipventax.designsystem.MIPVentaXTactil

@Composable
fun PantallaProductos(estado: EstadoAppUi, vm: AppViewModel, modifier: Modifier = Modifier) {
    var mostrarForm by rememberSaveable { mutableStateOf(false) }
    var nombre by rememberSaveable { mutableStateOf("") }
    var categoria by rememberSaveable { mutableStateOf("General") }
    var codigo by rememberSaveable { mutableStateOf("") }
    var costoTxt by rememberSaveable { mutableStateOf("") }
    var precioTxt by rememberSaveable { mutableStateOf("") }
    var cantTxt by rememberSaveable { mutableStateOf("10") }

    val pv = parsearCupEntero(precioTxt)
    val pc = parsearCupEntero(costoTxt)

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-productos"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla(
            titulo = "Productos",
            subtitulo = "Catálogo del local con costo, precio CUP y margen exacto",
            accion = if (!estado.esVistaConsolidada) {
                {
                    Button(
                        onClick = { mostrarForm = !mostrarForm },
                        modifier = Modifier
                            .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo)
                            .testTag("btn-nuevo-producto"),
                    ) {
                        Icon(Icons.Outlined.Add, contentDescription = null)
                        Spacer(Modifier.width(4.dp))
                        Text(if (mostrarForm) "Cancelar" else "Nuevo")
                    }
                }
            } else {
                null
            },
        )

        if (estado.esVistaConsolidada) {
            BannerEstado(TipoBanner.INFO, "Vista consolidada", "Selecciona un local específico para crear productos.")
        } else {
            if (mostrarForm) {
                Card(
                    modifier = Modifier.fillMaxWidth(),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                ) {
                    Column(
                        modifier = Modifier.padding(MIPVentaXEspaciado.md),
                        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.xs),
                    ) {
                        Text("Registrar producto", style = MaterialTheme.typography.titleMedium)
                        OutlinedTextField(nombre, { nombre = it }, label = { Text("Nombre *") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        OutlinedTextField(categoria, { categoria = it }, label = { Text("Categoría") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        OutlinedTextField(codigo, { codigo = it }, label = { Text("Código de barras (opcional)") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedTextField(
                                costoTxt,
                                { costoTxt = it },
                                label = { Text("Costo (CUP) *") },
                                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                                singleLine = true,
                                modifier = Modifier.weight(1f),
                            )
                            OutlinedTextField(
                                precioTxt,
                                { precioTxt = it },
                                label = { Text("Venta (CUP) *") },
                                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                                singleLine = true,
                                modifier = Modifier.weight(1f),
                            )
                        }
                        OutlinedTextField(
                            cantTxt,
                            { cantTxt = it },
                            label = { Text("Existencia inicial") },
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth(),
                        )
                        if (pv != null && pc != null && pv < pc) {
                            BannerEstado(
                                TipoBanner.ADVERTENCIA,
                                "Margen negativo",
                                "El precio de venta es menor que el costo (${formatearCup(pc)}).",
                            )
                        }
                        Button(
                            onClick = {
                                val cant = parsearCantidadMilesimas(cantTxt)
                                if (nombre.isBlank() || pv == null || pc == null || cant == null) {
                                    vm.notificar(NivelToast.ERROR, "Datos inválidos", "Verifica nombre, costo, venta y cantidad.")
                                } else {
                                    vm.crearProducto(nombre, categoria, codigo.ifBlank { null }, pc, pv, cant)
                                    nombre = ""
                                    codigo = ""
                                    costoTxt = ""
                                    precioTxt = ""
                                    cantTxt = "10"
                                    mostrarForm = false
                                }
                            },
                            modifier = Modifier
                                .fillMaxWidth()
                                .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                        ) {
                            Text("Guardar producto")
                        }
                    }
                }
            }

            if (estado.productos.isEmpty()) {
                VistaEstadoVacio("Sin productos", "Agrega tu primer producto para empezar a vender.", "Nuevo producto") {
                    mostrarForm = true
                }
            } else {
                estado.productos.forEach { p ->
                    val margen = p.precioVentaCentavos - p.precioCostoCentavos
                    val pct = if (p.precioVentaCentavos > 0L) ((margen * 100L) / p.precioVentaCentavos).toInt() else 0
                    OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(MIPVentaXEspaciado.sm),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(p.nombre, style = MaterialTheme.typography.titleMedium)
                                Text(
                                    "${p.categoria} · Costo ${formatearCup(p.precioCostoCentavos)} · Stock ${formatearCantidad(p.cantidadMilesimas)}",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            Column(horizontalAlignment = Alignment.End) {
                                Text(
                                    formatearCup(p.precioVentaCentavos),
                                    style = MaterialTheme.typography.titleMedium.copy(
                                        fontWeight = FontWeight.Bold,
                                        fontFeatureSettings = "tnum",
                                    ),
                                )
                                PildoraEstado("$pct %", if (margen >= 0L) TipoBanner.EXITO else TipoBanner.ERROR)
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun PantallaInsumos(estado: EstadoAppUi, vm: AppViewModel, modifier: Modifier = Modifier) {
    var mostrarForm by rememberSaveable { mutableStateOf(false) }
    var nombre by rememberSaveable { mutableStateOf("") }
    var unidad by rememberSaveable { mutableStateOf("kg") }
    var costoTxt by rememberSaveable { mutableStateOf("") }
    var cantTxt by rememberSaveable { mutableStateOf("1") }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-insumos"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla(
            titulo = "Insumos",
            subtitulo = "Materias primas y consumibles con exactitud en milésimas",
            accion = if (!estado.esVistaConsolidada) {
                {
                    Button(
                        onClick = { mostrarForm = !mostrarForm },
                        modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                    ) {
                        Text(if (mostrarForm) "Cancelar" else "Nuevo")
                    }
                }
            } else {
                null
            },
        )
        if (estado.esVistaConsolidada) {
            BannerEstado(TipoBanner.INFO, "Vista consolidada", "Selecciona un local específico.")
        } else {
            if (mostrarForm) {
                Card(
                    modifier = Modifier.fillMaxWidth(),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
                ) {
                    Column(
                        modifier = Modifier.padding(MIPVentaXEspaciado.md),
                        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.xs),
                    ) {
                        OutlinedTextField(nombre, { nombre = it }, label = { Text("Nombre *") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        OutlinedTextField(unidad, { unidad = it }, label = { Text("Unidad (kg, lb, L, u)") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedTextField(costoTxt, { costoTxt = it }, label = { Text("Costo unit. *") }, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal), singleLine = true, modifier = Modifier.weight(1f))
                            OutlinedTextField(cantTxt, { cantTxt = it }, label = { Text("Cantidad") }, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal), singleLine = true, modifier = Modifier.weight(1f))
                        }
                        Button(
                            onClick = {
                                val c = parsearCupEntero(costoTxt)
                                val q = parsearCantidadMilesimas(cantTxt)
                                if (nombre.isBlank() || c == null || q == null) {
                                    vm.notificar(NivelToast.ERROR, "Datos inválidos", "Revisa nombre, costo y cantidad.")
                                } else {
                                    vm.crearInsumo(nombre, unidad, c, q)
                                    nombre = ""
                                    costoTxt = ""
                                    cantTxt = "1"
                                    mostrarForm = false
                                }
                            },
                            modifier = Modifier
                                .fillMaxWidth()
                                .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                        ) {
                            Text("Guardar insumo")
                        }
                    }
                }
            }
            if (estado.insumos.isEmpty()) {
                VistaEstadoVacio("Sin insumos", "Registra materias primas para controlar tus costos.", "Nuevo insumo") {
                    mostrarForm = true
                }
            } else {
                estado.insumos.forEach { ins ->
                    OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(MIPVentaXEspaciado.sm),
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Column {
                                Text(ins.nombre, style = MaterialTheme.typography.titleMedium)
                                Text(
                                    "${formatearCantidad(ins.cantidadMilesimas)} ${ins.unidad} · ${formatearCup(ins.costoCentavos)} c/u",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            Text(
                                formatearCup(multiplicarCupPorMilesimas(ins.costoCentavos, ins.cantidadMilesimas)),
                                style = MaterialTheme.typography.titleMedium.copy(fontFeatureSettings = "tnum"),
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun PantallaServicios(estado: EstadoAppUi, vm: AppViewModel, modifier: Modifier = Modifier) {
    var mostrarForm by rememberSaveable { mutableStateOf(false) }
    var nombre by rememberSaveable { mutableStateOf("") }
    var precioTxt by rememberSaveable { mutableStateOf("") }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-servicios"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla(
            titulo = "Servicios",
            subtitulo = "Tarifario de servicios sin inventario físico",
            accion = if (!estado.esVistaConsolidada) {
                {
                    Button(
                        onClick = { mostrarForm = !mostrarForm },
                        modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                    ) {
                        Text(if (mostrarForm) "Cancelar" else "Nuevo")
                    }
                }
            } else {
                null
            },
        )
        if (estado.esVistaConsolidada) {
            BannerEstado(TipoBanner.INFO, "Vista consolidada", "Selecciona un local específico.")
        } else {
            if (mostrarForm) {
                Card(
                    modifier = Modifier.fillMaxWidth(),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHigh),
                ) {
                    Column(
                        modifier = Modifier.padding(MIPVentaXEspaciado.md),
                        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.xs),
                    ) {
                        OutlinedTextField(nombre, { nombre = it }, label = { Text("Nombre del servicio *") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        OutlinedTextField(precioTxt, { precioTxt = it }, label = { Text("Tarifa (CUP) *") }, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal), singleLine = true, modifier = Modifier.fillMaxWidth())
                        Button(
                            onClick = {
                                val p = parsearCupEntero(precioTxt)
                                if (nombre.isBlank() || p == null || p <= 0L) {
                                    vm.notificar(NivelToast.ERROR, "Datos inválidos", "Indica nombre y tarifa > 0 CUP.")
                                } else {
                                    vm.crearServicio(nombre, p)
                                    nombre = ""
                                    precioTxt = ""
                                    mostrarForm = false
                                }
                            },
                            modifier = Modifier
                                .fillMaxWidth()
                                .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                        ) {
                            Text("Guardar servicio")
                        }
                    }
                }
            }
            if (estado.servicios.isEmpty()) {
                VistaEstadoVacio("Sin servicios", "Añade entregas, reparaciones u otros servicios.", "Nuevo servicio") {
                    mostrarForm = true
                }
            } else {
                estado.servicios.forEach { srv ->
                    OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(MIPVentaXEspaciado.sm),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(srv.nombre, style = MaterialTheme.typography.titleMedium)
                            Text(
                                formatearCup(srv.precioCentavos),
                                style = MaterialTheme.typography.titleMedium.copy(fontFeatureSettings = "tnum"),
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun PantallaPrecios(estado: EstadoAppUi, vm: AppViewModel, modifier: Modifier = Modifier) {
    val borradores = remember { mutableStateMapOf<String, String>() }
    var pctTxt by rememberSaveable { mutableStateOf("10") }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(MIPVentaXEspaciado.md)
            .testTag("vista-precios"),
        verticalArrangement = Arrangement.spacedBy(MIPVentaXEspaciado.md),
    ) {
        CabeceraPantalla(
            titulo = "Precios",
            subtitulo = "Gestión de precios por local, previsualización % exacta e historial",
        )
        if (!estado.esPrincipal) {
            BannerEstado(TipoBanner.INFO, "Modo solo lectura", "Solo el dispositivo principal puede modificar precios.")
        }
        if (estado.esVistaConsolidada) {
            BannerEstado(TipoBanner.INFO, "Selecciona un local", "Cada local maneja su propia lista de precios.")
        } else if (estado.productos.isEmpty()) {
            VistaEstadoVacio("Sin productos", "Crea productos para gestionar sus precios.")
        } else {
            if (estado.esPrincipal) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    OutlinedTextField(
                        value = pctTxt,
                        onValueChange = { pctTxt = it },
                        label = { Text("Ajuste %") },
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                        singleLine = true,
                        modifier = Modifier.width(120.dp),
                    )
                    OutlinedButton(
                        onClick = {
                            val pct = pctTxt.toIntOrNull()
                            if (pct == null || pct == 0 || pct <= -100 || pct > 500) {
                                vm.notificar(NivelToast.ERROR, "Porcentaje inválido", "Usa un entero entre -99 y +500.")
                            } else {
                                estado.productos.forEach { p ->
                                    val calc = aplicarPorcentajeEntero(p.precioVentaCentavos, pct)
                                    borradores[p.id] = "${calc / 100L}.${(calc % 100L).toString().padStart(2, '0')}"
                                }
                                vm.notificar(NivelToast.INFO, "Previsualización $pct %", "Confirma cada producto con «Aplicar».")
                            }
                        },
                        modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                    ) {
                        Text("Previsualizar %")
                    }
                }
            }
            estado.productos.forEach { p ->
                OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                    Column(
                        modifier = Modifier.padding(MIPVentaXEspaciado.sm),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(p.nombre, style = MaterialTheme.typography.titleMedium)
                                Text(
                                    "Costo: ${formatearCup(p.precioCostoCentavos)} · Vigente: ${formatearCup(p.precioVentaCentavos)}",
                                    style = MaterialTheme.typography.labelSmall,
                                )
                            }
                            TextButton(
                                onClick = { vm.abrirHistorialPrecios(p) },
                                modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                            ) {
                                Icon(Icons.Outlined.History, contentDescription = null)
                                Spacer(Modifier.width(4.dp))
                                Text("Historial")
                            }
                        }
                        if (estado.esPrincipal) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                OutlinedTextField(
                                    value = borradores[p.id] ?: "",
                                    onValueChange = { borradores[p.id] = it },
                                    label = { Text("Nuevo precio (CUP)") },
                                    placeholder = { Text(formatearCup(p.precioVentaCentavos, false)) },
                                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                                    singleLine = true,
                                    modifier = Modifier.weight(1f),
                                )
                                FilledTonalButton(
                                    onClick = {
                                        val nuevo = parsearCupEntero(borradores[p.id] ?: "")
                                        if (nuevo == null || nuevo <= 0L) {
                                            vm.notificar(NivelToast.ERROR, "Precio inválido", "Usa un monto > 0 CUP.")
                                        } else {
                                            vm.cambiarPrecio(p, nuevo)
                                            borradores.remove(p.id)
                                        }
                                    },
                                    enabled = !borradores[p.id].isNullOrBlank(),
                                    modifier = Modifier.defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                                ) {
                                    Text("Aplicar")
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    estado.historialPreciosProducto?.let { (prod, items) ->
        Dialog(onDismissRequest = { vm.cerrarHistorialPrecios() }) {
            Surface(
                shape = MaterialTheme.shapes.extraLarge,
                color = MaterialTheme.colorScheme.surfaceContainerHigh,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(
                    modifier = Modifier.padding(MIPVentaXEspaciado.lg),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Text("Historial · ${prod.nombre}", style = MaterialTheme.typography.titleLarge)
                    if (items.isEmpty()) {
                        Text("Sin cambios previos registrados.", style = MaterialTheme.typography.bodyMedium)
                    } else {
                        items.forEach { h ->
                            HorizontalDivider()
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Text(formatearFechaHora(h.vigenteDesdeMs), style = MaterialTheme.typography.bodyMedium)
                                Text(
                                    formatearCup(h.precioCentavos),
                                    style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.SemiBold),
                                )
                            }
                        }
                    }
                    TextButton(
                        onClick = { vm.cerrarHistorialPrecios() },
                        modifier = Modifier
                            .align(Alignment.End)
                            .defaultMinSize(minWidth = MIPVentaXTactil.minimo, minHeight = MIPVentaXTactil.minimo),
                    ) {
                        Text("Cerrar")
                    }
                }
            }
        }
    }
}
