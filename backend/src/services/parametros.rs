use crate::actor::{cargar_actor, requerir_admin};
use crate::audit::{registrar_log, AccionLog};
use crate::error::AppError;
use crate::models::{
    ActualizarParametroInput, Modalidad, ParametroDto, Parqueadero, Perfil, TipoVehiculo, UsuarioRef,
};
use crate::tiempo::{formatear_bd, Reloj};
use crate::validation::{parse_modalidad, parse_parqueadero, parse_tipo_vehiculo};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

fn parse_parqueadero_bd(texto: &str) -> Result<Parqueadero, AppError> {
    match texto {
        "A" => Ok(Parqueadero::A),
        "B" => Ok(Parqueadero::B),
        _ => Err(AppError::interno()),
    }
}

fn parse_tipo_bd(texto: &str) -> Result<TipoVehiculo, AppError> {
    match texto {
        "VEHICULO" => Ok(TipoVehiculo::Vehiculo),
        "MOTO" => Ok(TipoVehiculo::Moto),
        _ => Err(AppError::interno()),
    }
}

fn parse_modalidad_bd(texto: &str) -> Result<Modalidad, AppError> {
    match texto {
        "HORA_FRACCION" => Ok(Modalidad::HoraFraccion),
        "TARIFA_UNICA" => Ok(Modalidad::TarifaUnica),
        _ => Err(AppError::interno()),
    }
}

fn parse_perfil_bd(texto: &str) -> Result<Perfil, AppError> {
    match texto {
        "ADMINISTRADOR" => Ok(Perfil::Administrador),
        "OPERADOR" => Ok(Perfil::Operador),
        _ => Err(AppError::interno()),
    }
}

fn obtener_parametro(
    conn: &Connection,
    parqueadero: Parqueadero,
    tipo_vehiculo: TipoVehiculo,
) -> Result<Option<ParametroDto>, AppError> {
    let fila = conn
        .query_row(
            "SELECT t.parqueadero, t.tipo_vehiculo, t.modalidad, t.valor, t.actualizado_en,
                    u.id, u.tipo_documento, u.nombre_completo, COALESCE(u.email, ''), u.cedula, u.perfil
             FROM tarifas t
             LEFT JOIN usuarios u ON u.id = t.actualizado_por
             WHERE t.parqueadero = ?1 AND t.tipo_vehiculo = ?2",
            params![parqueadero.as_str(), tipo_vehiculo.as_str()],
            |fila| {
                Ok((
                    fila.get::<_, String>(0)?,
                    fila.get::<_, String>(1)?,
                    fila.get::<_, String>(2)?,
                    fila.get::<_, i64>(3)?,
                    fila.get::<_, String>(4)?,
                    fila.get::<_, Option<String>>(5)?,
                    fila.get::<_, Option<String>>(6)?,
                    fila.get::<_, Option<String>>(7)?,
                    fila.get::<_, Option<String>>(8)?,
                    fila.get::<_, Option<String>>(9)?,
                    fila.get::<_, Option<String>>(10)?,
                ))
            },
        )
        .optional()?;

    let Some((
        parque,
        tipo,
        modalidad,
        valor,
        actualizado_en,
        uid,
        tipo_documento,
        nombre_completo,
        email,
        cedula,
        perfil,
    )) = fila
    else {
        return Ok(None);
    };
    let actualizado_por = match (
        uid,
        tipo_documento,
        nombre_completo,
        email,
        cedula,
        perfil,
    ) {
        (
            Some(id),
            Some(tipo_documento),
            Some(nombre_completo),
            Some(email),
            Some(cedula),
            Some(perfil),
        ) => Some(UsuarioRef {
            id,
            tipo_documento,
            nombre_completo,
            email,
            cedula,
            perfil: parse_perfil_bd(&perfil)?,
        }),
        _ => None,
    };
    Ok(Some(ParametroDto {
        parqueadero: parse_parqueadero_bd(&parque)?,
        tipo_vehiculo: parse_tipo_bd(&tipo)?,
        modalidad: parse_modalidad_bd(&modalidad)?,
        valor,
        actualizado_en,
        actualizado_por,
    }))
}

