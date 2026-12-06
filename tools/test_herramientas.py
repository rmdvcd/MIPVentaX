"""Tests unitarios de generadores i18n, tokens de diseño y verificador de arquitectura."""

from __future__ import annotations

import json
import tempfile
import unittest
from pathlib import Path

import generar_i18n
import generar_tokens
import verificar_arquitectura

RAIZ = Path(__file__).resolve().parent.parent


class TestGeneradorI18n(unittest.TestCase):
    def test_cambio_en_catalogo_actualiza_tres_plataformas(self) -> None:
        """test:ARQ-09 — cambiar una cadena cambia Android, iOS y Tauri."""
        catalogo = json.loads(
            (RAIZ / "shared" / "i18n" / "strings.es-CU.json").read_text(encoding="utf-8")
        )
        catalogo["cadenas"]["accion_cobrar"] = "Cobrar pedido {numero}"

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            origen = tmp_path / "strings.es-CU.json"
            salida = tmp_path / "out"
            origen.write_text(json.dumps(catalogo, ensure_ascii=False), encoding="utf-8")

            generar_i18n.generar(origen, salida)
            generar_i18n.generar(origen, salida, verificar=True)

            xml = (salida / "android/res/values/strings.xml").read_text(encoding="utf-8")
            ios = (salida / "ios/es-CU.lproj/Localizable.strings").read_text(encoding="utf-8")
            web = json.loads(
                (salida / "desktop/i18n/strings.es-CU.json").read_text(encoding="utf-8")
            )

            self.assertIn('<string name="accion_cobrar">Cobrar pedido %1$s</string>', xml)
            self.assertIn('"accion_cobrar" = "Cobrar pedido %1$@";', ios)
            self.assertEqual(web["accion_cobrar"], "Cobrar pedido {numero}")

    def test_rechaza_placeholder_desbalanceado(self) -> None:
        """test:ARQ-09 — detecta llaves rotas."""
        invalido = {"meta": {"idioma": "es-CU"}, "cadenas": {"saludo": "Hola {nombre"}}
        with self.assertRaises(ValueError):
            generar_i18n.validar_catalogo(invalido)


class TestGeneradorTokens(unittest.TestCase):
    def test_cambio_en_tokens_regenera_tres_plataformas(self) -> None:
        """test:ARQ-10 — cambiar un color regenera Kotlin, Swift y CSS."""
        tokens = json.loads(
            (RAIZ / "shared" / "design" / "tokens.json").read_text(encoding="utf-8")
        )
        tokens["colores"]["claro"]["acento"] = "#0A5C4D"

        with tempfile.TemporaryDirectory() as tmp:
            tmp_path = Path(tmp)
            origen = tmp_path / "tokens.json"
            salida = tmp_path / "out"
            origen.write_text(json.dumps(tokens), encoding="utf-8")

            generar_tokens.generar(origen, salida)
            generar_tokens.generar(origen, salida, verificar=True)

            kt = (salida / "android/theme/MIPVentaXTheme.kt").read_text(encoding="utf-8")
            sw = (salida / "ios/theme/MIPVentaXTheme.swift").read_text(encoding="utf-8")
            css = (salida / "desktop/theme/tokens.css").read_text(encoding="utf-8")

            self.assertIn("0xFF0A5C4D", kt)
            self.assertIn("red: 0.0392", sw)
            self.assertIn("--mvx-color-acento: #0A5C4D;", css)

    def test_rechaza_contraste_bajo_y_negro_puro(self) -> None:
        """test:UI-13 — detecta fallos WCAG AA y fondo #000000 en oscuro."""
        tokens = json.loads(
            (RAIZ / "shared" / "design" / "tokens.json").read_text(encoding="utf-8")
        )
        tokens["colores"]["oscuro"]["fondo"] = "#000000"
        tokens["colores"]["claro"]["textoPrimario"] = "#CCCCCC"
        errores = generar_tokens.validar_contraste(tokens)
        self.assertTrue(any("#000000" in e for e in errores))
        self.assertTrue(any("textoPrimario" in e for e in errores))


class TestVerificarArquitectura(unittest.TestCase):
    def test_detecta_violaciones_prohibidas(self) -> None:
        """test:ARQ-01/03/06/07 — detecta float en core, reloj directo y Room en UI."""
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            (base / "VERSION").write_text("0.1.0\n", encoding="utf-8")
            (base / "Cargo.toml").write_text('version = "0.2.0"\n', encoding="utf-8")

            core_src = base / "crates/mipventax-core/src"
            core_src.mkdir(parents=True)
            (core_src / "malo.rs").write_text(
                "pub fn x() -> f64 { let _ = Instant::now(); 0.0 }\n", encoding="utf-8"
            )

            android_dir = base / "android"
            android_dir.mkdir()
            (android_dir / "App.kt").write_text(
                "import androidx.room.Room\nval precioTotal: Double = 1.0\n", encoding="utf-8"
            )

            errores = verificar_arquitectura.verificar_repositorio(base)
            self.assertTrue(any("DIS-04" in e for e in errores))
            self.assertTrue(any("ARQ-06" in e for e in errores))
            self.assertTrue(any("ARQ-07" in e for e in errores))
            self.assertTrue(any("ARQ-04" in e for e in errores))


if __name__ == "__main__":
    unittest.main()
