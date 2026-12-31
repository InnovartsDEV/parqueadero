use crate::actor::{cargar_actor, requerir_admin};
use crate::audit::{registrar_log, AccionLog};
use crate::error::AppError;
use crate::ids::nuevo_id;
use crate::models::{
    Actor, ActorOpcion, ActualizarUsuarioInput, CambiarEstadoUsuarioInput, CrearUsuarioInput,
    EstadoUsuario, Perfil, RegistrarOperadorInput, UsuarioDto,
};
use crate::tiempo::{formatear_bd, Reloj};
use crate::validation::{
    parse_estado_usuario, parse_perfil, parse_tipo_documento, validar_documento,
    validar_email_opcional, validar_nombre_completo,
};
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
    let perfil: String = fila.get(5)?;
    let estado: String = fila.get(6)?;
    Ok(UsuarioDto {
        id: fila.get(0)?,
        tipo_documento: fila.get(1)?,
        nombre_completo: fila.get(2)?,
        email: fila.get(3)?,
        cedula: fila.get(4)?,
        perfil: perfil_desde_bd(&perfil).map_err(|_| rusqlite::Error::InvalidQuery)?,
        estado: estado_desde_bd(&estado).map_err(|_| rusqlite::Error::InvalidQuery)?,
        creado_en: fila.get(7)?,
        actualizado_en: fila.get(8)?,
    })
}

const SELECT_USUARIO: &str = "SELECT id, tipo_documento, nombre_completo,
        COALESCE(email, ''), cedula, perfil, estado, creado_en, actualizado_en
        FROM usuarios";

fn obtener_usuario(conn: &Connection, id: &str) -> Result<Option<UsuarioDto>, AppError> {
    let sql = format!("{SELECT_USUARIO} WHERE id = ?1");
    let usuario = conn
        .query_row(&sql, [id], mapear_usuario)
        .optional()
        .map_err(|error| {
            eprintln!("[garita_backend] usuario inválido en BD: {error}");
            AppError::interno()
        })?;
    Ok(usuario)
}

fn verificar_duplicados(
    conn: &Connection,
    email: Option<&str>,
    tipo_documento: &str,
    cedula: &str,
    excluir_id: Option<&str>,
) -> Result<(), AppError> {
    let excluir = excluir_id.unwrap_or("");
    if let Some(email) = email {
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
    }
    let existe_documento: Option<String> = conn
        .query_row(
            "SELECT id FROM usuarios
             WHERE tipo_documento = ?1 AND cedula = ?2 AND id <> ?3",
            params![tipo_documento, cedula, excluir],
            |fila| fila.get(0),
        )
        .optional()?;
    if existe_documento.is_some() {
        return Err(AppError::campo(
            "DOCUMENTO_DUPLICADO",
            "Ya existe un usuario con ese tipo y número de documento.",
            "numero_documento",
        ));
    }
    Ok(())
}

fn descripcion_email(email: &Option<String>) -> String {
    match email {
        Some(valor) if !valor.is_empty() => format!("correo {valor}"),
        _ => "sin correo".to_string(),
    }
}

