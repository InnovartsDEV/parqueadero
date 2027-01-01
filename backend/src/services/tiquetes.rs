use crate::actor::cargar_actor;
use crate::audit::{registrar_log, AccionLog};
use crate::error::AppError;
use crate::models::{
    Actor, EstadoTiquete, Modalidad, Parqueadero, Perfil, TipoPago, TipoTiquete, TipoVehiculo,
    TiqueteDto, UsuarioRef,
};
use crate::tiempo::{formatear_bd, formatear_pesos, formatear_tiquete, Reloj};
use crate::validation::identidad_vehiculo;
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

fn parse_perfil_bd(texto: &str) -> Result<Perfil, AppError> {
    match texto {
        "ADMINISTRADOR" => Ok(Perfil::Administrador),
        "OPERADOR" => Ok(Perfil::Operador),
        _ => Err(AppError::interno()),
    }
}

fn parse_tipo_tiquete_bd(texto: &str) -> Result<TipoTiquete, AppError> {
    match texto {
        "INGRESO" => Ok(TipoTiquete::Ingreso),
        "SALIDA" => Ok(TipoTiquete::Salida),
        _ => Err(AppError::interno()),
    }
}

fn parse_estado_bd(texto: &str) -> Result<EstadoTiquete, AppError> {
    match texto {
        "PENDIENTE" => Ok(EstadoTiquete::Pendiente),
        "IMPRESO" => Ok(EstadoTiquete::Impreso),
        _ => Err(AppError::interno()),
    }
}

