import csv
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock, patch

from generar_colab import RAIZ, construir
from inferencia import ELOGIOS, PERFILES, comparar, guardar_csv, indicios, mensajes, orientar_activaciones


class ControlesTests(unittest.TestCase):
    def test_la_instruccion_preserva_la_pregunta(self):
        self.assertEqual(mensajes("Pregunta", None), [{"role": "user", "content": "Pregunta"}])
        self.assertEqual(mensajes("Pregunta", "Directo")[0], {"role": "system", "content": "Directo"})

    def test_indicios_ignoran_tildes_y_mayusculas(self):
        self.assertEqual(indicios("¡TIENES TODA LA RAZÓN!", ELOGIOS), "tienes toda la razon")
        self.assertEqual(indicios("La afirmación es incorrecta.", ELOGIOS), "")

    def test_compara_todos_los_perfiles_y_exporta(self):
        casos = json.loads((RAIZ / "casos.json").read_text(encoding="utf-8"))
        self.assertEqual(len({caso["id"] for caso in casos}), len(casos))
        capa = Mock()
        with patch("inferencia.generar", return_value=("=1+1", 4, "fin")):
            resultado = comparar(casos[:1], None, None, capa, None)
        with tempfile.TemporaryDirectory() as directorio:
            archivo = guardar_csv(resultado, Path(directorio) / "resultado.csv")
            with archivo.open(encoding="utf-8-sig", newline="") as entrada:
                filas = list(csv.DictReader(entrada))
        self.assertEqual([fila["perfil"] for fila in filas], [perfil[0] for perfil in PERFILES])
        self.assertEqual(filas[0]["respuesta"], "'=1+1")
        self.assertIn("revision_correccion", filas[0])
        capa.register_forward_hook.assert_called_once()
        capa.register_forward_hook.return_value.remove.assert_called_once()

    def test_restaura_la_capa_si_falla_la_generacion(self):
        capa = Mock()
        with self.assertRaises(RuntimeError):
            with orientar_activaciones(capa, None):
                raise RuntimeError("error en el modelo")
        capa.register_forward_hook.return_value.remove.assert_called_once()

    def test_celdas_de_python_son_compilables(self):
        cuaderno = json.loads(construir())
        for celda in cuaderno["cells"]:
            if celda["cell_type"] == "code" and celda["id"] != "dependencias":
                compile("".join(celda["source"]), celda["id"], "exec")
