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
    IngresoMarcadoEquivocado,
    SalidaMarcadaEquivocada,
    IngresoCorregido,
    TiqueteIngresoReimpreso,
    TiqueteSalidaReimpreso,
    QrTextoModificado,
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
            Self::IngresoMarcadoEquivocado => "INGRESO_MARCADO_EQUIVOCADO",
            Self::SalidaMarcadaEquivocada => "SALIDA_MARCADA_EQUIVOCADA",
            Self::IngresoCorregido => "INGRESO_CORREGIDO",
            Self::TiqueteIngresoReimpreso => "TIQUETE_INGRESO_REIMPRESO",
            Self::TiqueteSalidaReimpreso => "TIQUETE_SALIDA_REIMPRESO",
            Self::QrTextoModificado => "QR_TEXTO_MODIFICADO",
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

fn ubicacion_log(accion: &str, detalle: &str) -> String {
    let base = match accion {
        "INGRESO_REGISTRADO"
        | "ALERTA_INGRESO_ABIERTO"
        | "TIQUETE_INGRESO_IMPRESO"
        | "INGRESO_MARCADO_EQUIVOCADO"
        | "INGRESO_CORREGIDO"
        | "TIQUETE_INGRESO_REIMPRESO" => "Entrada",
        "SELECCION_INGRESO_A_CERRAR"
        | "CONFIRMACION_PAGO"
        | "PAGO_NO_RECIBIDO"
        | "SALIDA_REGISTRADA"
        | "TIQUETE_SALIDA_IMPRESO"
        | "SALIDA_MARCADA_EQUIVOCADA"
        | "TIQUETE_SALIDA_REIMPRESO" => "Salida",
        "USUARIO_CREADO" => "Registro de operador",
        "USUARIO_EDITADO" | "USUARIO_INACTIVADO" | "USUARIO_REACTIVADO" => "Usuarios",
        "PARAMETRO_MODIFICADO" | "QR_TEXTO_MODIFICADO" => "Tarifas",
        "CONSULTA_LOG" => "Logs",
        "REPORTE_GENERADO" | "REPORTE_EXPORTADO" => "Reportes",
        _ => "Sistema",
    };
    let texto = detalle.to_lowercase();
    let parque = if texto.contains("parqueadero a") || texto.contains("parqueadero=a") {
        Some("Parqueadero A")
    } else if texto.contains("parqueadero b") || texto.contains("parqueadero=b") {
        Some("Parqueadero B")
    } else {
        None
    };
    match parque {
        Some(parque) => format!("{base} · {parque}"),
        None => base.to_string(),
    }
}

/// Devuelve el listado completo del log, del más reciente al más antiguo.
pub fn listar_log(conn: &Connection) -> Result<Vec<LogDto>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT l.id, l.usuario_id, COALESCE(u.nombre_completo, ''),
                COALESCE(u.tipo_documento, ''), l.usuario_email, l.usuario_cedula,
                l.fecha_hora, l.accion, l.detalle
         FROM log_auditoria l
         LEFT JOIN usuarios u ON u.id = l.usuario_id
         ORDER BY l.fecha_hora DESC, l.id DESC",
    )?;
    let filas = stmt.query_map([], |fila| {
        let accion: String = fila.get(7)?;
        let detalle: String = fila.get(8)?;
        let ubicacion = ubicacion_log(&accion, &detalle);
        Ok(LogDto {
            id: fila.get(0)?,
            usuario_id: fila.get(1)?,
            usuario_nombre: fila.get(2)?,
            usuario_tipo_documento: fila.get(3)?,
            usuario_email: fila.get(4)?,
            usuario_cedula: fila.get(5)?,
            fecha_hora: fila.get(6)?,
            accion,
            ubicacion,
            detalle,
        })
    })?;
    let mut logs = Vec::new();
    for fila in filas {
        logs.push(fila?);
    }
    Ok(logs)
}
