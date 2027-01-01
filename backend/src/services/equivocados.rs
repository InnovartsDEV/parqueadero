use crate::actor::cargar_actor;
use crate::audit::{registrar_log, AccionLog};
use crate::error::AppError;
use crate::ids::nuevo_id;
use crate::models::{CorregirIngresoInput, MarcarEquivocadoInput};
use crate::tiempo::{formatear_bd, Reloj};
use crate::validation::{
    identidad_vehiculo, parse_parqueadero, parse_tipo_vehiculo, validar_placa,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

fn validar_motivo(valor: &str) -> Result<String, AppError> {
    let motivo = valor.trim();
    let longitud = motivo.chars().count();
    if !(3..=200).contains(&longitud) {
        return Err(AppError::campo(
            "MOTIVO_INVALIDO",
            "Indique el motivo del error (entre 3 y 200 caracteres).",
            "motivo",
        ));
    }
    Ok(motivo.to_string())
}

/// Marca una entrada como equivocada. No se borra: queda auditada y excluida
/// de patio, opciones de salida, historial y recaudo.
pub fn marcar_ingreso_equivocado(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    ingreso_id: &str,
    input: MarcarEquivocadoInput,
) -> Result<(), AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    let motivo = validar_motivo(&input.motivo)?;

    let fila = tx
        .query_row(
            "SELECT i.codigo, i.placa, i.parqueadero,
                    EXISTS(SELECT 1 FROM movimientos_equivocados me WHERE me.ingreso_id = i.id),
                    EXISTS(
                      SELECT 1 FROM salidas s
                      WHERE s.ingreso_id = i.id
                        AND NOT EXISTS(
                          SELECT 1 FROM movimientos_equivocados ms WHERE ms.salida_id = s.id
                        )
                    )
             FROM ingresos i WHERE i.id = ?1",
            [ingreso_id],
            |fila| {
                Ok((
                    fila.get::<_, String>(0)?,
                    fila.get::<_, Option<String>>(1)?,
                    fila.get::<_, String>(2)?,
                    fila.get::<_, i64>(3)? != 0,
                    fila.get::<_, i64>(4)? != 0,
                ))
            },
        )
        .optional()?;

    let Some((codigo, placa, parqueadero, ya_equivocado, tiene_salida_activa)) = fila else {
        return Err(AppError::nuevo(
            "INGRESO_NO_ENCONTRADO",
            "El ingreso seleccionado no existe.",
        ));
    };
    if ya_equivocado {
        return Err(AppError::nuevo(
            "INGRESO_YA_EQUIVOCADO",
            "El ingreso ya fue marcado como equivocado.",
        ));
    }
    if tiene_salida_activa {
        return Err(AppError::nuevo(
            "INGRESO_CON_SALIDA",
            "El ingreso ya tiene una salida activa; marca primero la salida como equivocada.",
        ));
    }

    let ahora = formatear_bd(reloj.ahora());
    tx.execute(
        "INSERT INTO movimientos_equivocados
           (id, ingreso_id, salida_id, motivo, marcado_por, marcado_en)
         VALUES (?1, ?2, NULL, ?3, ?4, ?5)",
        params![nuevo_id(), ingreso_id, motivo, actor.id, ahora],
    )?;
    registrar_log(
        &tx,
        &actor,
        &ahora,
        AccionLog::IngresoMarcadoEquivocado,
        format!(
            "Ingreso {codigo} marcado como equivocado: {}, parqueadero {parqueadero}, motivo: {motivo}.",
            identidad_vehiculo(placa.as_deref(), &codigo)
        ),
    )?;
    tx.commit()?;
    Ok(())
}

