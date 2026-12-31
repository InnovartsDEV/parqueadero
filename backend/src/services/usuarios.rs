use crate::actor::{cargar_actor, requerir_admin};
use crate::audit::{registrar_log, AccionLog};
use crate::error::AppError;
use crate::ids::nuevo_id;
use crate::models::{
    ActorOpcion, ActualizarUsuarioInput, CambiarEstadoUsuarioInput, CrearUsuarioInput,
    EstadoUsuario, Perfil, UsuarioDto,
};
use crate::tiempo::{formatear_bd, Reloj};
use crate::validation::{parse_estado_usuario, parse_perfil, validar_cedula, validar_email};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

fn perfil_desde_bd(texto: &str) -> Result<Perfil, AppError> {
    match texto {
        "ADMINISTRADOR" => Ok(Perfil::Administrador),
        "OPERADOR" => Ok(Perfil::Operador),
        _ => Err(AppError::interno()),
    }
}

fn estado_desde_bd(texto: &str) -> Result<EstadoUsuario, AppError> {
    match texto {
        "ACTIVO" => Ok(EstadoUsuario::Activo),
        "INACTIVO" => Ok(EstadoUsuario::Inactivo),
        _ => Err(AppError::interno()),
    }
}

fn mapear_usuario(fila: &rusqlite::Row<'_>) -> rusqlite::Result<UsuarioDto> {
    let perfil: String = fila.get(3)?;
    let estado: String = fila.get(4)?;
    Ok(UsuarioDto {
        id: fila.get(0)?,
        email: fila.get(1)?,
        cedula: fila.get(2)?,
        perfil: perfil_desde_bd(&perfil).map_err(|_| rusqlite::Error::InvalidQuery)?,
        estado: estado_desde_bd(&estado).map_err(|_| rusqlite::Error::InvalidQuery)?,
        creado_en: fila.get(5)?,
        actualizado_en: fila.get(6)?,
    })
}

fn obtener_usuario(conn: &Connection, id: &str) -> Result<Option<UsuarioDto>, AppError> {
    let usuario = conn
        .query_row(
            "SELECT id, email, cedula, perfil, estado, creado_en, actualizado_en
             FROM usuarios WHERE id = ?1",
            [id],
            mapear_usuario,
        )
        .optional()
        .map_err(|error| {
            eprintln!("[garita_backend] usuario inválido en BD: {error}");
            AppError::interno()
        })?;
    Ok(usuario)
}

fn verificar_duplicados(
    conn: &Connection,
    email: &str,
    cedula: &str,
    excluir_id: Option<&str>,
) -> Result<(), AppError> {
    let excluir = excluir_id.unwrap_or("");
    let existe_email: Option<String> = conn
        .query_row(
            "SELECT id FROM usuarios WHERE lower(email) = lower(?1) AND id <> ?2",
            params![email, excluir],
            |fila| fila.get(0),
        )
        .optional()?;
    if existe_email.is_some() {
        return Err(AppError::campo(
            "EMAIL_DUPLICADO",
            "Ya existe un usuario con ese correo electrónico.",
            "email",
        ));
    }
    let existe_cedula: Option<String> = conn
        .query_row(
            "SELECT id FROM usuarios WHERE cedula = ?1 AND id <> ?2",
            params![cedula, excluir],
            |fila| fila.get(0),
        )
        .optional()?;
    if existe_cedula.is_some() {
        return Err(AppError::campo(
            "CEDULA_DUPLICADA",
            "Ya existe un usuario con esa cédula.",
            "cedula",
        ));
    }
    Ok(())
}

/// Usuarios activos disponibles para que el frontend seleccione quién opera
/// (no hay inicio de sesión). No requiere actor ni registra log.
pub fn listar_actores_disponibles(conn: &Connection) -> Result<Vec<ActorOpcion>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, email, cedula, perfil
         FROM usuarios
         WHERE estado = 'ACTIVO'
         ORDER BY creado_en, id",
    )?;
    let filas = stmt.query_map([], |fila| {
        let perfil: String = fila.get(3)?;
        Ok(ActorOpcion {
            id: fila.get(0)?,
            email: fila.get(1)?,
            cedula: fila.get(2)?,
            perfil: perfil_desde_bd(&perfil).map_err(|_| rusqlite::Error::InvalidQuery)?,
        })
    })?;
    let mut actores = Vec::new();
    for fila in filas {
        actores.push(fila.map_err(|error| {
            eprintln!("[garita_backend] perfil inválido en BD: {error}");
            AppError::interno()
        })?);
    }
    Ok(actores)
}

/// Listado de usuarios. Solo administrador. No es una acción obligatoria del log.
pub fn listar_usuarios(conn: &Connection, actor_id: &str) -> Result<Vec<UsuarioDto>, AppError> {
    let actor = cargar_actor(conn, actor_id)?;
    requerir_admin(&actor)?;
    let mut stmt = conn.prepare(
        "SELECT id, email, cedula, perfil, estado, creado_en, actualizado_en
         FROM usuarios ORDER BY creado_en, id",
    )?;
    let filas = stmt.query_map([], mapear_usuario)?;
    let mut usuarios = Vec::new();
    for fila in filas {
        usuarios.push(fila.map_err(|error| {
            eprintln!("[garita_backend] usuario inválido en BD: {error}");
            AppError::interno()
        })?);
    }
    Ok(usuarios)
}

