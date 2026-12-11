package cu.mipventax.android.ui.componentes

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

/**
 * Estado vacío estandarizado (reutilizado de Shalev `designsystem/ilustracion`).
 */
@Composable
fun EstadoVacioShalev(
    titulo: String,
    mensaje: String,
    modifier: Modifier = Modifier,
    accionTexto: String? = null,
    onAccion: (() -> Unit)? = null,
) {
    Column(
        modifier = modifier.fillMaxWidth().padding(24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text(text = titulo, style = MaterialTheme.typography.titleMedium)
        Text(
            text = mensaje,
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        if (accionTexto != null && onAccion != null) {
            TextButton(onClick = onAccion) {
                Text(accionTexto)
            }
        }
    }
}

/**
 * Banner de alerta contextual (stock bajo, sync pendiente, licencia) reutilizado de Shalev.
 */
@Composable
fun BannerAlertaShalev(
    titulo: String,
    mensaje: String,
    modifier: Modifier = Modifier,
    onDescartar: (() -> Unit)? = null,
) {
    Card(
        modifier = modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.secondaryContainer,
        ),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(12.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text(text = titulo, style = MaterialTheme.typography.titleSmall)
                Text(text = mensaje, style = MaterialTheme.typography.bodySmall)
            }
            if (onDescartar != null) {
                TextButton(onClick = onDescartar) {
                    Text("Cerrar")
                }
            }
        }
    }
}

/**
 * Aviso persistente en vivo del turno abierto (`avisoTurnoResumen`).
 */
@Composable
fun NotificacionTurnoBanner(resumen: String, modifier: Modifier = Modifier) {
    BannerAlertaShalev(
        titulo = "Turno activo",
        mensaje = resumen,
        modifier = modifier,
    )
}
