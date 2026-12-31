use crate::error::AppError;
use crate::models::{Actor, EstadoUsuario, Perfil, UsuarioRef};
use rusqlite::{Connection, OptionalExtension};

/// Carga el usuario que actúa en la operación y exige que esté activo.
/// No hay inicio de sesión: el frontend envía el UUID del usuario seleccionado.
pub fn cargar_actor(conn: &Connection, usuario_id: &str) -> Result<Actor, AppError> {
    let fila = conn
        .query_row(
            "SELECT id, tipo_documento, nombre_completo, COALESCE(email, ''), cedula, perfil, estado
             FROM usuarios WHERE id = ?1",
            [usuario_id],
            |fila| {
                Ok((
                    fila.get::<_, String>(0)?,
                    fila.get::<_, String>(1)?,
                    fila.get::<_, String>(2)?,
                    fila.get::<_, String>(3)?,
                    fila.get::<_, String>(4)?,
                    fila.get::<_, String>(5)?,
                    fila.get::<_, String>(6)?,
                ))
            },
        )
        .optional()?;

    let Some((id, tipo_documento, nombre_completo, email, cedula, perfil, estado)) = fila else {
        return Err(AppError::nuevo(
            "USUARIO_NO_ENCONTRADO",
            "El usuario seleccionado no existe.",
        ));
    };
    if estado == EstadoUsuario::Inactivo.as_str() {
        return Err(AppError::nuevo("USUARIO_INACTIVO", "Usuario inactivo"));
    }
    let perfil = match perfil.as_str() {
        "ADMINISTRADOR" => Perfil::Administrador,
        "OPERADOR" => Perfil::Operador,
        _ => return Err(AppError::interno()),
    };
    Ok(Actor {
        id,
        tipo_documento,
        nombre_completo,
        email,
        cedula,
        perfil,
    })
}

pub fn requerir_admin(actor: &Actor) -> Result<(), AppError> {
    if actor.perfil != Perfil::Administrador {
        return Err(AppError::nuevo(
            "NO_AUTORIZADO",
            "No tiene permiso para realizar esta acción.",
        ));
    }
    Ok(())
}

pub fn referencia(actor: &Actor) -> UsuarioRef {
    UsuarioRef {
        id: actor.id.clone(),
        tipo_documento: actor.tipo_documento.clone(),
        nombre_completo: actor.nombre_completo.clone(),
        email: actor.email.clone(),
        cedula: actor.cedula.clone(),
        perfil: actor.perfil,
    }
}
