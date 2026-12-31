use crate::actor::{cargar_actor, requerir_admin};
use crate::audit::{listar_log, registrar_log, AccionLog};
use crate::error::AppError;
use crate::models::LogDto;
use crate::tiempo::{formatear_bd, Reloj};
use rusqlite::{Connection, TransactionBehavior};

/// RF-10: consulta del log completo. Solo administrador, solo lectura.
/// La propia consulta queda registrada como acción CONSULTA_LOG.
pub fn consultar_log(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
) -> Result<Vec<LogDto>, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    requerir_admin(&actor)?;
    let ahora = formatear_bd(reloj.ahora());
    registrar_log(
        &tx,
        &actor,
        &ahora,
        AccionLog::ConsultaLog,
        "Consulta del listado completo del log de auditoría.",
    )?;
    let logs = listar_log(&tx)?;
    tx.commit()?;
    Ok(logs)
}

/// Vista 06 Logs: cualquier actor activo puede consultar el historial completo.
/// La consulta también queda registrada como CONSULTA_LOG.
pub fn listar_logs(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
) -> Result<Vec<LogDto>, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    let ahora = formatear_bd(reloj.ahora());
    registrar_log(
        &tx,
        &actor,
        &ahora,
        AccionLog::ConsultaLog,
        "Consulta del listado completo desde la vista Logs.",
    )?;
    let logs = listar_log(&tx)?;
    tx.commit()?;
    Ok(logs)
}
