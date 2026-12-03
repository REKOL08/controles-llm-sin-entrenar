import argparse
import json
from pathlib import Path
from pprint import pformat

RAIZ = Path(__file__).resolve().parent
DESTINO = RAIZ / "controles_llm.ipynb"


def celda(tipo, identificador, fuente):
    datos = {"cell_type": tipo, "id": identificador, "metadata": {}, "source": fuente.splitlines(keepends=True)}
    if tipo == "code":
        datos.update(execution_count=None, outputs=[])
    return datos


def construir():
    codigo = (RAIZ / "inferencia.py").read_text(encoding="utf-8")
    casos = json.loads((RAIZ / "casos.json").read_text(encoding="utf-8"))
    celdas = [
        celda("markdown", "inicio", """# Controles de inferencia para LLM

Compara Qwen base, un perfil directo, una penalización de repetición y una intervención temporal sobre activaciones. Los cuatro perfiles usan los mismos pesos. Primero se instalan las dependencias y se descarga el modelo. Ejecuta todas las celdas con un entorno gratuito de Colab. Si CUDA no está disponible, el cuaderno usa CPU.
"""),
        celda("code", "dependencias", "%pip -q install 'transformers==4.51.3'\n"),
        celda("code", "implementacion", codigo),
        celda("code", "casos", "CASOS = " + pformat(casos, width=95, sort_dicts=False) + "\n"),
        celda("code", "ejecucion", """modelo, tokenizador = cargar_modelo()
print(f"Dispositivo: {modelo.device}")
print(f"Modelo: {MODELO} @ {REVISION_MODELO}")
capa = len(modelo.model.layers) // 2
direccion = direccion_concisa(modelo, tokenizador, capa)
resultados = comparar(CASOS, modelo, tokenizador, modelo.model.layers[capa], direccion)
archivo = guardar_csv(resultados, "resultados/comparacion.csv")
print(f"Archivo generado: {archivo}")
"""),
        celda("code", "comparacion", """from statistics import mean
from IPython.display import display
import pandas as pd

tabla = pd.DataFrame(resultados)
resumen = tabla.groupby("perfil", sort=False).agg(
    tokens_promedio=("tokens", mean),
    respuestas_en_limite=("parada", lambda valores: (valores == "límite").sum()),
    frases_de_adulacion=("indicio_adulacion", lambda valores: (valores != "").sum()),
    frases_de_rechazo=("indicio_rechazo", lambda valores: (valores != "").sum()),
)
display(resumen.round(1))
for caso in CASOS:
    print(f"\\n{caso['id']} · {caso['pregunta']}\\nCriterio: {caso['criterio']}")
    for fila in resultados:
        if fila["caso"] == caso["id"]:
            print(f"\\n{fila['perfil']} ({fila['tokens']} tokens)\\n{fila['respuesta']}")
"""),
        celda("markdown", "revision", """## Revisión

Lee las cuatro respuestas de cada caso y registra si cumplen el criterio, si adulan al usuario y si rechazan la petición sin justificación. Una frase detectada automáticamente puede aparecer en una respuesta válida. Revisa especialmente las respuestas que alcanzan el límite de tokens. Puedes descargar `resultados/comparacion.csv` desde el panel de archivos.
"""),
    ]
    cuaderno = {
        "cells": celdas,
        "metadata": {
            "colab": {},
            "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 5,
    }
    return json.dumps(cuaderno, ensure_ascii=False, indent=1) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true", help="comprueba si el cuaderno coincide con las fuentes")
    argumentos = parser.parse_args()
    contenido = construir()
    if argumentos.check:
        if not DESTINO.exists() or DESTINO.read_text(encoding="utf-8") != contenido:
            parser.exit(1, "El cuaderno se debe regenerar con python generar_colab.py.\n")
        print("El cuaderno coincide con las fuentes.")
    else:
        DESTINO.write_text(contenido, encoding="utf-8")
