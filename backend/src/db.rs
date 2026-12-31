use crate::error::AppError;
use rusqlite::Connection;
use std::path::Path;
use std::time::Duration;

pub const VERSION_ESQUEMA: i64 = 1;
pub const MIGRACION_001: &str = include_str!("../migrations/0001_init.sql");

fn configurar(conn: &Connection) -> Result<(), AppError> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.busy_timeout(Duration::from_secs(5))?;
    Ok(())
}

fn migrar(conn: &Connection) -> Result<(), AppError> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |fila| fila.get(0))?;
    if version == 0 {
        conn.execute_batch(MIGRACION_001)?;
        conn.pragma_update(None, "user_version", VERSION_ESQUEMA)?;
    } else if version > VERSION_ESQUEMA {
        return Err(AppError::nuevo(
            "BASE_DATOS_VERSION_NO_SOPORTADA",
            "La base de datos fue creada con una versión más reciente del backend.",
        ));
    }
    Ok(())
}

/// Base en memoria con el esquema y los datos iniciales (para pruebas).
pub fn abrir_en_memoria() -> Result<Connection, AppError> {
    let conn = Connection::open_in_memory()?;
    configurar(&conn)?;
    migrar(&conn)?;
    Ok(conn)
}

/// Abre (o crea) la base SQLite en disco y aplica las migraciones pendientes.
pub fn abrir_archivo(ruta: &Path) -> Result<Connection, AppError> {
    if let Some(padre) = ruta.parent() {
        if !padre.as_os_str().is_empty() {
            std::fs::create_dir_all(padre).map_err(|error| {
                eprintln!("[garita_backend] no se pudo crear carpeta de BD: {error}");
                AppError::interno()
            })?;
        }
    }
    let conn = Connection::open(ruta)?;
    configurar(&conn)?;
    migrar(&conn)?;
    Ok(conn)
}
