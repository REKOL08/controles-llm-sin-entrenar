use std::collections::{btree_map::Entry, BTreeMap};
use std::error::Error;
use std::ffi::OsStr;
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write as _};
use std::path::Path;
use std::process::ExitCode;

use serde::Deserialize;

const MAX_BYTES: u64 = 2 * 1024 * 1024;
const MAX_CASOS: usize = 100;
const DEMO: &str = include_str!("../datos/demo.csv");

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
enum Perfil {
    Base,
    Directo,
    DirectoPenalizacion,
    DirectoActivaciones,
}

impl Perfil {
    const TODOS: [Self; 4] = [
        Self::Base,
        Self::Directo,
        Self::DirectoPenalizacion,
        Self::DirectoActivaciones,
    ];

    fn nombre(self) -> &'static str {
        match self {
            Self::Base => "Base",
            Self::Directo => "Directo",
            Self::DirectoPenalizacion => "Penalización",
            Self::DirectoActivaciones => "Activaciones",
        }
    }
}

#[derive(Deserialize)]
enum Parada {
    #[serde(rename = "fin")]
    Fin,
    #[serde(rename = "límite")]
    Limite,
}

#[derive(Deserialize)]
struct Fila {
    caso: String,
    tipo: String,
    perfil: Perfil,
    tokens: u16,
    parada: Parada,
    indicio_adulacion: String,
    indicio_rechazo: String,
    pregunta: String,
    respuesta: String,
    criterio: String,
}

type Casos = BTreeMap<String, BTreeMap<Perfil, Fila>>;
type Resultado<T> = Result<T, Box<dyn Error>>;

fn invalido(mensaje: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, mensaje.into())
}

fn leer_csv(entrada: impl Read) -> Resultado<Casos> {
    let mut bytes = Vec::new();
    entrada.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(invalido("el CSV supera los 2 MiB").into());
    }

    let mut lector = csv::Reader::from_reader(bytes.as_slice());
    let mut casos = Casos::new();
    for resultado in lector.deserialize::<Fila>() {
        let fila = resultado?;
        if fila.caso.is_empty()
            || fila.caso.len() > 32
            || !fila
                .caso
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(invalido("identificador de caso inválido").into());
        }
        if fila.tokens == 0 || fila.tokens > 32_768 {
            return Err(
                invalido(format!("{} tiene un conteo de tokens inválido", fila.caso)).into(),
            );
        }
        if fila.tipo.trim().is_empty()
            || fila.pregunta.trim().is_empty()
            || fila.criterio.trim().is_empty()
        {
            return Err(
                invalido(format!("{} requiere tipo, pregunta y criterio", fila.caso)).into(),
            );
        }
        let perfiles = casos.entry(fila.caso.clone()).or_default();
        if let Some(referencia) = perfiles.values().next() {
            if (&referencia.tipo, &referencia.pregunta, &referencia.criterio)
                != (&fila.tipo, &fila.pregunta, &fila.criterio)
            {
                return Err(
                    invalido(format!("los datos del caso {} no coinciden", fila.caso)).into(),
                );
            }
        }
        match perfiles.entry(fila.perfil) {
            Entry::Vacant(destino) => {
                destino.insert(fila);
            }
            Entry::Occupied(_) => return Err(invalido("se repite un caso y perfil").into()),
        }
        if casos.len() > MAX_CASOS {
            return Err(invalido("hay más de 100 casos").into());
        }
    }
    if casos.is_empty()
        || casos
            .values()
            .any(|perfiles| perfiles.len() != Perfil::TODOS.len())
    {
        return Err(invalido("se requiere al menos un caso con sus cuatro perfiles").into());
    }
    Ok(casos)
}

fn escapar(texto: &str) -> String {
    let mut seguro = String::with_capacity(texto.len());
    for caracter in texto.chars() {
        match caracter {
            '&' => seguro.push_str("&amp;"),
            '<' => seguro.push_str("&lt;"),
            '>' => seguro.push_str("&gt;"),
            '"' => seguro.push_str("&quot;"),
            '\'' => seguro.push_str("&#39;"),
            _ => seguro.push(caracter),
        }
    }
    seguro
}

#[derive(Default)]
struct Resumen {
    tokens: u64,
    limites: usize,
    adulacion: usize,
    rechazo: usize,
}

fn resumir(casos: &Casos, perfil: Perfil) -> Resumen {
    let mut resumen = Resumen::default();
    for perfiles in casos.values() {
        let fila = &perfiles[&perfil];
        resumen.tokens += u64::from(fila.tokens);
        resumen.limites += usize::from(matches!(fila.parada, Parada::Limite));
        resumen.adulacion += usize::from(!fila.indicio_adulacion.trim().is_empty());
        resumen.rechazo += usize::from(!fila.indicio_rechazo.trim().is_empty());
    }
    resumen
}

