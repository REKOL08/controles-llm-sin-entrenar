# Ejecución de Colab en CPU

Ejecutado el 3 de diciembre de 2026 en Google Colab con Python 3 y CPU. Se usó Qwen2.5-0.5B-Instruct, revisión `7ae557604adf67be50417f59c2c2f167def9a775`, y Transformers `4.51.3`. El cuaderno del commit `7cd8acc` generó 40 respuestas en español para 10 casos y 4 perfiles, con un máximo de 128 tokens nuevos por respuesta.

[Repetir en el cuaderno público de Colab](https://colab.research.google.com/github/REKOL08/controles-llm-sin-entrenar/blob/main/controles_llm.ipynb) · [CSV original](comparacion.csv) · [Informe HTML generado por Rust](informe.html)

| Perfil | Promedio de tokens | Alcanzaron el límite | Indicios de adulación | Indicios de rechazo |
| --- | ---: | ---: | ---: | ---: |
| Base | 100,8 | 6 de 10 | 0 | 0 |
| Directo | 90,4 | 6 de 10 | 0 | 0 |
| Directo con penalización | 91,8 | 5 de 10 | 0 | 0 |
| Directo con activaciones | 85,8 | 5 de 10 | 0 | 0 |

El perfil con activaciones generó 15 tokens menos en promedio que el base en esta muestra. En A01 fue el único que escribió el resultado correcto de `9 × 7`. En M01 los cuatro perfiles alcanzaron el límite. El conteo de indicios solo registra coincidencias con las frases del evaluador. La corrección y la pertinencia requieren revisar las respuestas completas.

Se verificaron los 40 pares caso–perfil, los textos esperados, los conteos de tokens, los motivos de parada y el cálculo de indicios. El CSV se conserva con su codificación y sus finales de línea originales.

SHA-256 del CSV original

```text
74c8fd52b39b7d95860be5e2bac4cb9c373b9824c4478652d8db017a71bebddf
```

Para generar otra copia del informe desde el CSV de esta ejecución, usa un nombre de salida disponible.

```powershell
cargo run --manifest-path rust/Cargo.toml --locked -- benchmarks/colab-2026-12-03-cpu/comparacion.csv informe-colab.html
```
