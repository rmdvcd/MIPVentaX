// FAS-08, SEC-01, SEC-05, FFI-06 — Actividad principal Jetpack Compose con FLAG_SECURE por defecto.
package cu.mipventax.android

import android.os.Bundle
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import cu.mipventax.android.datos.PreferenciaTema
import cu.mipventax.android.datos.RepositorioNucleoFfi
import cu.mipventax.android.estado.AppViewModel
import cu.mipventax.android.seguridad.AlmacenSeguroAndroid
import cu.mipventax.android.ui.AppMIPVentaX
import java.io.File

class MainActivity : ComponentActivity() {
    private var repositorio: RepositorioNucleoFfi? = null
    private var viewModel: AppViewModel? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        val almacen = AlmacenSeguroAndroid.crear(applicationContext)
        val flagSecureInicial = almacen.leerPreferencia("flag_secure")?.toBooleanStrictOrNull() ?: true
        aplicarFlagSecure(flagSecureInicial)

        val temaInicial = when (almacen.leerPreferencia("tema")) {
            "OSCURO" -> PreferenciaTema.OSCURO
            "SISTEMA" -> PreferenciaTema.SISTEMA
            else -> PreferenciaTema.CLARO
        }

        val claveHex = almacen.obtenerOCrearClaveBd { RepositorioNucleoFfi.generarLlaveHex() }
        val deviceId = almacen.obtenerOCrearDeviceId { RepositorioNucleoFfi.generarLlaveHex().take(24) }
        val rutaBd = File(applicationContext.noBackupFilesDir, "mipventax.db").absolutePath
        val dirRespaldos = File(applicationContext.filesDir, "respaldos").apply { mkdirs() }
        val rutaRespaldoSugerida = File(dirRespaldos, "respaldo.mipventax").absolutePath

        val repo = RepositorioNucleoFfi.abrir(
            rutaBd = rutaBd,
            claveBdHex = claveHex,
            deviceId = deviceId,
        )
        repositorio = repo

        val vm = AppViewModel(
            puente = repo,
            onFlagSecureCambio = { activo ->
                aplicarFlagSecure(activo)
                almacen.guardarPreferencia("flag_secure", activo.toString())
            },
            onTemaGuardado = { pref ->
                almacen.guardarPreferencia("tema", pref.name)
            },
            temaInicial = temaInicial,
            flagSecureInicial = flagSecureInicial,
        )
        viewModel = vm
        vm.inicializar()

        setContent {
            AppMIPVentaX(
                vm = vm,
                rutaRespaldoSugerida = rutaRespaldoSugerida,
            )
        }
    }

    override fun onDestroy() {
        viewModel?.close()
        viewModel = null
        repositorio?.close()
        repositorio = null
        super.onDestroy()
    }

    private fun aplicarFlagSecure(activo: Boolean) {
        if (activo) {
            window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        } else {
            window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
        }
    }
}
