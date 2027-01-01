use crate::actor::cargar_actor;
use crate::audit::{registrar_log, AccionLog};
use crate::error::AppError;
use crate::models::{
    ArchivoExportadoDto, FiltroAplicadoDto, FiltroReporteInput, Modalidad, Parqueadero,
    ReporteRecaudoDto, ReporteVehiculosDto, SalidaRecaudoDto, TipoPago, TipoVehiculo,
    VehiculoReporteDto,
};
use crate::tiempo::{formatear_duracion, formatear_pesos, Reloj};
use crate::validation::{parse_parqueadero, parse_tipo_vehiculo};
use chrono::NaiveDate;
use rusqlite::{params, Connection, TransactionBehavior};

const MIME_CSV: &str = "text/csv; charset=utf-8";

#[derive(Debug, Clone)]
struct FiltrosResueltos {
    desde: Option<String>,
    hasta: Option<String>,
    desde_limite: Option<String>,
    hasta_limite: Option<String>,
    parqueadero: Option<Parqueadero>,
    tipo_vehiculo: Option<TipoVehiculo>,
}

impl FiltrosResueltos {
    fn a_dto(&self) -> FiltroAplicadoDto {
        FiltroAplicadoDto {
            desde: self.desde.clone(),
            hasta: self.hasta.clone(),
            parqueadero: self.parqueadero,
            tipo_vehiculo: self.tipo_vehiculo,
        }
    }

    fn resumen(&self) -> String {
        format!(
            "desde={}, hasta={}, parqueadero={}, tipo_vehiculo={}",
            self.desde.as_deref().unwrap_or("todos"),
            self.hasta.as_deref().unwrap_or("todos"),
            self.parqueadero.map(|p| p.as_str()).unwrap_or("todos"),
            self.tipo_vehiculo.map(|t| t.as_str()).unwrap_or("todos")
        )
    }
}

fn opcion_limpia(valor: &Option<String>) -> Option<&str> {
    valor.as_deref().map(str::trim).filter(|texto| !texto.is_empty())
}

fn parsear_fecha(texto: &str, campo: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(texto, "%Y-%m-%d").map_err(|_| {
        AppError::campo(
            "FECHA_INVALIDA",
            "Ingrese una fecha válida con formato AAAA-MM-DD.",
            campo,
        )
    })
}

fn resolver_filtros(input: &FiltroReporteInput) -> Result<FiltrosResueltos, AppError> {
    let desde = match opcion_limpia(&input.desde) {
        Some(texto) => Some(parsear_fecha(texto, "desde")?),
        None => None,
    };
    let hasta = match opcion_limpia(&input.hasta) {
        Some(texto) => Some(parsear_fecha(texto, "hasta")?),
        None => None,
    };
    if let (Some(desde), Some(hasta)) = (desde, hasta) {
        if desde > hasta {
            return Err(AppError::nuevo(
                "RANGO_FECHAS_INVALIDO",
                "La fecha 'desde' no puede ser posterior a la fecha 'hasta'.",
            ));
        }
    }
    let parqueadero = match opcion_limpia(&input.parqueadero) {
        Some(texto) => Some(parse_parqueadero(texto)?),
        None => None,
    };
    let tipo_vehiculo = match opcion_limpia(&input.tipo_vehiculo) {
        Some(texto) => Some(parse_tipo_vehiculo(texto)?),
        None => None,
    };
    Ok(FiltrosResueltos {
        desde: desde.map(|fecha| fecha.format("%Y-%m-%d").to_string()),
        hasta: hasta.map(|fecha| fecha.format("%Y-%m-%d").to_string()),
        desde_limite: desde.map(|fecha| format!("{} 00:00:00", fecha.format("%Y-%m-%d"))),
        hasta_limite: hasta.map(|fecha| format!("{} 23:59:59", fecha.format("%Y-%m-%d"))),
        parqueadero,
        tipo_vehiculo,
    })
}