/// Usuarios activos disponibles para restaurar la sesión (no hay inicio de sesión).
/// No requiere actor ni registra log.
pub fn listar_actores_disponibles(conn: &Connection) -> Result<Vec<ActorOpcion>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, tipo_documento, nombre_completo, COALESCE(email, ''), cedula, perfil
         FROM usuarios
         WHERE estado = 'ACTIVO'
         ORDER BY creado_en, id",
    )?;
    let filas = stmt.query_map([], |fila| {
        let perfil: String = fila.get(5)?;
        Ok(ActorOpcion {
            id: fila.get(0)?,
            tipo_documento: fila.get(1)?,
            nombre_completo: fila.get(2)?,
            email: fila.get(3)?,
            cedula: fila.get(4)?,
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
    let sql = format!("{SELECT_USUARIO} ORDER BY creado_en, id");
    let mut stmt = conn.prepare(&sql)?;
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

/// Registro directo de operador desde la vista de Registro (sin selección previa).
/// Crea un usuario OPERADOR ACTIVO sin correo y lo deja listo como actor de la sesión.
pub fn registrar_operador(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    input: RegistrarOperadorInput,
) -> Result<UsuarioDto, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

    let tipo_documento = parse_tipo_documento(&input.tipo_documento)?;
    let cedula = validar_documento(&tipo_documento, &input.numero_documento)?;
    let nombre_completo = validar_nombre_completo(&input.nombre_completo)?;
    verificar_duplicados(&tx, None, &tipo_documento, &cedula, None)?;

    let ahora = formatear_bd(reloj.ahora());
    let id = nuevo_id();
    tx.execute(
        "INSERT INTO usuarios
           (id, tipo_documento, cedula, nombre_completo, email, perfil, estado, creado_en, actualizado_en)
         VALUES (?1, ?2, ?3, ?4, NULL, 'OPERADOR', 'ACTIVO', ?5, ?5)",
        params![id, tipo_documento, cedula, nombre_completo, ahora],
    )?;
    let creado = obtener_usuario(&tx, &id)?.ok_or_else(AppError::interno)?;
    let actor = Actor {
        id: creado.id.clone(),
        tipo_documento: creado.tipo_documento.clone(),
        nombre_completo: creado.nombre_completo.clone(),
        email: creado.email.clone(),
        cedula: creado.cedula.clone(),
        perfil: creado.perfil,
    };
    registrar_log(
        &tx,
        &actor,
        &ahora,
        AccionLog::UsuarioCreado,
        format!(
            "Operador registrado: {} ({}, documento {} {}), perfil OPERADOR, estado ACTIVO.",
            creado.nombre_completo, creado.id, creado.tipo_documento, creado.cedula
        ),
    )?;
    tx.commit()?;
    Ok(creado)
}

/// RF-08: crear usuario (solo administrador). El correo es opcional.
pub fn crear_usuario(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    input: CrearUsuarioInput,
) -> Result<UsuarioDto, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    requerir_admin(&actor)?;

    let email = validar_email_opcional(input.email.as_deref())?;
    let tipo_documento = parse_tipo_documento(&input.tipo_documento)?;
    let cedula = validar_documento(&tipo_documento, &input.cedula)?;
    let nombre_completo = validar_nombre_completo(&input.nombre_completo)?;
    let perfil = parse_perfil(&input.perfil)?;
    let estado = parse_estado_usuario(input.estado.as_deref().unwrap_or(""))?;
    verificar_duplicados(
        &tx,
        email.as_deref(),
        &tipo_documento,
        &cedula,
        None,
    )?;

    let ahora = formatear_bd(reloj.ahora());
    let id = nuevo_id();
    tx.execute(
        "INSERT INTO usuarios
           (id, tipo_documento, cedula, nombre_completo, email, perfil, estado, creado_en, actualizado_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
        params![
            id,
            tipo_documento,
            cedula,
            nombre_completo,
            email,
            perfil.as_str(),
            estado.as_str(),
            ahora
        ],
    )?;
    registrar_log(
        &tx,
        &actor,
        &ahora,
        AccionLog::UsuarioCreado,
        format!(
            "Usuario {id} creado: {} documento {} {}, nombre {nombre_completo}, perfil {}, estado {}.",
            descripcion_email(&email),
            tipo_documento,
            cedula,
            perfil.as_str(),
            estado.as_str()
        ),
    )?;
    let creado = obtener_usuario(&tx, &id)?.ok_or_else(AppError::interno)?;
    tx.commit()?;
    Ok(creado)
}

/// RF-08: editar correo, documento, nombre o perfil (solo administrador).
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

    let email = validar_email_opcional(input.email.as_deref())?;
    let tipo_documento = parse_tipo_documento(&input.tipo_documento)?;
    let cedula = validar_documento(&tipo_documento, &input.cedula)?;
    let nombre_completo = validar_nombre_completo(&input.nombre_completo)?;
    let perfil = parse_perfil(&input.perfil)?;

    let anterior = obtener_usuario(&tx, usuario_id)?.ok_or_else(|| {
        AppError::nuevo("USUARIO_NO_ENCONTRADO", "El usuario que desea editar no existe.")
    })?;
    verificar_duplicados(
        &tx,
        email.as_deref(),
        &tipo_documento,
        &cedula,
        Some(usuario_id),
    )?;

    let email_anterior = if anterior.email.is_empty() {
        None
    } else {
        Some(anterior.email.clone())
    };
    let mut cambios = Vec::new();
    if email_anterior != email {
        cambios.push(format!(
            "correo: {} -> {}",
            descripcion_email(&email_anterior),
            descripcion_email(&email)
        ));
    }
    if anterior.tipo_documento != tipo_documento {
        cambios.push(format!(
            "tipo de documento: {} -> {}",
            anterior.tipo_documento, tipo_documento
        ));
    }
    if anterior.cedula != cedula {
        cambios.push(format!("número de documento: {} -> {}", anterior.cedula, cedula));
    }
    if anterior.nombre_completo != nombre_completo {
        cambios.push(format!(
            "nombre: {} -> {}",
            anterior.nombre_completo, nombre_completo
        ));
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
         SET tipo_documento = ?1, cedula = ?2, nombre_completo = ?3, email = ?4,
             perfil = ?5, actualizado_en = ?6
         WHERE id = ?7",
        params![
            tipo_documento,
            cedula,
            nombre_completo,
            email,
            perfil.as_str(),
            ahora,
            usuario_id
        ],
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
            anterior.nombre_completo,
            anterior.estado.as_str(),
            nuevo_estado.as_str()
        ),
    )?;
    let actualizado = obtener_usuario(&tx, usuario_id)?.ok_or_else(AppError::interno)?;
    tx.commit()?;
    Ok(actualizado)
}
