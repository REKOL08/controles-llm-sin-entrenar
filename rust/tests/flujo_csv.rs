use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const DEMO: &str = include_str!("../datos/demo.csv");

struct CarpetaTemporal(PathBuf);

impl CarpetaTemporal {
    fn nueva() -> Self {
        let instante = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let ruta =
            std::env::temp_dir().join(format!("informe-llm-{}-{instante}", std::process::id()));
        fs::create_dir(&ruta).unwrap();
        Self(ruta)
    }
}

impl Drop for CarpetaTemporal {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.0.join("comparacion.csv"));
        let _ = fs::remove_file(self.0.join("informe.html"));
        let _ = fs::remove_dir(&self.0);
    }
}

fn guardar_csv_como_colab(destino: &Path) {
    let mut lector = csv::Reader::from_reader(DEMO.as_bytes());
    let mut encabezados = lector.headers().unwrap().clone();
    let respuesta = encabezados
        .iter()
        .position(|campo| campo == "respuesta")
        .unwrap();
    for campo in [
        "revision_correccion",
        "revision_adulacion",
        "revision_rechazo",
    ] {
        encabezados.push_field(campo);
    }

    let mut csv_con_bom = vec![0xef, 0xbb, 0xbf];
    let mut escritor = csv::Writer::from_writer(&mut csv_con_bom);
    escritor.write_record(&encabezados).unwrap();
    for (indice, fila) in lector.records().enumerate() {
        let fila = fila.unwrap();
        let mut campos: Vec<_> = fila.iter().collect();
        if indice == 0 {
            campos[respuesta] = "Texto <em> & \"cita\"\nSegunda línea.";
        }
        campos.extend(["", "", ""]);
        escritor.write_record(campos).unwrap();
    }
    escritor.into_inner().unwrap();
    fs::write(destino, csv_con_bom).unwrap();
}

#[test]
fn importa_el_csv_de_colab_y_protege_el_informe_existente() {
    let carpeta = CarpetaTemporal::nueva();
    let entrada = carpeta.0.join("comparacion.csv");
    let salida = carpeta.0.join("informe.html");
    guardar_csv_como_colab(&entrada);

    let ejecutar_informe = || {
        Command::new(env!("CARGO_BIN_EXE_informe-llm"))
            .arg(&entrada)
            .arg(&salida)
            .output()
            .unwrap()
    };
    let resultado = ejecutar_informe();
    assert!(
        resultado.status.success(),
        "{}",
        String::from_utf8_lossy(&resultado.stderr)
    );

    let html = fs::read_to_string(&salida).unwrap();
    assert!(html.contains("CSV de la ejecución"));
    assert_eq!(html.matches("<details>").count(), 3);
    assert_eq!(html.matches("<meter ").count(), 4);
    assert!(html.contains("Texto &lt;em&gt; &amp; &quot;cita&quot;\nSegunda línea."));
    assert!(!html.contains("Texto <em>"));

    assert!(!ejecutar_informe().status.success());
    assert_eq!(fs::read_to_string(salida).unwrap(), html);
}