fn parse_parque_bd(texto: &str) -> Result<Parqueadero, AppError> {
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

fn parse_tipo_pago_bd(texto: &str) -> Result<TipoPago, AppError> {
    match texto {
        "EFECTIVO" => Ok(TipoPago::Efectivo),
        "TRANSFERENCIA" => Ok(TipoPago::Transferencia),
        "DATAFONO" => Ok(TipoPago::Datafono),
        _ => Err(AppError::interno()),
    }
}

fn construir_reporte_recaudo(
    conn: &Connection,
    filtros: &FiltrosResueltos,
) -> Result<ReporteRecaudoDto, AppError> {
    let mut stmt = conn.prepare(
        "SELECT s.id, s.codigo, i.codigo, s.salida_en, i.ingreso_en, s.segundos_permanencia,
                i.placa, i.tipo_vehiculo, i.parqueadero, s.modalidad,
                s.horas_cobradas, s.valor_tarifa, s.total, s.tipo_pago,
                COALESCE(u.email, ''), u.cedula, u.nombre_completo,
                ui.nombre_completo, ui.cedula,
                s.factura_electronica, s.factura_identificacion, s.factura_correo
         FROM salidas s
         JOIN ingresos i ON i.id = s.ingreso_id
         JOIN usuarios u ON u.id = s.registrado_por
         JOIN usuarios ui ON ui.id = i.registrado_por
         WHERE (?1 IS NULL OR s.salida_en >= ?1)
           AND (?2 IS NULL OR s.salida_en <= ?2)
           AND (?3 IS NULL OR i.parqueadero = ?3)
           AND (?4 IS NULL OR i.tipo_vehiculo = ?4)
           AND NOT EXISTS (
             SELECT 1 FROM movimientos_equivocados me WHERE me.salida_id = s.id
           )
           AND NOT EXISTS (
             SELECT 1 FROM movimientos_equivocados me WHERE me.ingreso_id = i.id
           )
         ORDER BY s.salida_en, s.id",
    )?;
    let filas = stmt.query_map(
        params![
            filtros.desde_limite.as_deref(),
            filtros.hasta_limite.as_deref(),
            filtros.parqueadero.map(|p| p.as_str()),
            filtros.tipo_vehiculo.map(|t| t.as_str()),
        ],
        |fila| {
            Ok((
                fila.get::<_, String>(0)?,
                fila.get::<_, String>(1)?,
                fila.get::<_, String>(2)?,
                fila.get::<_, String>(3)?,
                fila.get::<_, String>(4)?,
                fila.get::<_, i64>(5)?,
                fila.get::<_, Option<String>>(6)?,
                fila.get::<_, String>(7)?,
                fila.get::<_, String>(8)?,
                fila.get::<_, String>(9)?,
                fila.get::<_, i64>(10)?,
                fila.get::<_, i64>(11)?,
                fila.get::<_, i64>(12)?,
                fila.get::<_, String>(13)?,
                fila.get::<_, String>(14)?,
                fila.get::<_, String>(15)?,
                fila.get::<_, String>(16)?,
                fila.get::<_, String>(17)?,
                fila.get::<_, String>(18)?,
                fila.get::<_, i64>(19)?,
                fila.get::<_, Option<String>>(20)?,
                fila.get::<_, Option<String>>(21)?,
            ))
        },
    )?;

    let mut salidas = Vec::new();
    let mut total_recaudado: i64 = 0;
    for fila in filas {
        let (
            salida_id,
            codigo_salida,
            codigo_ingreso,
            salida_en,
            ingreso_en,
            segundos_permanencia,
            placa,
            tipo,
            parque,
            modalidad,
            horas_cobradas,
            valor_tarifa,
            total,
            tipo_pago,
            usuario_correo,
            usuario_cedula,
            usuario_nombre,
            usuario_ingreso_nombre,
            usuario_ingreso_cedula,
            factura_electronica,
            factura_identificacion,
            factura_correo,
        ) = fila?;
        if salida_en.len() < 19 {
            return Err(AppError::interno());
        }
        let fecha_salida = salida_en[..10].to_string();
        let hora_salida = salida_en[11..].to_string();
        total_recaudado = total_recaudado
            .checked_add(total)
            .ok_or_else(AppError::interno)?;
        salidas.push(SalidaRecaudoDto {
            salida_id,
            codigo_salida,
            codigo_ingreso,
            fecha_salida,
            hora_salida,
            ingreso_en,
            permanencia_texto: formatear_duracion(segundos_permanencia),
            placa,
            tipo_vehiculo: parse_tipo_bd(&tipo)?,
            parqueadero: parse_parque_bd(&parque)?,
            modalidad: parse_modalidad_bd(&modalidad)?,
            horas_cobradas,
            valor_tarifa,
            total,
            tipo_pago: parse_tipo_pago_bd(&tipo_pago)?,
            factura_electronica: factura_electronica != 0,
            factura_identificacion,
            factura_correo,
            usuario_correo,
            usuario_cedula,
            usuario_nombre,
            usuario_ingreso_nombre,
            usuario_ingreso_cedula,
        });
    }

    Ok(ReporteRecaudoDto {
        filtros: filtros.a_dto(),
        total_recaudado,
        cantidad_salidas: salidas.len() as i64,
        salidas,
    })
}

fn construir_reporte_vehiculos(
    conn: &Connection,
    filtros: &FiltrosResueltos,
) -> Result<ReporteVehiculosDto, AppError> {
    let mut stmt = conn.prepare(
        "SELECT i.id, i.codigo, i.placa, i.tipo_vehiculo, i.parqueadero, i.ingreso_en,
                s.salida_en, s.codigo, s.modalidad, s.horas_cobradas, s.valor_tarifa, s.total,
                COALESCE(ui.email, ''), ui.cedula,
                CASE WHEN us.id IS NULL THEN NULL ELSE COALESCE(us.email, '') END, us.cedula
         FROM ingresos i
         JOIN usuarios ui ON ui.id = i.registrado_por
         LEFT JOIN salidas s ON s.ingreso_id = i.id
         LEFT JOIN usuarios us ON us.id = s.registrado_por
         WHERE (?1 IS NULL OR i.ingreso_en >= ?1)
           AND (?2 IS NULL OR i.ingreso_en <= ?2)
           AND (?3 IS NULL OR i.parqueadero = ?3)
           AND (?4 IS NULL OR i.tipo_vehiculo = ?4)
           AND NOT EXISTS (
             SELECT 1 FROM movimientos_equivocados me WHERE me.ingreso_id = i.id
           )
           AND NOT EXISTS (
             SELECT 1 FROM movimientos_equivocados me WHERE me.salida_id = s.id
           )
         ORDER BY i.ingreso_en, i.id",
    )?;
    let filas = stmt.query_map(
        params![
            filtros.desde_limite.as_deref(),
            filtros.hasta_limite.as_deref(),
            filtros.parqueadero.map(|p| p.as_str()),
            filtros.tipo_vehiculo.map(|t| t.as_str()),
        ],
        |fila| {
            Ok((
                fila.get::<_, String>(0)?,
                fila.get::<_, String>(1)?,
                fila.get::<_, Option<String>>(2)?,
                fila.get::<_, String>(3)?,
                fila.get::<_, String>(4)?,
                fila.get::<_, String>(5)?,
                fila.get::<_, Option<String>>(6)?,
                fila.get::<_, Option<String>>(7)?,
                fila.get::<_, Option<String>>(8)?,
                fila.get::<_, Option<i64>>(9)?,
                fila.get::<_, Option<i64>>(10)?,
                fila.get::<_, Option<i64>>(11)?,
                fila.get::<_, String>(12)?,
                fila.get::<_, String>(13)?,
                fila.get::<_, Option<String>>(14)?,
                fila.get::<_, Option<String>>(15)?,
            ))
        },
    )?;

    let mut vehiculos = Vec::new();
    let mut en_patio = 0_i64;
    let mut finalizados = 0_i64;
    for fila in filas {
        let (
            ingreso_id,
            codigo_ingreso,
            placa,
            tipo,
            parque,
            ingreso_en,
            salida_en,
            codigo_salida,
            modalidad,
            horas_cobradas,
            valor_tarifa,
            total,
            usuario_ingreso_correo,
            usuario_ingreso_cedula,
            usuario_salida_correo,
            usuario_salida_cedula,
        ) = fila?;
        let finalizado = salida_en.is_some();
        if finalizado {
            finalizados += 1;
        } else {
            en_patio += 1;
        }
        vehiculos.push(VehiculoReporteDto {
            ingreso_id,
            codigo_ingreso,
            codigo_salida,
            placa,
            tipo_vehiculo: parse_tipo_bd(&tipo)?,
            parqueadero: parse_parque_bd(&parque)?,
            ingreso_en,
            salida_en,
            estado: if finalizado { "FINALIZADO" } else { "EN_PATIO" }.to_string(),
            modalidad: match modalidad {
                Some(texto) => Some(parse_modalidad_bd(&texto)?),
                None => None,
            },
            horas_cobradas,
            valor_tarifa,
            total,
            usuario_ingreso_correo,
            usuario_ingreso_cedula,
            usuario_salida_correo,
            usuario_salida_cedula,
        });
    }

    Ok(ReporteVehiculosDto {
        filtros: filtros.a_dto(),
        total_vehiculos: vehiculos.len() as i64,
        en_patio,
        finalizados,
        vehiculos,
    })
}

fn csv_a_texto(writer: csv::Writer<Vec<u8>>) -> Result<String, AppError> {
    let bytes = writer.into_inner().map_err(|error| {
        eprintln!("[garita_backend] error generando CSV: {error}");
        AppError::interno()
    })?;
    String::from_utf8(bytes).map_err(|error| {
        eprintln!("[garita_backend] CSV no UTF-8: {error}");
        AppError::interno()
    })
}

fn csv_recaudo(reporte: &ReporteRecaudoDto) -> Result<String, AppError> {
    let mut writer = csv::WriterBuilder::new().from_writer(Vec::new());
    let error = |e: csv::Error| {
        eprintln!("[garita_backend] error escribiendo CSV: {e}");
        AppError::interno()
    };
    writer
        .write_record([
            "salida_id",
            "codigo_salida",
            "codigo_ingreso",
            "fecha_salida",
            "hora_salida",
            "placa",
            "tipo_vehiculo",
            "parqueadero",
            "modalidad",
            "horas_cobradas",
            "valor_tarifa",
            "total",
            "tipo_pago",
            "factura_electronica",
            "factura_identificacion",
            "factura_correo",
            "usuario_correo",
            "usuario_cedula",
        ])
        .map_err(error)?;
    for salida in &reporte.salidas {
        writer
            .write_record([
                salida.salida_id.clone(),
                salida.codigo_salida.clone(),
                salida.codigo_ingreso.clone(),
                salida.fecha_salida.clone(),
                salida.hora_salida.clone(),
                salida.placa.clone().unwrap_or_default(),
                salida.tipo_vehiculo.as_str().to_string(),
                salida.parqueadero.as_str().to_string(),
                salida.modalidad.as_str().to_string(),
                salida.horas_cobradas.to_string(),
                salida.valor_tarifa.to_string(),
                salida.total.to_string(),
                salida.tipo_pago.as_str().to_string(),
                if salida.factura_electronica { "SI" } else { "NO" }.to_string(),
                salida.factura_identificacion.clone().unwrap_or_default(),
                salida.factura_correo.clone().unwrap_or_default(),
                salida.usuario_correo.clone(),
                salida.usuario_cedula.clone(),
            ])
            .map_err(error)?;
    }
    csv_a_texto(writer)
}

fn csv_vehiculos(reporte: &ReporteVehiculosDto) -> Result<String, AppError> {
    let mut writer = csv::WriterBuilder::new().from_writer(Vec::new());
    let error = |e: csv::Error| {
        eprintln!("[garita_backend] error escribiendo CSV: {e}");
        AppError::interno()
    };
    writer
        .write_record([
            "ingreso_id",
            "codigo_ingreso",
            "placa",
            "tipo_vehiculo",
            "parqueadero",
            "fecha_ingreso",
            "hora_ingreso",
            "fecha_salida",
            "hora_salida",
            "codigo_salida",
            "estado",
            "modalidad",
            "horas_cobradas",
            "valor_tarifa",
            "total",
            "usuario_ingreso_correo",
            "usuario_ingreso_cedula",
            "usuario_salida_correo",
            "usuario_salida_cedula",
        ])
        .map_err(error)?;
    for vehiculo in &reporte.vehiculos {
        let (fecha_salida, hora_salida) = match &vehiculo.salida_en {
            Some(salida) if salida.len() >= 19 => {
                (salida[..10].to_string(), salida[11..].to_string())
            }
            _ => (String::new(), String::new()),
        };
        writer
            .write_record([
                vehiculo.ingreso_id.clone(),
                vehiculo.codigo_ingreso.clone(),
                vehiculo.placa.clone().unwrap_or_default(),
                vehiculo.tipo_vehiculo.as_str().to_string(),
                vehiculo.parqueadero.as_str().to_string(),
                vehiculo.ingreso_en[..10].to_string(),
                vehiculo.ingreso_en[11..].to_string(),
                fecha_salida,
                hora_salida,
                vehiculo.codigo_salida.clone().unwrap_or_default(),
                vehiculo.estado.clone(),
                vehiculo
                    .modalidad
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default(),
                vehiculo
                    .horas_cobradas
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
                vehiculo
                    .valor_tarifa
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
                vehiculo.total.map(|v| v.to_string()).unwrap_or_default(),
                vehiculo.usuario_ingreso_correo.clone(),
                vehiculo.usuario_ingreso_cedula.clone(),
                vehiculo.usuario_salida_correo.clone().unwrap_or_default(),
                vehiculo.usuario_salida_cedula.clone().unwrap_or_default(),
            ])
            .map_err(error)?;
    }
    csv_a_texto(writer)
}

fn nombre_archivo(tipo: &str, ahora: chrono::NaiveDateTime) -> String {
    format!("reporte_{tipo}_{}.csv", ahora.format("%Y%m%d_%H%M%S"))
}

/// RF-11: generar reporte de recaudo (solo salidas con pago confirmado).
pub fn generar_reporte_recaudo(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    filtros_input: FiltroReporteInput,
) -> Result<ReporteRecaudoDto, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    let filtros = resolver_filtros(&filtros_input)?;
    let reporte = construir_reporte_recaudo(&tx, &filtros)?;
    let ahora = reloj.ahora();
    registrar_log(
        &tx,
        &actor,
        &crate::tiempo::formatear_bd(ahora),
        AccionLog::ReporteGenerado,
        format!(
            "Reporte de recaudo generado: {} salida(s), total {}; filtros: {}.",
            reporte.cantidad_salidas,
            formatear_pesos(reporte.total_recaudado),
            filtros.resumen()
        ),
    )?;
    tx.commit()?;
    Ok(reporte)
}

