use garita_backend::tauri_commands::{self, BackendState};
use std::path::PathBuf;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

/// Abre el diálogo nativo para elegir dónde guardar el archivo exportado.
#[tauri::command]
async fn elegir_ruta_guardado(app: tauri::AppHandle, nombre: String) -> Option<String> {
    let extension = nombre
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let (label, ext) = if extension == "xlsx" {
        ("Excel", "xlsx")
    } else {
        ("CSV", "csv")
    };
    app.dialog()
        .file()
        .set_file_name(&nombre)
        .add_filter(label, &[ext])
        .blocking_save_file()
        .and_then(|archivo| archivo.into_path().ok())
        .map(|ruta| ruta.to_string_lossy().into_owned())
}

/// Guarda un archivo de texto (por ejemplo el CSV exportado) en la ruta elegida.
#[tauri::command]
fn guardar_archivo(ruta: String, contenido: String) -> Result<(), String> {
    std::fs::write(&ruta, contenido).map_err(|error| format!("No se pudo guardar el archivo: {error}"))
}

/// Guarda un archivo binario (por ejemplo la plantilla XLSX) desde base64.
#[tauri::command]
fn guardar_archivo_base64(ruta: String, contenido_base64: String) -> Result<(), String> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let bytes = STANDARD
        .decode(contenido_base64)
        .map_err(|error| format!("El archivo no tiene un formato válido: {error}"))?;
    std::fs::write(&ruta, bytes).map_err(|error| format!("No se pudo guardar el archivo: {error}"))
}

/// Base portable: `garita.db` junto al ejecutable cuando la carpeta permite escribir.
/// Si el ejecutable está en una carpeta de solo lectura (p. ej. Program Files),
/// se usa el directorio de datos de la aplicación.
fn resolver_ruta_bd(app: &tauri::App) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if let Ok(ejecutable) = std::env::current_exe() {
        if let Some(carpeta) = ejecutable.parent() {
            let ruta_portable = carpeta.join("garita.db");
            let se_puede_escribir = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&ruta_portable)
                .is_ok();
            if se_puede_escribir {
                return Ok(ruta_portable);
            }
        }
    }
    Ok(app.path().app_data_dir()?.join("garita.db"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_printer::init())
        .setup(|app| {
            let ruta = resolver_ruta_bd(app)?;
            let estado = BackendState::desde_archivo(&ruta)?;
            app.manage(estado);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            elegir_ruta_guardado,
            guardar_archivo,
            guardar_archivo_base64,
            tauri_commands::listar_actores_disponibles,
            tauri_commands::listar_tipos_documento,
            tauri_commands::obtener_catalogo,
            tauri_commands::listar_usuarios,
            tauri_commands::registrar_operador,
            tauri_commands::crear_usuario,
            tauri_commands::actualizar_usuario,
            tauri_commands::cambiar_estado_usuario,
            tauri_commands::listar_parametros,
            tauri_commands::actualizar_parametro,
            tauri_commands::obtener_configuracion,
            tauri_commands::actualizar_qr_texto,
            tauri_commands::registrar_ingreso,
            tauri_commands::calcular_salida,
            tauri_commands::confirmar_pago_y_salida,
            tauri_commands::obtener_tiquete_ingreso,
            tauri_commands::obtener_tiquete_salida,
            tauri_commands::marcar_tiquete_impreso,
            tauri_commands::registrar_reimpresion_tiquete,
            tauri_commands::marcar_ingreso_equivocado,
            tauri_commands::corregir_ingreso,
            tauri_commands::marcar_salida_equivocada,
            tauri_commands::consultar_log,
            tauri_commands::listar_logs,
            tauri_commands::generar_reporte_recaudo,
            tauri_commands::generar_reporte_vehiculos,
            tauri_commands::exportar_reporte_recaudo,
            tauri_commands::exportar_reporte_vehiculos,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar Garita");
}
