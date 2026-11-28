#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod proyectos;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            proyectos::mtr_carpeta,
            proyectos::mtr_elegir_carpeta,
            proyectos::mtr_guardar,
            proyectos::mtr_abrir,
            proyectos::mtr_leer,
            proyectos::mtr_archivo_inicial,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar MetricAr");
}