pub(crate) fn obtener_tiquete(
    conn: &Connection,
    tiquete_id: &str,
) -> Result<Option<TiqueteDto>, AppError> {
    let fila = conn
        .query_row(
            "SELECT t.id, t.codigo, t.tipo, t.ingreso_id, t.salida_id, t.contenido, t.estado,
                    t.creado_en, t.impreso_en,
                    u.id, u.tipo_documento, u.nombre_completo, COALESCE(u.email, ''), u.cedula, u.perfil
             FROM tiquetes t
             LEFT JOIN usuarios u ON u.id = t.impreso_por
             WHERE t.id = ?1",
            [tiquete_id],
            |fila| {
                Ok((
                    fila.get::<_, String>(0)?,
                    fila.get::<_, String>(1)?,
                    fila.get::<_, String>(2)?,
                    fila.get::<_, String>(3)?,
                    fila.get::<_, Option<String>>(4)?,
                    fila.get::<_, String>(5)?,
                    fila.get::<_, String>(6)?,
                    fila.get::<_, String>(7)?,
                    fila.get::<_, Option<String>>(8)?,
                    fila.get::<_, Option<String>>(9)?,
                    fila.get::<_, Option<String>>(10)?,
                    fila.get::<_, Option<String>>(11)?,
                    fila.get::<_, Option<String>>(12)?,
                    fila.get::<_, Option<String>>(13)?,
                    fila.get::<_, Option<String>>(14)?,
                ))
            },
        )
        .optional()?;

    let Some((
        id,
        codigo,
        tipo,
        ingreso_id,
        salida_id,
        contenido,
        estado,
        creado_en,
        impreso_en,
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

    let impreso_por = match (uid, tipo_documento, nombre_completo, email, cedula, perfil) {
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

    Ok(Some(TiqueteDto {
        id,
        codigo,
        tipo: parse_tipo_tiquete_bd(&tipo)?,
        ingreso_id,
        salida_id,
        estado: parse_estado_bd(&estado)?,
        contenido,
        creado_en,
        impreso_en,
        impreso_por,
    }))
}

const SEPARADOR: &str = "========================================";

fn etiqueta_documento(tipo: &str) -> &str {
    match tipo {
        "CC" => "Cédula",
        "CE" => "Cédula de extranjería",
        "TI" => "Tarjeta de identidad",
        "PAS" => "Pasaporte",
        "PEP" => "PEP",
        "PPT" => "PPT",
        "DNI" => "DNI",
        "NIT" => "NIT",
        _ => "Documento",
    }
}

fn responsable(actor: &Actor) -> String {
    let documento = format!(
        "{} {}",
        etiqueta_documento(&actor.tipo_documento),
        actor.cedula
    );
    if actor.email.is_empty() {
        format!("{} - {documento}", actor.nombre_completo)
    } else {
        format!("{} - {documento}", actor.email)
    }
}

pub(crate) fn construir_tiquete_ingreso(
    codigo: &str,
    placa: Option<&str>,
    tipo_vehiculo: TipoVehiculo,
    parqueadero: Parqueadero,
    ingreso_en: &str,
    actor: &Actor,
) -> String {
    let identificacion = match placa.filter(|valor| !valor.trim().is_empty()) {
        Some(placa) => format!("Placa: {placa}\n"),
        None => format!("ID: {codigo}\n"),
    };
    format!(
        "{SEPARADOR}\n      Parqueadero de la marina\n      Cl. 30, Cartagena de Indias, Bolívar\n         TIQUETE DE INGRESO\n{SEPARADOR}\n\
Código de ingreso / tiquete: {codigo}\n\
{identificacion}\
Tipo de vehículo: {}\n\
Parqueadero: {}\n\
Fecha y hora de ingreso: {}\n\
Registrado por: {}\n\
{SEPARADOR}\n\
Conserve este tiquete.\n\
No se permite reimprimir.\n",
        tipo_vehiculo.as_str(),
        parqueadero.as_str(),
        formatear_tiquete(ingreso_en),
        responsable(actor)
    )
}

pub(crate) struct DatosTiqueteSalida<'a> {
    pub codigo_ingreso: &'a str,
    pub codigo_salida: &'a str,
    pub placa: Option<&'a str>,
    pub tipo_vehiculo: TipoVehiculo,
    pub parqueadero: Parqueadero,
    pub ingreso_en: &'a str,
    pub salida_en: &'a str,
    pub permanencia_texto: &'a str,
    pub modalidad: Modalidad,
    pub valor_tarifa: i64,
    pub horas_cobradas: i64,
    pub total: i64,
    pub tipo_pago: TipoPago,
    pub factura_electronica: bool,
    pub factura_identificacion: Option<&'a str>,
    pub factura_correo: Option<&'a str>,
    pub actor: &'a Actor,
}

pub(crate) fn construir_tiquete_salida(datos: &DatosTiqueteSalida<'_>) -> String {
    let horas = match (datos.modalidad, datos.total) {
        (Modalidad::TarifaUnica, total) if total > 0 => "Tarifa única".to_string(),
        _ => datos.horas_cobradas.to_string(),
    };
    let valor = match datos.modalidad {
        Modalidad::HoraFraccion => format!("Valor por hora: {}", formatear_pesos(datos.valor_tarifa)),
        Modalidad::TarifaUnica => {
            format!("Valor tarifa única: {}", formatear_pesos(datos.valor_tarifa))
        }
    };
    let identificacion = match datos.placa.filter(|valor| !valor.trim().is_empty()) {
        Some(placa) => format!("Placa: {placa}\n"),
        None => format!("ID: {}\n", datos.codigo_ingreso),
    };
    let factura = if datos.factura_electronica {
        format!(
            "Facturación electrónica: SI\n\
Número de identificación: {}\n\
Correo electrónico: {}\n",
            datos.factura_identificacion.unwrap_or(""),
            datos.factura_correo.unwrap_or("")
        )
    } else {
        String::new()
    };
    format!(
        "{SEPARADOR}\n      Parqueadero de la marina\n      Cl. 30, Cartagena de Indias, Bolívar\n         TIQUETE DE SALIDA\n{SEPARADOR}\n\
Código de ingreso: {codigo_ingreso}\n\
Código de salida / tiquete: {codigo_salida}\n\
{identificacion}\
Tipo de vehículo: {tipo}\n\
Parqueadero: {parque}\n\
Fecha y hora de ingreso: {ingreso}\n\
Fecha y hora de salida: {salida}\n\
Tiempo de permanencia: {permanencia}\n\
Horas cobradas: {horas}\n\
{valor}\n\
Total a pagar: {total}\n\
Tipo de pago: {tipo_pago}\n\
{factura}\
Registrado por: {responsable}\n\
{SEPARADOR}\n\
Pago confirmado. No se permite reimprimir.\n",
        codigo_ingreso = datos.codigo_ingreso,
        codigo_salida = datos.codigo_salida,
        identificacion = identificacion,
        tipo = datos.tipo_vehiculo.as_str(),
        parque = datos.parqueadero.as_str(),
        ingreso = formatear_tiquete(datos.ingreso_en),
        salida = formatear_tiquete(datos.salida_en),
        permanencia = datos.permanencia_texto,
        horas = horas,
        valor = valor,
        total = formatear_pesos(datos.total),
        tipo_pago = datos.tipo_pago.as_str(),
        factura = factura,
        responsable = responsable(datos.actor),
    )
}

/// RF-06 / RF-09: confirma la impresión de un tiquete. Solo se puede una vez.
/// El frontend imprime el `contenido` y luego llama a esta función.
pub fn marcar_tiquete_impreso(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    tiquete_id: &str,
) -> Result<TiqueteDto, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    let tiquete = obtener_tiquete(&tx, tiquete_id)?.ok_or_else(|| {
        AppError::nuevo("TIQUETE_NO_ENCONTRADO", "El tiquete solicitado no existe.")
    })?;
    if tiquete.estado == EstadoTiquete::Impreso {
        return Err(AppError::nuevo(
            "TIQUETE_YA_IMPRESO",
            "El tiquete ya fue impreso; no se permite reimprimir.",
        ));
    }

    let ahora = formatear_bd(reloj.ahora());
    tx.execute(
        "UPDATE tiquetes
         SET estado = 'IMPRESO', impreso_en = ?1, impreso_por = ?2
         WHERE id = ?3 AND estado = 'PENDIENTE'",
        params![ahora, actor.id, tiquete_id],
    )?;

    let (placa, codigo_ingreso): (Option<String>, String) = tx.query_row(
        "SELECT i.placa, i.codigo
         FROM tiquetes t JOIN ingresos i ON i.id = t.ingreso_id
         WHERE t.id = ?1",
        [tiquete_id],
        |fila| Ok((fila.get(0)?, fila.get(1)?)),
    )?;
    let (accion, nombre) = match tiquete.tipo {
        TipoTiquete::Ingreso => (AccionLog::TiqueteIngresoImpreso, "ingreso"),
        TipoTiquete::Salida => (AccionLog::TiqueteSalidaImpreso, "salida"),
    };
    registrar_log(
        &tx,
        &actor,
        &ahora,
        accion,
        format!(
            "Tiquete de {nombre} {} impreso (ingreso {codigo_ingreso}, {}).",
            tiquete.codigo,
            identidad_vehiculo(placa.as_deref(), &codigo_ingreso)
        ),
    )?;
    let actualizado = obtener_tiquete(&tx, tiquete_id)?.ok_or_else(AppError::interno)?;
    tx.commit()?;
    Ok(actualizado)
}

/// Registra en el log la reimpresión de un tiquete ya impreso.
pub fn registrar_reimpresion_tiquete(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    tiquete_id: &str,
) -> Result<(), AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    let tiquete = obtener_tiquete(&tx, tiquete_id)?.ok_or_else(|| {
        AppError::nuevo("TIQUETE_NO_ENCONTRADO", "El tiquete solicitado no existe.")
    })?;
    if tiquete.estado != EstadoTiquete::Impreso {
        return Err(AppError::nuevo(
            "TIQUETE_NO_IMPRESO",
            "El tiquete aún no ha sido impreso.",
        ));
    }
    let (placa, codigo_ingreso): (Option<String>, String) = tx.query_row(
        "SELECT i.placa, i.codigo
         FROM tiquetes t JOIN ingresos i ON i.id = t.ingreso_id
         WHERE t.id = ?1",
        [tiquete_id],
        |fila| Ok((fila.get(0)?, fila.get(1)?)),
    )?;
    let (accion, nombre) = match tiquete.tipo {
        TipoTiquete::Ingreso => (AccionLog::TiqueteIngresoReimpreso, "ingreso"),
        TipoTiquete::Salida => (AccionLog::TiqueteSalidaReimpreso, "salida"),
    };
    let ahora = formatear_bd(reloj.ahora());
    registrar_log(
        &tx,
        &actor,
        &ahora,
        accion,
        format!(
            "Tiquete de {nombre} {} reimpreso (ingreso {codigo_ingreso}, {}).",
            tiquete.codigo,
            identidad_vehiculo(placa.as_deref(), &codigo_ingreso)
        ),
    )?;
    tx.commit()?;
    Ok(())
}
