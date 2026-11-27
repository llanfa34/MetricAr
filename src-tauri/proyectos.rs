// Guardado y apertura de proyectos .mtr para MetricAr (Tauri).
// Carpeta por defecto: Documentos\MetricAr\Proyectos. El usuario puede cambiarla y queda recordada.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

const EXT: &str = "mtr";
const FORMATO: &str = "metricar-visor";
const VERSION_MAX: u64 = 1;

#[derive(Serialize, Deserialize, Default)]
struct Config {
    carpeta_proyectos: Option<String>,
}

fn ruta_config(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("config.json"))
}

fn leer_config(app: &AppHandle) -> Config {
    ruta_config(app)
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn guardar_config(app: &AppHandle, cfg: &Config) -> Result<(), String> {
    let p = ruta_config(app)?;
    let txt = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(p, txt).map_err(|e| e.to_string())
}

fn carpeta_proyectos(app: &AppHandle) -> Result<PathBuf, String> {
    let cfg = leer_config(app);
    let dir = match cfg.carpeta_proyectos {
        Some(c) => PathBuf::from(c),
        None => app
            .path()
            .document_dir()
            .map_err(|e| e.to_string())?
            .join("MetricAr")
            .join("Proyectos"),
    };
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

// Misma validación que electron/mtr-format.js: el archivo tiene que ser de MetricAr y de una versión que entendamos.
fn validar(texto: &str) -> Result<(), String> {
    let v: serde_json::Value = serde_json::from_str(texto)
        .map_err(|_| "El archivo está dañado o no es un proyecto de MetricAr.".to_string())?;
    if v.get("formato").and_then(|f| f.as_str()) != Some(FORMATO) {
        return Err("El archivo no es un proyecto de MetricAr.".into());
    }
    let version = v.get("version").and_then(|x| x.as_u64()).unwrap_or(u64::MAX);
    if version > VERSION_MAX {
        return Err("Este proyecto fue creado con una versión más nueva de MetricAr. Actualizá el programa.".into());
    }
    let tiene_listas = v.get("espacios").map_or(false, |x| x.is_array())
        && v.get("muros").map_or(false, |x| x.is_array());
    if !tiene_listas {
        return Err("Al proyecto le faltan ambientes o muros.".into());
    }
    Ok(())
}

// "Casa Pérez 1.pdf" -> "Casa Pérez 1.mtr"
fn nombre_sugerido(plan: &str) -> String {
    let mut base = plan.trim().to_string();
    if let Some(i) = base.rfind('.') {
        let ext = base[i + 1..].to_lowercase();
        if ["pdf", "png", "jpg", "jpeg", "webp", "bmp"].contains(&ext.as_str()) {
            base.truncate(i);
        }
    }
    let limpio: String = base
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) { '-' } else { c })
        .collect();
    let limpio = limpio.trim();
    let limpio = if limpio.is_empty() { "proyecto" } else { limpio };
    format!("{}.{}", limpio, EXT)
}

// Devuelve Some(ruta) si se guardó, None si el usuario canceló.
#[tauri::command]
pub async fn mtr_guardar(app: AppHandle, contenido: String, nombre: String) -> Result<Option<String>, String> {
    let carpeta = carpeta_proyectos(&app)?;
    let sugerido = nombre_sugerido(&nombre);
    let elegido = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_title("Guardar proyecto de MetricAr")
            .set_directory(&carpeta)
            .set_file_name(&sugerido)
            .add_filter("Proyecto de MetricAr", &[EXT])
            .save_file()
    })
    .await
    .map_err(|e| e.to_string())?;

    let Some(mut ruta) = elegido else { return Ok(None) };
    let tiene_ext = ruta
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case(EXT))
        .unwrap_or(false);
    if !tiene_ext {
        ruta.set_extension(EXT);
    }
    fs::write(&ruta, contenido).map_err(|e| format!("No se pudo guardar: {}", e))?;
    Ok(Some(ruta.to_string_lossy().into_owned()))
}

// Devuelve Some(texto) con el proyecto validado, None si el usuario canceló.
#[tauri::command]
pub async fn mtr_abrir(app: AppHandle) -> Result<Option<String>, String> {
    let carpeta = carpeta_proyectos(&app)?;
    let elegido = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_title("Abrir proyecto de MetricAr")
            .set_directory(&carpeta)
            .add_filter("Proyecto de MetricAr", &[EXT])
            .pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;

    let Some(ruta) = elegido else { return Ok(None) };
    mtr_leer(ruta.to_string_lossy().into_owned()).map(Some)
}

// Lee un .mtr desde una ruta y lo valida.
#[tauri::command]
pub fn mtr_leer(ruta: String) -> Result<String, String> {
    if !ruta.to_lowercase().ends_with(".mtr") {
        return Err("El archivo no es un proyecto de MetricAr.".into());
    }
    let texto = fs::read_to_string(&ruta).map_err(|_| "No se pudo leer el archivo.".to_string())?;
    validar(&texto)?;
    Ok(texto)
}

#[tauri::command]
pub async fn mtr_elegir_carpeta(app: AppHandle) -> Result<Option<String>, String> {
    let actual = carpeta_proyectos(&app)?;
    let elegido = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new().set_directory(&actual).pick_folder()
    })
    .await
    .map_err(|e| e.to_string())?;

    let Some(dir) = elegido else { return Ok(None) };
    let texto = dir.to_string_lossy().into_owned();
    let mut cfg = leer_config(&app);
    cfg.carpeta_proyectos = Some(texto.clone());
    guardar_config(&app, &cfg)?;
    Ok(Some(texto))
}

#[tauri::command]
pub fn mtr_carpeta(app: AppHandle) -> Result<String, String> {
    Ok(carpeta_proyectos(&app)?.to_string_lossy().into_owned())
}

// Si Windows abrió MetricAr con un .mtr (doble clic), devuelve esa ruta.
#[tauri::command]
pub fn mtr_archivo_inicial() -> Option<String> {
    std::env::args()
        .skip(1)
        .find(|a| a.to_lowercase().ends_with(".mtr"))
}