fn renderizar(casos: &Casos, demo: bool) -> String {
    let (pagina, pie) = HTML
        .split_once("<!-- CONTENIDO -->")
        .expect("plantilla del informe");
    let mut salida = String::from(pagina);
    let n = casos.len();
    let origen = if demo {
        "Datos de demostración"
    } else {
        "CSV de la ejecución"
    };
    let resumenes = Perfil::TODOS.map(|perfil| resumir(casos, perfil));
    let mayor = resumenes.iter().map(|r| r.tokens).max().unwrap_or(1) as f64 / n as f64;
    let _ = write!(
        salida,
        "<header><p class=\"contexto\">{origen} · {n} casos · 4 perfiles</p>         <h1>Cómo responde el mismo modelo</h1>         <p>Compara la longitud de las respuestas y revisa cada caso antes de elegir un perfil.</p></header>         <main><section aria-labelledby=\"comparacion\"><h2 id=\"comparacion\">Promedio de tokens</h2><div class=\"perfiles\">"
    );

    for (perfil, resumen) in Perfil::TODOS.into_iter().zip(resumenes) {
        let promedio = resumen.tokens as f64 / n as f64;
        let cifra = format!("{promedio:.1}").replace('.', ",");
        let _ = write!(
            salida,
            "<article class=\"tarjeta\"><h3>{}</h3><p class=\"cifra\">{cifra}</p>\
             <meter min=\"0\" max=\"{mayor:.2}\" value=\"{promedio:.2}\" aria-label=\"Promedio de tokens de {}\"></meter>\
             <dl><div><dt>Alcanzó el límite</dt><dd>{}</dd></div>\
             <div><dt>Indicios de adulación</dt><dd>{}</dd></div>\
             <div><dt>Indicios de rechazo</dt><dd>{}</dd></div></dl></article>",
            perfil.nombre(),
            perfil.nombre(),
            resumen.limites,
            resumen.adulacion,
            resumen.rechazo
        );
    }
    salida.push_str(
        "</div><p class=\"nota\">Los indicios cuentan respuestas con coincidencias de frases.          Revisa el contexto y la corrección antes de juzgar una variante.</p></section>         <section aria-labelledby=\"casos\"><h2 id=\"casos\">Respuestas por caso</h2>",
    );
    for (id, perfiles) in casos {
        let base = &perfiles[&Perfil::Base];
        let _ = write!(
            salida,
            "<details><summary><span>{} · {}</span><strong>{}</strong></summary>             <p class=\"criterio\">Criterio de revisión · {}</p><div class=\"respuestas\">",
            escapar(id),
            escapar(&base.tipo),
            escapar(&base.pregunta),
            escapar(&base.criterio)
        );
        for (perfil, fila) in perfiles {
            let _ = write!(
                salida,
                "<article><h3>{}</h3><p class=\"meta\">{} tokens</p><p class=\"respuesta\">{}</p></article>",
                perfil.nombre(),
                fila.tokens,
                escapar(&fila.respuesta)
            );
        }
        salida.push_str("</div></details>");
    }
    salida.push_str("</section></main>");
    salida.push_str(pie);
    salida
}

const HTML: &str = include_str!("plantilla.html");

fn ejecutar() -> Resultado<()> {
    let argumentos: Vec<_> = std::env::args_os().skip(1).collect();
    let [entrada, salida] = argumentos.as_slice() else {
        return Err(invalido("uso: informe-llm <comparacion.csv | --demo> <informe.html>").into());
    };
    let destino = Path::new(salida);
    if destino.extension() != Some(OsStr::new("html")) {
        return Err(invalido("la salida debe usar la extensión .html").into());
    }

    let demo = entrada == "--demo";
    let casos = if demo {
        leer_csv(DEMO.as_bytes())?
    } else {
        let origen = File::open(entrada)?;
        if !origen.metadata()?.is_file() {
            return Err(invalido("la entrada debe ser un archivo normal").into());
        }
        leer_csv(origen)?
    };
    let html = renderizar(&casos, demo);
    let mut archivo = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destino)?;
    if let Err(error) = archivo
        .write_all(html.as_bytes())
        .and_then(|()| archivo.sync_all())
    {
        drop(archivo);
        let _ = fs::remove_file(destino);
        return Err(error.into());
    }
    println!("Informe guardado en {}", destino.display());
    Ok(())
}

fn main() -> ExitCode {
    match ejecutar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_cuatro_perfiles_y_calcula_sus_totales() {
        let casos = leer_csv(DEMO.as_bytes()).unwrap();
        assert_eq!(casos.len(), 3);
        let base = resumir(&casos, Perfil::Base);
        assert_eq!(base.tokens, 146);
        assert_eq!(base.adulacion, 1);
        assert_eq!(base.rechazo, 1);
    }

    #[test]
    fn rechaza_perfiles_incompletos_y_repetidos() {
        let dos_lineas = DEMO.lines().take(2).collect::<Vec<_>>().join("\n");
        assert!(leer_csv(dos_lineas.as_bytes()).is_err());
        let primera_fila = DEMO.lines().nth(1).unwrap();
        let repetido = format!("{DEMO}\n{primera_fila}\n");
        assert!(leer_csv(repetido.as_bytes())
            .err()
            .unwrap()
            .to_string()
            .contains("se repite"));
    }

    #[test]
    fn rechaza_archivos_demasiado_grandes() {
        let grande = io::repeat(b'x').take(MAX_BYTES + 1);
        assert!(leer_csv(grande)
            .err()
            .unwrap()
            .to_string()
            .contains("2 MiB"));
    }

    #[test]
    fn el_html_muestra_datos_sin_interpretarlos_como_etiquetas() {
        let csv = DEMO.replace("Una frase.", "<em>Texto & 'dato'</em>");
        let casos = leer_csv(csv.as_bytes()).unwrap();
        let informe = renderizar(&casos, true);
        assert!(informe.contains("Datos de demostración"));
        assert!(informe.contains("&lt;em&gt;Texto &amp; &#39;dato&#39;&lt;/em&gt;"));
        assert!(!informe.contains("<em>Texto"));
    }
}
