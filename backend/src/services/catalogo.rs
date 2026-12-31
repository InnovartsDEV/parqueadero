use crate::actor::cargar_actor;
use crate::error::AppError;
use crate::models::{CatalogoDto, OpcionCatalogoDto};
use crate::validation::TIPOS_DOCUMENTO;
use rusqlite::Connection;

/// Tipos de documento disponibles para el registro directo del operador.
pub fn listar_tipos_documento() -> Vec<OpcionCatalogoDto> {
    TIPOS_DOCUMENTO
        .iter()
        .map(|(valor, etiqueta)| OpcionCatalogoDto {
            valor: (*valor).to_string(),
            etiqueta: (*etiqueta).to_string(),
        })
        .collect()
}

/// Opciones para los desplegables del frontend. Exige un actor activo.
pub fn obtener_catalogo(conn: &Connection, actor_id: &str) -> Result<CatalogoDto, AppError> {
    let _actor = cargar_actor(conn, actor_id)?;

    let mut stmt = conn.prepare(
        "SELECT codigo, nombre FROM parques WHERE activo = 1 ORDER BY codigo",
    )?;
    let filas = stmt.query_map([], |fila| {
        Ok(OpcionCatalogoDto {
            valor: fila.get(0)?,
            etiqueta: fila.get(1)?,
        })
    })?;
    let mut parques = Vec::new();
    for fila in filas {
        parques.push(fila?);
    }

    let opcion = |valor: &str, etiqueta: &str| OpcionCatalogoDto {
        valor: valor.to_string(),
        etiqueta: etiqueta.to_string(),
    };

    Ok(CatalogoDto {
        parques,
        tipos_vehiculo: vec![
            opcion("VEHICULO", "Vehículo"),
            opcion("MOTO", "Moto"),
        ],
        tipos_documento: listar_tipos_documento(),
        perfiles: vec![
            opcion("ADMINISTRADOR", "Administrador"),
            opcion("OPERADOR", "Operador"),
        ],
        estados_usuario: vec![
            opcion("ACTIVO", "Activo"),
            opcion("INACTIVO", "Inactivo"),
        ],
        modalidades: vec![
            opcion("HORA_FRACCION", "Hora o fracción"),
            opcion("TARIFA_UNICA", "Tarifa única"),
        ],
    })
}
