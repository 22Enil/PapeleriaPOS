use std::fs;
use std::path::PathBuf;

use rusqlite::Connection;
use tauri::AppHandle;
use tauri::Manager;

const SCHEMA: &str = include_str!("schema.sql");

/// Abre (o crea) papeleria.db en el directorio de datos de la app
/// (%APPDATA%/com.papeleria.tpos en Windows) y aplica el esquema.
///
/// Diferencia con el oraculo Python: alla la ruta era relativa al
/// directorio donde corriera uvicorn; aqui siempre es el directorio
/// de datos del usuario, escribible y estable.
pub fn init(app: &AppHandle) -> Result<Connection, String> {
    let data_dir: PathBuf = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo resolver el directorio de datos: {e}"))?;

    fs::create_dir_all(&data_dir)
        .map_err(|e| format!("No se pudo crear el directorio de datos: {e}"))?;

    let db_path = data_dir.join("papeleria.db");

    let conn = Connection::open(&db_path)
        .map_err(|e| format!("No se pudo abrir la base de datos: {e}"))?;

    conn.execute_batch(SCHEMA)
        .map_err(|e| format!("Error inicializando el esquema: {e}"))?;

    Ok(conn)
}
