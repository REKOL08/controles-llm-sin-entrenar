# Controles de inferencia para LLM

El proyecto compara perfiles del mismo modelo con los mismos casos. Conserva el perfil base y el presupuesto de salida al añadir una variante. La tasa de frases detectadas es una señal aproximada. Revisa pertinencia, corrección y rechazos con la rúbrica antes de concluir.

Ejecuta `python -m unittest discover -s tests -v` y regenera el cuaderno con `python generar_colab.py` si cambias la implementación o los casos. Trabaja con ejemplos sintéticos.