/// Corrige placa, tipo de vehículo o parqueadero de una entrada abierta.
/// El ingreso conserva su id, código, hora y tiquete; solo cambian los datos
/// corregidos y queda registrado en el log de auditoría.
pub fn corregir_ingreso(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    ingreso_id: &str,
    input: CorregirIngresoInput,
) -> Result<(), AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    let motivo = match input
        .motivo
        .as_deref()
        .map(str::trim)
        .filter(|texto| !texto.is_empty())
    {
        Some(texto) => validar_motivo(texto)?,
        None => "Corrección de ingreso".to_string(),
    };

    let fila = tx
        .query_row(
            "SELECT i.codigo, i.placa, i.tipo_vehiculo, i.parqueadero,
                    EXISTS(SELECT 1 FROM movimientos_equivocados me WHERE me.ingreso_id = i.id),
                    EXISTS(SELECT 1 FROM salidas s WHERE s.ingreso_id = i.id)
             FROM ingresos i WHERE i.id = ?1",
            [ingreso_id],
            |fila| {
                Ok((
                    fila.get::<_, String>(0)?,
                    fila.get::<_, Option<String>>(1)?,
                    fila.get::<_, String>(2)?,
                    fila.get::<_, String>(3)?,
                    fila.get::<_, i64>(4)? != 0,
                    fila.get::<_, i64>(5)? != 0,
                ))
            },
        )
        .optional()?;

    let Some((codigo, placa_actual, tipo_actual, parque_actual, ya_equivocado, tiene_salida)) =
        fila
    else {
        return Err(AppError::nuevo(
            "INGRESO_NO_ENCONTRADO",
            "El ingreso seleccionado no existe.",
        ));
    };
    if ya_equivocado {
        return Err(AppError::nuevo(
            "INGRESO_YA_EQUIVOCADO",
            "El ingreso ya fue marcado como equivocado.",
        ));
    }
    if tiene_salida {
        return Err(AppError::nuevo(
            "INGRESO_CON_SALIDA",
            "El ingreso ya tiene una salida registrada; no se puede corregir.",
        ));
    }

    let nueva_placa = match input.placa.as_deref() {
        Some(valor) if valor.trim().is_empty() => None,
        Some(valor) => Some(validar_placa(valor)?),
        None => placa_actual.clone(),
    };
    let nuevo_tipo = match input
        .tipo_vehiculo
        .as_deref()
        .map(str::trim)
        .filter(|texto| !texto.is_empty())
    {
        Some(valor) => parse_tipo_vehiculo(valor)?.as_str().to_string(),
        None => tipo_actual.clone(),
    };
    let nuevo_parque = match input
        .parqueadero
        .as_deref()
        .map(str::trim)
        .filter(|texto| !texto.is_empty())
    {
        Some(valor) => parse_parqueadero(valor)?.as_str().to_string(),
        None => parque_actual.clone(),
    };

    if nueva_placa == placa_actual
        && nuevo_tipo == tipo_actual
        && nuevo_parque == parque_actual
    {
        return Err(AppError::nuevo(
            "SIN_CAMBIOS",
            "No hay cambios para guardar en el ingreso.",
        ));
    }

    if nueva_placa != placa_actual {
        if let Some(ref placa_nueva) = nueva_placa {
            let abiertos_misma_placa: i64 = tx.query_row(
                "SELECT COUNT(*)
                 FROM ingresos i LEFT JOIN salidas s ON s.ingreso_id = i.id
                 WHERE i.placa = ?1 AND i.id <> ?2 AND s.id IS NULL
                   AND NOT EXISTS (
                     SELECT 1 FROM movimientos_equivocados me WHERE me.ingreso_id = i.id
                   )",
                params![placa_nueva, ingreso_id],
                |fila| fila.get(0),
            )?;
            if abiertos_misma_placa > 0 {
                return Err(AppError::campo(
                    "PLACA_YA_EN_PATIO",
                    "La placa ya tiene un ingreso abierto en patio.",
                    "placa",
                ));
            }
        }
    }

    tx.execute(
        "UPDATE ingresos
         SET placa = ?1, tipo_vehiculo = ?2, parqueadero = ?3
         WHERE id = ?4",
        params![nueva_placa, nuevo_tipo, nuevo_parque, ingreso_id],
    )?;

    let ahora = formatear_bd(reloj.ahora());
    registrar_log(
        &tx,
        &actor,
        &ahora,
        AccionLog::IngresoCorregido,
        format!(
            "Ingreso {codigo} corregido: placa {} -> {}, tipo {tipo_actual} -> {nuevo_tipo}, parqueadero {parque_actual} -> {nuevo_parque}, motivo: {motivo}.",
            placa_actual.as_deref().unwrap_or("(sin placa)"),
            nueva_placa.as_deref().unwrap_or("(sin placa)")
        ),
    )?;
    tx.commit()?;
    Ok(())
}

/// Marca una salida como equivocada. No se borra: queda auditada y excluida
/// de historial, reportes y recaudo.
pub fn marcar_salida_equivocada(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    salida_id: &str,
    input: MarcarEquivocadoInput,
) -> Result<(), AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    let motivo = validar_motivo(&input.motivo)?;

    let fila = tx
        .query_row(
            "SELECT s.codigo, i.codigo, i.placa, i.parqueadero,
                    EXISTS(SELECT 1 FROM movimientos_equivocados me WHERE me.salida_id = s.id)
             FROM salidas s
             JOIN ingresos i ON i.id = s.ingreso_id
             WHERE s.id = ?1",
            [salida_id],
            |fila| {
                Ok((
                    fila.get::<_, String>(0)?,
                    fila.get::<_, String>(1)?,
                    fila.get::<_, Option<String>>(2)?,
                    fila.get::<_, String>(3)?,
                    fila.get::<_, i64>(4)? != 0,
                ))
            },
        )
        .optional()?;

    let Some((codigo, codigo_ingreso, placa, parqueadero, ya_equivocada)) = fila else {
        return Err(AppError::nuevo(
            "SALIDA_NO_ENCONTRADA",
            "La salida seleccionada no existe.",
        ));
    };
    if ya_equivocada {
        return Err(AppError::nuevo(
            "SALIDA_YA_EQUIVOCADA",
            "La salida ya fue marcada como equivocada.",
        ));
    }

    let ahora = formatear_bd(reloj.ahora());
    tx.execute(
        "INSERT INTO movimientos_equivocados
           (id, ingreso_id, salida_id, motivo, marcado_por, marcado_en)
         VALUES (?1, NULL, ?2, ?3, ?4, ?5)",
        params![nuevo_id(), salida_id, motivo, actor.id, ahora],
    )?;
    registrar_log(
        &tx,
        &actor,
        &ahora,
        AccionLog::SalidaMarcadaEquivocada,
        format!(
            "Salida {codigo} marcada como equivocada: {}, ingreso {codigo_ingreso}, parqueadero {parqueadero}, motivo: {motivo}.",
            identidad_vehiculo(placa.as_deref(), &codigo_ingreso)
        ),
    )?;
    tx.commit()?;
    Ok(())
}