/// RF-11: generar reporte de vehículos (incluye los que siguen en patio).
pub fn generar_reporte_vehiculos(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    filtros_input: FiltroReporteInput,
) -> Result<ReporteVehiculosDto, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    let filtros = resolver_filtros(&filtros_input)?;
    let reporte = construir_reporte_vehiculos(&tx, &filtros)?;
    let ahora = reloj.ahora();
    registrar_log(
        &tx,
        &actor,
        &crate::tiempo::formatear_bd(ahora),
        AccionLog::ReporteGenerado,
        format!(
            "Reporte de vehículos generado: {} ingreso(s), {} en patio, {} finalizado(s); filtros: {}.",
            reporte.total_vehiculos,
            reporte.en_patio,
            reporte.finalizados,
            filtros.resumen()
        ),
    )?;
    tx.commit()?;
    Ok(reporte)
}

/// RF-11: exportar reporte de recaudo a CSV. Registra generación y exportación.
pub fn exportar_reporte_recaudo(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    filtros_input: FiltroReporteInput,
) -> Result<ArchivoExportadoDto, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    let filtros = resolver_filtros(&filtros_input)?;
    let reporte = construir_reporte_recaudo(&tx, &filtros)?;
    let contenido = csv_recaudo(&reporte)?;
    let ahora = reloj.ahora();
    let ahora_bd = crate::tiempo::formatear_bd(ahora);
    let archivo = nombre_archivo("recaudo", ahora);
    registrar_log(
        &tx,
        &actor,
        &ahora_bd,
        AccionLog::ReporteGenerado,
        format!(
            "Reporte de recaudo generado para exportar: {} salida(s), total {}; filtros: {}.",
            reporte.cantidad_salidas,
            formatear_pesos(reporte.total_recaudado),
            filtros.resumen()
        ),
    )?;
    registrar_log(
        &tx,
        &actor,
        &ahora_bd,
        AccionLog::ReporteExportado,
        format!(
            "Reporte de recaudo exportado como {archivo}: {} registro(s).",
            reporte.cantidad_salidas
        ),
    )?;
    tx.commit()?;
    Ok(ArchivoExportadoDto {
        nombre_archivo: archivo,
        contenido,
        mime: MIME_CSV.to_string(),
        total_registros: reporte.cantidad_salidas,
    })
}

