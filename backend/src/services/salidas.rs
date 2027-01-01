use crate::actor::cargar_actor;
use crate::audit::{registrar_log, AccionLog};
use crate::error::AppError;
use crate::ids::{generar_codigo_unico, nuevo_id};
use crate::models::{
    CalculoSalidaDto, CalcularSalidaInput, ConfirmarPagoInput, EstadoTiquete, Modalidad,
    Parqueadero, Perfil, SalidaConfirmacionRespuesta, SalidaDto, SalidaPreviewRespuesta, TipoPago,
    TipoVehiculo, UsuarioRef,
};
use crate::pricing;
use crate::services::ingresos::{
    cargar_abierto_por_codigo, cargar_abiertos_por_placa, obtener_ingreso,
};
use crate::services::tiquetes::{
    construir_tiquete_salida, obtener_tiquete, DatosTiqueteSalida,
};
use crate::tiempo::{formatear_bd, formatear_duracion, parsear_bd, Reloj};
use crate::validation::{
    identidad_vehiculo, parse_tipo_pago, requerido, validar_email, validar_placa_opcional,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

pub const MENSAJE_PLACAS_NO_COINCIDEN: &str = "La placa o ID no coincide";
pub const MENSAJE_SIN_INGRESO_ABIERTO: &str = "La placa o ID no tiene un ingreso registrado";
pub const MENSAJE_PAGO_NO_RECIBIDO: &str = "No se realizó el cobro";

fn parse_modalidad_bd(texto: &str) -> Result<Modalidad, AppError> {
    match texto {
        "HORA_FRACCION" => Ok(Modalidad::HoraFraccion),
        "TARIFA_UNICA" => Ok(Modalidad::TarifaUnica),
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

fn parse_parque_bd(texto: &str) -> Result<Parqueadero, AppError> {
    match texto {
        "A" => Ok(Parqueadero::A),
        "B" => Ok(Parqueadero::B),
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

fn parse_tipo_pago_bd(texto: &str) -> Result<TipoPago, AppError> {
    match texto {
        "EFECTIVO" => Ok(TipoPago::Efectivo),
        "TRANSFERENCIA" => Ok(TipoPago::Transferencia),
        "DATAFONO" => Ok(TipoPago::Datafono),
        _ => Err(AppError::interno()),
    }
}

pub(crate) fn obtener_tarifa_actual(
    conn: &Connection,
    parqueadero: Parqueadero,
    tipo_vehiculo: TipoVehiculo,
) -> Result<(Modalidad, i64), AppError> {
    let fila = conn
        .query_row(
            "SELECT modalidad, valor FROM tarifas
             WHERE parqueadero = ?1 AND tipo_vehiculo = ?2",
            params![parqueadero.as_str(), tipo_vehiculo.as_str()],
            |fila| Ok((fila.get::<_, String>(0)?, fila.get::<_, i64>(1)?)),
        )
        .optional()?;
    let Some((modalidad, valor)) = fila else {
        return Err(AppError::nuevo(
            "TARIFA_NO_CONFIGURADA",
            format!(
                "No hay tarifa configurada para el parqueadero {} y tipo {}.",
                parqueadero.as_str(),
                tipo_vehiculo.as_str()
            ),
        ));
    };
    Ok((parse_modalidad_bd(&modalidad)?, valor))
}

fn obtener_salida_por_ingreso(
    conn: &Connection,
    ingreso_id: &str,
) -> Result<Option<SalidaDto>, AppError> {
    let fila = conn
        .query_row(
            "SELECT s.id, s.codigo, s.ingreso_id, i.codigo, i.placa, i.tipo_vehiculo, i.parqueadero,
                    i.ingreso_en, s.salida_en, s.segundos_permanencia, s.minutos_permanencia,
                    s.modalidad, s.valor_tarifa, s.horas_cobradas, s.total, s.tipo_pago,
                    u.id, u.tipo_documento, u.nombre_completo, COALESCE(u.email, ''), u.cedula, u.perfil,
                    t.id, t.estado, s.factura_electronica, s.factura_identificacion, s.factura_correo
             FROM salidas s
             JOIN ingresos i ON i.id = s.ingreso_id
             JOIN usuarios u ON u.id = s.registrado_por
             JOIN tiquetes t ON t.salida_id = s.id AND t.tipo = 'SALIDA'
             WHERE s.ingreso_id = ?1",
            [ingreso_id],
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
                    fila.get::<_, String>(8)?,
                    fila.get::<_, i64>(9)?,
                    fila.get::<_, i64>(10)?,
                    fila.get::<_, String>(11)?,
                    fila.get::<_, i64>(12)?,
                    fila.get::<_, i64>(13)?,
                    fila.get::<_, i64>(14)?,
                    fila.get::<_, String>(15)?,
                    fila.get::<_, String>(16)?,
                    fila.get::<_, String>(17)?,
                    fila.get::<_, String>(18)?,
                    fila.get::<_, String>(19)?,
                    fila.get::<_, String>(20)?,
                    fila.get::<_, String>(21)?,
                    fila.get::<_, String>(22)?,
                    fila.get::<_, String>(23)?,
                    fila.get::<_, i64>(24)?,
                    fila.get::<_, Option<String>>(25)?,
                    fila.get::<_, Option<String>>(26)?,
                ))
            },
        )
        .optional()?;

    let Some((
        id,
        codigo,
        ingreso_id,
        codigo_ingreso,
        placa,
        tipo,
        parque,
        ingreso_en,
        salida_en,
        segundos,
        minutos,
        modalidad,
        valor_tarifa,
        horas_cobradas,
        total,
        tipo_pago,
        uid,
        tipo_documento,
        nombre_completo,
        email,
        cedula,
        perfil,
        tiquete_id,
        tiquete_estado,
        factura_electronica,
        factura_identificacion,
        factura_correo,
    )) = fila
    else {
        return Ok(None);
    };

    Ok(Some(SalidaDto {
        id,
        codigo,
        ingreso_id,
        codigo_ingreso,
        placa,
        tipo_vehiculo: parse_tipo_bd(&tipo)?,
        parqueadero: parse_parque_bd(&parque)?,
        ingreso_en,
        salida_en,
        segundos_permanencia: segundos,
        minutos_permanencia: minutos,
        permanencia_texto: formatear_duracion(segundos),
        modalidad: parse_modalidad_bd(&modalidad)?,
        valor_tarifa,
        horas_cobradas,
        total,
        tipo_pago: parse_tipo_pago_bd(&tipo_pago)?,
        factura_electronica: factura_electronica != 0,
        factura_identificacion,
        factura_correo,
        registrado_por: UsuarioRef {
            id: uid,
            tipo_documento,
            nombre_completo,
            email,
            cedula,
            perfil: parse_perfil_bd(&perfil)?,
        },
        tiquete_id,
        tiquete_impreso: tiquete_estado == EstadoTiquete::Impreso.as_str(),
    }))
}

fn normalizar_identificador_salida(valor: &str) -> String {
    valor
        .chars()
        .filter(|caracter| !caracter.is_whitespace())
        .flat_map(|caracter| caracter.to_uppercase())
        .collect()
}

fn validar_identificador_salida(
    identificador: &str,
    confirmar_identificador: &str,
) -> Result<String, AppError> {
    let limpio = requerido(
        identificador,
        "identificador",
        "La placa o ID es obligatoria.",
    )?;
    let confirmacion = requerido(
        confirmar_identificador,
        "confirmar_identificador",
        "La confirmación de la placa o ID es obligatoria.",
    )?;
    let normalizado = normalizar_identificador_salida(&limpio);
    if normalizado.is_empty()
        || normalizar_identificador_salida(&confirmacion) != normalizado
    {
        return Err(AppError::nuevo(
            "PLACAS_NO_COINCIDEN",
            MENSAJE_PLACAS_NO_COINCIDEN,
        ));
    }
    Ok(normalizado)
}

/// RF-04 / RF-05: valida placa o ID, busca ingresos abiertos y calcula el valor.
/// Si hay varios ingresos abiertos y no se indicó `ingreso_id`, devuelve la lista
/// para que el usuario seleccione con cuál se registrará la salida.
pub fn calcular_salida(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    input: CalcularSalidaInput,
) -> Result<SalidaPreviewRespuesta, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;

    let identificador = validar_identificador_salida(
        &input.identificador,
        &input.confirmar_identificador,
    )?;

    let (seleccionado, seleccion_manual) =
        if let Some(ingreso) = cargar_abierto_por_codigo(&tx, &identificador)? {
            if let Some(ingreso_id) = input.ingreso_id.as_deref() {
                if ingreso.id != ingreso_id {
                    return Err(AppError::nuevo(
                        "INGRESO_NO_ABIERTO",
                        "El ingreso seleccionado no está abierto para esa placa o ID.",
                    )
                    .con_campo("ingreso_id"));
                }
            }
            (ingreso, input.ingreso_id.is_some())
        } else {
            let placa = validar_placa_opcional(Some(&identificador)).map_err(|_| {
                AppError::campo(
                    "IDENTIFICADOR_INVALIDO",
                    "La placa o ID no es válida.",
                    "identificador",
                )
            })?;
            let Some(placa) = placa else {
                return Err(AppError::nuevo(
                    "SIN_INGRESO_ABIERTO",
                    MENSAJE_SIN_INGRESO_ABIERTO,
                ));
            };
            let abiertos = cargar_abiertos_por_placa(&tx, &placa)?;
            if abiertos.is_empty() {
                return Err(AppError::nuevo(
                    "SIN_INGRESO_ABIERTO",
                    MENSAJE_SIN_INGRESO_ABIERTO,
                ));
            }

            if let Some(ingreso_id) = input.ingreso_id.as_deref() {
                match abiertos.iter().find(|ingreso| ingreso.id == ingreso_id) {
                    Some(ingreso) => (ingreso.clone(), true),
                    None => {
                        return Err(AppError::nuevo(
                            "INGRESO_NO_ABIERTO",
                            "El ingreso seleccionado no está abierto para esa placa o ID.",
                        )
                        .con_campo("ingreso_id"));
                    }
                }
            } else if abiertos.len() == 1 {
                (abiertos[0].clone(), false)
            } else {
                tx.commit()?;
                return Ok(SalidaPreviewRespuesta {
                    requiere_seleccion: true,
                    mensaje: Some(
                        "La placa tiene varios ingresos abiertos. Seleccione el ingreso a cerrar."
                            .to_string(),
                    ),
                    opciones: abiertos,
                    calculo: None,
                });
            }
        };

    let ahora = reloj.ahora();
    let ahora_bd = formatear_bd(ahora);
    let ingreso_dt = parsear_bd(&seleccionado.ingreso_en)?;
    let segundos = (ahora - ingreso_dt).num_seconds();
    if segundos < 0 {
        return Err(AppError::nuevo(
            "SALIDA_ANTERIOR_INGRESO",
            "La hora de salida no puede ser anterior a la hora de ingreso.",
        ));
    }
    let (modalidad, valor_tarifa) = obtener_tarifa_actual(
        &tx,
        seleccionado.parqueadero,
        seleccionado.tipo_vehiculo,
    )?;
    let resultado = pricing::calcular(segundos, modalidad, valor_tarifa)?;

    registrar_log(
        &tx,
        &actor,
        &ahora_bd,
        AccionLog::SeleccionIngresoACerrar,
        format!(
            "Ingreso {} seleccionado para salida ({}): {}, tipo {}, parqueadero {}, ingreso {}.",
            seleccionado.codigo,
            if seleccion_manual { "selección manual" } else { "selección automática" },
            identidad_vehiculo(seleccionado.placa.as_deref(), &seleccionado.codigo),
            seleccionado.tipo_vehiculo.as_str(),
            seleccionado.parqueadero.as_str(),
            seleccionado.ingreso_en
        ),
    )?;
    tx.commit()?;

    Ok(SalidaPreviewRespuesta {
        requiere_seleccion: false,
        mensaje: None,
        opciones: Vec::new(),
        calculo: Some(CalculoSalidaDto {
            ingreso: seleccionado,
            salida_en: ahora_bd,
            segundos_permanencia: resultado.segundos_permanencia,
            minutos_permanencia: resultado.minutos_permanencia,
            permanencia_texto: formatear_duracion(resultado.segundos_permanencia),
            modalidad,
            valor_tarifa,
            horas_cobradas: resultado.horas_cobradas,
            total: resultado.total,
            cobra: resultado.cobra,
        }),
    })
}

/// Devuelve la salida y su tiquete para consulta o reimpresión.
pub fn obtener_tiquete_salida(
    conn: &Connection,
    actor_id: &str,
    salida_id: &str,
) -> Result<SalidaConfirmacionRespuesta, AppError> {
    let _actor = cargar_actor(conn, actor_id)?;
    let ingreso_id: Option<String> = conn
        .query_row(
            "SELECT ingreso_id FROM salidas WHERE id = ?1",
            [salida_id],
            |fila| fila.get(0),
        )
        .optional()?;
    let ingreso_id = ingreso_id.ok_or_else(|| {
        AppError::nuevo(
            "SALIDA_NO_ENCONTRADA",
            "La salida seleccionada no existe.",
        )
    })?;
    let salida = obtener_salida_por_ingreso(conn, &ingreso_id)?.ok_or_else(|| {
        AppError::nuevo(
            "SALIDA_NO_ENCONTRADA",
            "La salida seleccionada no existe.",
        )
    })?;
    let tiquete = obtener_tiquete(conn, &salida.tiquete_id)?.ok_or_else(|| {
        AppError::nuevo(
            "TIQUETE_NO_ENCONTRADO",
            "El tiquete de salida no existe.",
        )
    })?;
    Ok(SalidaConfirmacionRespuesta {
        registrada: true,
        mensaje: String::new(),
        salida: Some(salida),
        tiquete: Some(tiquete),
    })
}

/// RF-06: pregunta si recibió el pago. Si `pago_recibido` es falso, no registra
/// la salida y deja el ingreso abierto. Si es verdadero, registra la salida, crea
/// el tiquete de salida y confirma el cierre del ingreso.
pub fn confirmar_pago_y_salida(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    input: ConfirmarPagoInput,
) -> Result<SalidaConfirmacionRespuesta, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;

    let Some(ingreso_id) = input.ingreso_id else {
        return Err(AppError::campo(
            "CAMPO_OBLIGATORIO",
            "Seleccione el ingreso a cerrar.",
            "ingreso_id",
        ));
    };
    let ingreso = obtener_ingreso(&tx, &ingreso_id)?.ok_or_else(|| {
        AppError::nuevo("INGRESO_NO_ENCONTRADO", "El ingreso seleccionado no existe.")
    })?;
    let ingreso_equivocado: Option<String> = tx
        .query_row(
            "SELECT id FROM movimientos_equivocados WHERE ingreso_id = ?1",
            [&ingreso_id],
            |fila| fila.get(0),
        )
        .optional()?;
    if ingreso_equivocado.is_some() {
        return Err(AppError::nuevo(
            "INGRESO_EQUIVOCADO",
            "El ingreso fue marcado como equivocado.",
        ));
    }
    let ya_cerrado: Option<String> = tx
        .query_row(
            "SELECT id FROM salidas WHERE ingreso_id = ?1",
            [&ingreso_id],
            |fila| fila.get(0),
        )
        .optional()?;
    if ya_cerrado.is_some() {
        return Err(AppError::nuevo(
            "INGRESO_YA_CERRADO",
            "El ingreso seleccionado ya fue cerrado.",
        ));
    }

    let ahora = reloj.ahora();
    let ahora_bd = formatear_bd(ahora);

    if !input.pago_recibido {
        registrar_log(
            &tx,
            &actor,
            &ahora_bd,
            AccionLog::PagoNoRecibido,
            format!(
                "Ingreso {} ({}): el usuario indicó que no recibió el pago; no se registró la salida.",
                ingreso.codigo,
                identidad_vehiculo(ingreso.placa.as_deref(), &ingreso.codigo)
            ),
        )?;
        tx.commit()?;
        return Ok(SalidaConfirmacionRespuesta {
            registrada: false,
            mensaje: MENSAJE_PAGO_NO_RECIBIDO.to_string(),
            salida: None,
            tiquete: None,
        });
    }

    let ingreso_dt = parsear_bd(&ingreso.ingreso_en)?;
    let segundos = (ahora - ingreso_dt).num_seconds();
    if segundos < 0 {
        return Err(AppError::nuevo(
            "SALIDA_ANTERIOR_INGRESO",
            "La hora de salida no puede ser anterior a la hora de ingreso.",
        ));
    }
    let (modalidad, valor_tarifa) =
        obtener_tarifa_actual(&tx, ingreso.parqueadero, ingreso.tipo_vehiculo)?;
    let resultado = pricing::calcular(segundos, modalidad, valor_tarifa)?;
    let permanencia_texto = formatear_duracion(resultado.segundos_permanencia);
    let tipo_pago = match input
        .tipo_pago
        .as_deref()
        .map(str::trim)
        .filter(|texto| !texto.is_empty())
    {
        Some(texto) => parse_tipo_pago(texto)?,
        None if resultado.total == 0 => TipoPago::Efectivo,
        None => {
            return Err(AppError::campo(
                "CAMPO_OBLIGATORIO",
                "Seleccione el tipo de pago.",
                "tipo_pago",
            ));
        }
    };

    let (factura_electronica, factura_identificacion, factura_correo) = if input.factura_electronica {
        let identificacion = requerido(
            input.factura_identificacion.as_deref().unwrap_or(""),
            "factura_identificacion",
            "El número de identificación (CC o NIT) es obligatorio para facturación electrónica.",
        )?;
        let identificacion: String = identificacion
            .chars()
            .filter(|caracter| !caracter.is_whitespace())
            .flat_map(|caracter| caracter.to_uppercase())
            .collect();
        if !(5..=20).contains(&identificacion.len())
            || !identificacion
                .chars()
                .all(|caracter| caracter.is_ascii_alphanumeric() || caracter == '-')
        {
            return Err(AppError::campo(
                "IDENTIFICACION_INVALIDA",
                "Ingrese un número de identificación válido (CC o NIT).",
                "factura_identificacion",
            ));
        }
        let correo = validar_email(input.factura_correo.as_deref().unwrap_or("")).map_err(|_| {
            AppError::campo(
                "CORREO_INVALIDO",
                "Ingrese un correo electrónico válido para facturación electrónica.",
                "factura_correo",
            )
        })?;
        (true, Some(identificacion), Some(correo))
    } else {
        (false, None, None)
    };

    let factura_log = if factura_electronica {
        format!(
            " Factura electrónica: SI (identificación {}, correo {}).",
            factura_identificacion.as_deref().unwrap_or(""),
            factura_correo.as_deref().unwrap_or("")
        )
    } else {
        " Factura electrónica: NO.".to_string()
    };

    let identidad = identidad_vehiculo(ingreso.placa.as_deref(), &ingreso.codigo);
    let detalle_pago = if resultado.total == 0 {
        format!(
            "Ingreso {} ({}): salida sin cobro (permanencia menor a 15 minutos o tarifa $0). Tipo de pago: {}.{}",
            ingreso.codigo, identidad, tipo_pago.as_str(), factura_log
        )
    } else {
        format!(
            "Ingreso {} ({}): pago confirmado por {} ({}).{}",
            ingreso.codigo,
            identidad,
            crate::tiempo::formatear_pesos(resultado.total),
            tipo_pago.as_str(),
            factura_log
        )
    };
    registrar_log(
        &tx,
        &actor,
        &ahora_bd,
        AccionLog::ConfirmacionPago,
        detalle_pago,
    )?;

    let salida_id = nuevo_id();
    let salida_codigo = generar_codigo_unico(&tx, "salidas", "SAL", ahora)?;
    tx.execute(
        "INSERT INTO salidas
           (id, codigo, ingreso_id, salida_en, registrado_por, modalidad, valor_tarifa,
            segundos_permanencia, minutos_permanencia, horas_cobradas, total, tipo_pago,
            factura_electronica, factura_identificacion, factura_correo, creado_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?4)",
        params![
            salida_id,
            salida_codigo,
            ingreso_id,
            ahora_bd,
            actor.id,
            modalidad.as_str(),
            valor_tarifa,
            resultado.segundos_permanencia,
            resultado.minutos_permanencia,
            resultado.horas_cobradas,
            resultado.total,
            tipo_pago.as_str(),
            if factura_electronica { 1 } else { 0 },
            factura_identificacion,
            factura_correo
        ],
    )?;

    let contenido = construir_tiquete_salida(&DatosTiqueteSalida {
        codigo_ingreso: &ingreso.codigo,
        codigo_salida: &salida_codigo,
        placa: ingreso.placa.as_deref(),
        tipo_vehiculo: ingreso.tipo_vehiculo,
        parqueadero: ingreso.parqueadero,
        ingreso_en: &ingreso.ingreso_en,
        salida_en: &ahora_bd,
        permanencia_texto: &permanencia_texto,
        modalidad,
        valor_tarifa,
        horas_cobradas: resultado.horas_cobradas,
        total: resultado.total,
        tipo_pago,
        factura_electronica,
        factura_identificacion: factura_identificacion.as_deref(),
        factura_correo: factura_correo.as_deref(),
        actor: &actor,
    });
    let tiquete_id = nuevo_id();
    tx.execute(
        "INSERT INTO tiquetes (id, codigo, tipo, ingreso_id, salida_id, contenido, estado, creado_en)
         VALUES (?1, ?2, 'SALIDA', ?3, ?4, ?5, 'PENDIENTE', ?6)",
        params![
            tiquete_id,
            salida_codigo,
            ingreso.id,
            salida_id,
            contenido,
            ahora_bd
        ],
    )?;

    registrar_log(
        &tx,
        &actor,
        &ahora_bd,
        AccionLog::SalidaRegistrada,
        format!(
            "Salida {} registrada para ingreso {}: {}, tipo {}, parqueadero {}, permanencia {} ({}), horas cobradas {}, total {}, tipo de pago {}, tiquete {}.{}",
            salida_codigo,
            ingreso.codigo,
            identidad,
            ingreso.tipo_vehiculo.as_str(),
            ingreso.parqueadero.as_str(),
            permanencia_texto,
            resultado.segundos_permanencia,
            resultado.horas_cobradas,
            crate::tiempo::formatear_pesos(resultado.total),
            tipo_pago.as_str(),
            salida_codigo,
            factura_log
        ),
    )?;

    let salida = obtener_salida_por_ingreso(&tx, &ingreso_id)?.ok_or_else(AppError::interno)?;
    let tiquete = obtener_tiquete(&tx, &tiquete_id)?.ok_or_else(AppError::interno)?;
    tx.commit()?;

    Ok(SalidaConfirmacionRespuesta {
        registrada: true,
        mensaje: "Pago confirmado y salida registrada.".to_string(),
        salida: Some(salida),
        tiquete: Some(tiquete),
    })
}