/// RF-07: listar parámetros. Solo administrador (puede ver y modificar).
pub fn listar_parametros(
    conn: &Connection,
    actor_id: &str,
) -> Result<Vec<ParametroDto>, AppError> {
    let actor = cargar_actor(conn, actor_id)?;
    requerir_admin(&actor)?;
    let mut stmt = conn.prepare(
        "SELECT t.parqueadero, t.tipo_vehiculo, t.modalidad, t.valor, t.actualizado_en,
                u.id, u.tipo_documento, u.nombre_completo, COALESCE(u.email, ''), u.cedula, u.perfil
         FROM tarifas t
         LEFT JOIN usuarios u ON u.id = t.actualizado_por
         ORDER BY CASE t.parqueadero WHEN 'A' THEN 1 ELSE 2 END,
                  CASE t.tipo_vehiculo WHEN 'VEHICULO' THEN 1 ELSE 2 END",
    )?;
    let filas = stmt.query_map([], |fila| {
        Ok((
            fila.get::<_, String>(0)?,
            fila.get::<_, String>(1)?,
            fila.get::<_, String>(2)?,
            fila.get::<_, i64>(3)?,
            fila.get::<_, String>(4)?,
            fila.get::<_, Option<String>>(5)?,
            fila.get::<_, Option<String>>(6)?,
            fila.get::<_, Option<String>>(7)?,
            fila.get::<_, Option<String>>(8)?,
            fila.get::<_, Option<String>>(9)?,
            fila.get::<_, Option<String>>(10)?,
        ))
    })?;

    let mut parametros = Vec::new();
    for fila in filas {
        let (
            parque,
            tipo,
            modalidad,
            valor,
            actualizado_en,
            uid,
            tipo_documento,
            nombre_completo,
            email,
            cedula,
            perfil,
        ) = fila?;
        let actualizado_por = match (
            uid,
            tipo_documento,
            nombre_completo,
            email,
            cedula,
            perfil,
        ) {
            (
                Some(id),
                Some(tipo_documento),
                Some(nombre_completo),
                Some(email),
                Some(cedula),
                Some(perfil),
            ) => Some(UsuarioRef {
                id,
                tipo_documento,
                nombre_completo,
                email,
                cedula,
                perfil: parse_perfil_bd(&perfil)?,
            }),
            _ => None,
        };
        parametros.push(ParametroDto {
            parqueadero: parse_parqueadero_bd(&parque)?,
            tipo_vehiculo: parse_tipo_bd(&tipo)?,
            modalidad: parse_modalidad_bd(&modalidad)?,
            valor,
            actualizado_en,
            actualizado_por,
        });
    }
    Ok(parametros)
}

/// RF-07: actualizar modalidad y valor de una combinación parqueadero/tipo.
/// Solo administrador. Registra valor anterior y nuevo en el log.
pub fn actualizar_parametro(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    input: ActualizarParametroInput,
) -> Result<ParametroDto, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    requerir_admin(&actor)?;

    let parqueadero = parse_parqueadero(&input.parqueadero)?;
    let tipo_vehiculo = parse_tipo_vehiculo(&input.tipo_vehiculo)?;
    let modalidad = parse_modalidad(&input.modalidad)?;
    let Some(valor) = input.valor else {
        return Err(AppError::campo(
            "CAMPO_OBLIGATORIO",
            "El valor es obligatorio.",
            "valor",
        ));
    };
    if valor <= 0 {
        return Err(AppError::campo(
            "VALOR_INVALIDO",
            "El valor debe ser un número mayor que cero.",
            "valor",
        ));
    }

    let anterior = obtener_parametro(&tx, parqueadero, tipo_vehiculo)?.ok_or_else(|| {
        AppError::nuevo(
            "PARAMETRO_NO_ENCONTRADO",
            "No existe un parámetro para ese parqueadero y tipo de vehículo.",
        )
    })?;

    let mut cambios = Vec::new();
    if anterior.modalidad != modalidad {
        cambios.push(format!(
            "modalidad {} -> {}",
            anterior.modalidad.as_str(),
            modalidad.as_str()
        ));
    }
    if anterior.valor != valor {
        cambios.push(format!("valor {} -> {}", anterior.valor, valor));
    }
    if cambios.is_empty() {
        tx.commit()?;
        return Ok(anterior);
    }

    let ahora = formatear_bd(reloj.ahora());
    tx.execute(
        "UPDATE tarifas
         SET modalidad = ?1, valor = ?2, actualizado_por = ?3, actualizado_en = ?4
         WHERE parqueadero = ?5 AND tipo_vehiculo = ?6",
        params![
            modalidad.as_str(),
            valor,
            actor.id,
            ahora,

            parqueadero.as_str(),
            tipo_vehiculo.as_str()
        ],
    )?;
    registrar_log(
        &tx,
        &actor,
        &ahora,
        AccionLog::ParametroModificado,
        format!(
            "Parámetro Parqueadero {} / {}: {}.",
            parqueadero.as_str(),
            tipo_vehiculo.as_str(),
            cambios.join("; ")
        ),
    )?;
    let actualizado =
        obtener_parametro(&tx, parqueadero, tipo_vehiculo)?.ok_or_else(AppError::interno)?;
    tx.commit()?;
    Ok(actualizado)
}