/// RF-08: crear usuario (solo administrador).
pub fn crear_usuario(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    input: CrearUsuarioInput,
) -> Result<UsuarioDto, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    requerir_admin(&actor)?;

    let email = validar_email(&input.email)?;
    let cedula = validar_cedula(&input.cedula)?;
    let perfil = parse_perfil(&input.perfil)?;
    let estado = parse_estado_usuario(input.estado.as_deref().unwrap_or(""))?;
    verificar_duplicados(&tx, &email, &cedula, None)?;

    let ahora = formatear_bd(reloj.ahora());
    let id = nuevo_id();
    tx.execute(
        "INSERT INTO usuarios (id, email, cedula, perfil, estado, creado_en, actualizado_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        params![id, email, cedula, perfil.as_str(), estado.as_str(), ahora],
    )?;
    registrar_log(
        &tx,
        &actor,
        &ahora,
        AccionLog::UsuarioCreado,
        format!(
            "Usuario {id} creado: correo {email}, cédula {cedula}, perfil {}, estado {}.",
            perfil.as_str(),
            estado.as_str()
        ),
    )?;
    let creado = obtener_usuario(&tx, &id)?.ok_or_else(AppError::interno)?;
    tx.commit()?;
    Ok(creado)
}

/// RF-08: editar correo, cédula o perfil (solo administrador).
/// El estado se cambia con `cambiar_estado_usuario`.
pub fn actualizar_usuario(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    usuario_id: &str,
    input: ActualizarUsuarioInput,
) -> Result<UsuarioDto, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    requerir_admin(&actor)?;

    let email = validar_email(&input.email)?;
    let cedula = validar_cedula(&input.cedula)?;
    let perfil = parse_perfil(&input.perfil)?;

    let anterior = obtener_usuario(&tx, usuario_id)?.ok_or_else(|| {
        AppError::nuevo("USUARIO_NO_ENCONTRADO", "El usuario que desea editar no existe.")
    })?;
    verificar_duplicados(&tx, &email, &cedula, Some(usuario_id))?;

    let mut cambios = Vec::new();
    if anterior.email != email {
        cambios.push(format!("correo: {} -> {}", anterior.email, email));
    }
    if anterior.cedula != cedula {
        cambios.push(format!("cédula: {} -> {}", anterior.cedula, cedula));
    }
    if anterior.perfil != perfil {
        cambios.push(format!(
            "perfil: {} -> {}",
            anterior.perfil.as_str(),
            perfil.as_str()
        ));
    }

    if cambios.is_empty() {
        tx.commit()?;
        return Ok(anterior);
    }

    let ahora = formatear_bd(reloj.ahora());
    tx.execute(
        "UPDATE usuarios
         SET email = ?1, cedula = ?2, perfil = ?3, actualizado_en = ?4
         WHERE id = ?5",
        params![email, cedula, perfil.as_str(), ahora, usuario_id],
    )?;
    registrar_log(
        &tx,
        &actor,
        &ahora,
        AccionLog::UsuarioEditado,
        format!("Usuario {usuario_id} editado: {}.", cambios.join("; ")),
    )?;
    let actualizado = obtener_usuario(&tx, usuario_id)?.ok_or_else(AppError::interno)?;
    tx.commit()?;
    Ok(actualizado)
}

/// RF-08: inactivar o reactivar un usuario (solo administrador).
pub fn cambiar_estado_usuario(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    usuario_id: &str,
    input: CambiarEstadoUsuarioInput,
) -> Result<UsuarioDto, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    requerir_admin(&actor)?;
    let nuevo_estado = parse_estado_usuario(&input.estado)?;

    let anterior = obtener_usuario(&tx, usuario_id)?.ok_or_else(|| {
        AppError::nuevo("USUARIO_NO_ENCONTRADO", "El usuario solicitado no existe.")
    })?;
    if anterior.estado == nuevo_estado {
        tx.commit()?;
        return Ok(anterior);
    }

    let ahora = formatear_bd(reloj.ahora());
    tx.execute(
        "UPDATE usuarios SET estado = ?1, actualizado_en = ?2 WHERE id = ?3",
        params![nuevo_estado.as_str(), ahora, usuario_id],
    )?;
    let (accion, verbo) = match nuevo_estado {
        EstadoUsuario::Inactivo => (AccionLog::UsuarioInactivo, "inactivado"),
        EstadoUsuario::Activo => (AccionLog::UsuarioReactivado, "reactivado"),
    };
    registrar_log(
        &tx,
        &actor,
        &ahora,
        accion,
        format!(
            "Usuario {usuario_id} ({}) {verbo}: estado {} -> {}.",
            anterior.email,
            anterior.estado.as_str(),
            nuevo_estado.as_str()
        ),
    )?;
    let actualizado = obtener_usuario(&tx, usuario_id)?.ok_or_else(AppError::interno)?;
    tx.commit()?;
    Ok(actualizado)
}
