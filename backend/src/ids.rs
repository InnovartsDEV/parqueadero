use crate::error::AppError;
use chrono::NaiveDateTime;
use rusqlite::Connection;
use uuid::Uuid;

/// UUID fijo del administrador inicial (migración 0001).
pub const ADMIN_ID_INICIAL: &str = "01900000-0000-7000-8000-000000000001";

/// UUID v7: único y ordenable por tiempo de creación.
pub fn nuevo_id() -> String {
    Uuid::now_v7().to_string()
}

/// Código legible único: ING-AAAAMMDD-XXXXXXXX o SAL-AAAAMMDD-XXXXXXXX.
pub fn generar_codigo_unico(
    conn: &Connection,
    tabla: &str,
    prefijo: &str,
    fecha: NaiveDateTime,
) -> Result<String, AppError> {
    let sql = format!("SELECT COUNT(*) FROM {tabla} WHERE codigo = ?1");
    for _ in 0..20 {
        let aleatorio = Uuid::new_v4().simple().to_string();
        let codigo = format!(
            "{prefijo}-{}-{}",
            fecha.format("%Y%m%d"),
            aleatorio[..8].to_uppercase()
        );
        let existe: i64 = conn.query_row(&sql, [&codigo], |fila| fila.get(0))?;
        if existe == 0 {
            return Ok(codigo);
        }
    }
    Err(AppError::interno())
}
