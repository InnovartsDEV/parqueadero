use crate::error::AppError;
use crate::models::{Actor, LogDto};
use rusqlite::Connection;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccionLog {
    IngresoRegistrado,
    AlertaIngresoAbierto,
    TiqueteIngresoImpreso,
    SeleccionIngresoACerrar,
    ConfirmacionPago,
    PagoNoRecibido,
    SalidaRegistrada,
    TiqueteSalidaImpreso,
    UsuarioCreado,
    UsuarioEditado,
    UsuarioInactivo,
    UsuarioReactivado,
    ParametroModificado,
    ConsultaLog,
    ReporteGenerado,
    ReporteExportado,
}

impl AccionLog {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::IngresoRegistrado => "INGRESO_REGISTRADO",
            Self::AlertaIngresoAbierto => "ALERTA_INGRESO_ABIERTO",
            Self::TiqueteIngresoImpreso => "TIQUETE_INGRESO_IMPRESO",
            Self::SeleccionIngresoACerrar => "SELECCION_INGRESO_A_CERRAR",
            Self::ConfirmacionPago => "CONFIRMACION_PAGO",
            Self::PagoNoRecibido => "PAGO_NO_RECIBIDO",
            Self::SalidaRegistrada => "SALIDA_REGISTRADA",
            Self::TiqueteSalidaImpreso => "TIQUETE_SALIDA_IMPRESO",
            Self::UsuarioCreado => "USUARIO_CREADO",
            Self::UsuarioEditado => "USUARIO_EDITADO",
            Self::UsuarioInactivo => "USUARIO_INACTIVADO",
            Self::UsuarioReactivado => "USUARIO_REACTIVADO",
            Self::ParametroModificado => "PARAMETRO_MODIFICADO",
            Self::ConsultaLog => "CONSULTA_LOG",
            Self::ReporteGenerado => "REPORTE_GENERADO",
            Self::ReporteExportado => "REPORTE_EXPORTADO",
        }
    }
}

/// Inserta un evento de auditoría con la foto del usuario (correo y cédula).
pub fn registrar_log(
    conn: &Connection,
    actor: &Actor,
    fecha_hora_bd: &str,
    accion: AccionLog,
    detalle: impl AsRef<str>,
) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO log_auditoria
           (id, usuario_id, usuario_email, usuario_cedula, fecha_hora, accion, detalle)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![
            crate::ids::nuevo_id(),
            actor.id,
            actor.email,
            actor.cedula,
            fecha_hora_bd,
            accion.as_str(),
            detalle.as_ref()
        ],
    )?;
    Ok(())
}

/// Devuelve el listado completo del log, del más reciente al más antiguo.
pub fn listar_log(conn: &Connection) -> Result<Vec<LogDto>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, usuario_id, usuario_email, usuario_cedula, fecha_hora, accion, detalle
         FROM log_auditoria
         ORDER BY fecha_hora DESC, id DESC",
    )?;
    let filas = stmt.query_map([], |fila| {
        Ok(LogDto {
            id: fila.get(0)?,
            usuario_id: fila.get(1)?,
            usuario_email: fila.get(2)?,
            usuario_cedula: fila.get(3)?,
            fecha_hora: fila.get(4)?,
            accion: fila.get(5)?,
            detalle: fila.get(6)?,
        })
    })?;
    let mut logs = Vec::new();
    for fila in filas {
        logs.push(fila?);
    }
    Ok(logs)
}