/// RF-11: exportar reporte de vehículos a CSV. Registra generación y exportación.
pub fn exportar_reporte_vehiculos(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    filtros_input: FiltroReporteInput,
) -> Result<ArchivoExportadoDto, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    let filtros = resolver_filtros(&filtros_input)?;
    let reporte = construir_reporte_vehiculos(&tx, &filtros)?;
    let contenido = csv_vehiculos(&reporte)?;
    let ahora = reloj.ahora();
    let ahora_bd = crate::tiempo::formatear_bd(ahora);
    let archivo = nombre_archivo("vehiculos", ahora);
    registrar_log(
        &tx,
        &actor,
        &ahora_bd,
        AccionLog::ReporteGenerado,
        format!(
            "Reporte de vehículos generado para exportar: {} ingreso(s), {} en patio, {} finalizado(s); filtros: {}.",
            reporte.total_vehiculos,
            reporte.en_patio,
            reporte.finalizados,
            filtros.resumen()
        ),
    )?;
    registrar_log(
        &tx,
        &actor,
        &ahora_bd,
        AccionLog::ReporteExportado,
        format!(
            "Reporte de vehículos exportado como {archivo}: {} registro(s).",
            reporte.total_vehiculos
        ),
    )?;
    tx.commit()?;
    Ok(ArchivoExportadoDto {
        nombre_archivo: archivo,
        contenido,
        mime: MIME_CSV.to_string(),
        total_registros: reporte.total_vehiculos,
    })
}
