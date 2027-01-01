use crate::error::AppError;
use rusqlite::Connection;
use std::path::Path;
use std::time::Duration;

pub const VERSION_ESQUEMA: i64 = 10;
pub const MIGRACION_001: &str = include_str!("../migrations/0001_init.sql");
pub const MIGRACION_002: &str = include_str!("../migrations/0002_operador_documento.sql");
pub const MIGRACION_003: &str = include_str!("../migrations/0003_tarifas_15_minutos.sql");
pub const MIGRACION_004: &str = include_str!("../migrations/0004_movimientos_equivocados.sql");
pub const MIGRACION_005: &str = include_str!("../migrations/0005_ingreso_corregido.sql");
pub const MIGRACION_006: &str = include_str!("../migrations/0006_tipo_pago.sql");
pub const MIGRACION_007: &str = include_str!("../migrations/0007_configuracion.sql");
pub const MIGRACION_008: &str = include_str!("../migrations/0008_acciones_log_nuevas.sql");
pub const MIGRACION_009: &str =
    include_str!("../migrations/0009_facturacion_electronica.sql");
pub const MIGRACION_010: &str =
    include_str!("../migrations/0010_codigo_ingreso_placa_opcional.sql");

fn configurar(conn: &Connection) -> Result<(), AppError> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.busy_timeout(Duration::from_secs(5))?;
    Ok(())
}

fn migrar(conn: &Connection) -> Result<(), AppError> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |fila| fila.get(0))?;
    if version > VERSION_ESQUEMA {
        return Err(AppError::nuevo(
            "BASE_DATOS_VERSION_NO_SOPORTADA",
            "La base de datos fue creada con una versión más reciente del backend.",
        ));
    }
    if version == 0 {
        conn.execute_batch(MIGRACION_001)?;
    }
    if version < 2 {
        // La migración reconstruye usuarios mientras otras tablas la referencian.
        conn.pragma_update(None, "foreign_keys", "OFF")?;
        let resultado = conn.execute_batch(MIGRACION_002);
        conn.pragma_update(None, "foreign_keys", "ON")?;
        resultado?;
    }
    if version < 3 {
        conn.execute_batch(MIGRACION_003)?;
    }
    if version < 4 {
        conn.execute_batch(MIGRACION_004)?;
    }
    if version < 5 {
        conn.execute_batch(MIGRACION_005)?;
    }
    if version < 6 {
        conn.execute_batch(MIGRACION_006)?;
    }
    if version < 7 {
        conn.execute_batch(MIGRACION_007)?;
    }
    if version < 8 {
        conn.execute_batch(MIGRACION_008)?;
    }
    if version < 9 {
        conn.execute_batch(MIGRACION_009)?;
    }
    if version < 10 {
        // La migración reconstruye ingresos y tiquetes mientras otras tablas la referencian.
        conn.pragma_update(None, "foreign_keys", "OFF")?;
        let resultado = conn.execute_batch(MIGRACION_010);
        conn.pragma_update(None, "foreign_keys", "ON")?;
        resultado?;
    }
    if version < VERSION_ESQUEMA {
        conn.pragma_update(None, "user_version", VERSION_ESQUEMA)?;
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
