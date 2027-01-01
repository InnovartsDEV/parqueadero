use crate::actor::cargar_actor;
use crate::audit::{registrar_log, AccionLog};
use crate::error::AppError;
use crate::ids::{generar_codigo_unico, nuevo_id};
use crate::models::{
    EstadoTiquete, IngresoDto, IngresoRespuesta, Parqueadero, Perfil, RegistrarIngresoInput,
    TipoVehiculo, UsuarioRef,
};
use crate::services::tiquetes::{construir_tiquete_ingreso, obtener_tiquete};
use crate::tiempo::{formatear_bd, parsear_bd, Reloj};
use crate::validation::{
    identidad_vehiculo, parse_parqueadero, parse_tipo_vehiculo, validar_codigo_ingreso,
    validar_placa_opcional,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

fn parse_perfil_bd(texto: &str) -> Result<Perfil, AppError> {
    match texto {
        "ADMINISTRADOR" => Ok(Perfil::Administrador),
        "OPERADOR" => Ok(Perfil::Operador),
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

const SELECT_INGRESO: &str = "
    SELECT i.id, i.codigo, i.placa, i.tipo_vehiculo, i.parqueadero, i.ingreso_en,
           u.id, u.tipo_documento, u.nombre_completo, COALESCE(u.email, ''), u.cedula, u.perfil,
           t.id, t.estado
    FROM ingresos i
    JOIN usuarios u ON u.id = i.registrado_por
    JOIN tiquetes t ON t.ingreso_id = i.id AND t.tipo = 'INGRESO'
";

fn mapear_ingreso(fila: &rusqlite::Row<'_>) -> Result<IngresoDto, AppError> {
    let tipo: String = fila.get(3).map_err(|_| AppError::interno())?;
    let parque: String = fila.get(4).map_err(|_| AppError::interno())?;
    let perfil: String = fila.get(11).map_err(|_| AppError::interno())?;
    let tiquete_estado: String = fila.get(13).map_err(|_| AppError::interno())?;
    Ok(IngresoDto {
        id: fila.get(0).map_err(|_| AppError::interno())?,
        codigo: fila.get(1).map_err(|_| AppError::interno())?,
        placa: fila.get(2).map_err(|_| AppError::interno())?,
        tipo_vehiculo: parse_tipo_bd(&tipo)?,
        parqueadero: parse_parque_bd(&parque)?,
        ingreso_en: fila.get(5).map_err(|_| AppError::interno())?,
        registrado_por: UsuarioRef {
            id: fila.get(6).map_err(|_| AppError::interno())?,
            tipo_documento: fila.get(7).map_err(|_| AppError::interno())?,
            nombre_completo: fila.get(8).map_err(|_| AppError::interno())?,
            email: fila.get(9).map_err(|_| AppError::interno())?,
            cedula: fila.get(10).map_err(|_| AppError::interno())?,
            perfil: parse_perfil_bd(&perfil)?,
        },
        tiquete_id: fila.get(12).map_err(|_| AppError::interno())?,
        tiquete_impreso: tiquete_estado == EstadoTiquete::Impreso.as_str(),
    })
}

pub(crate) fn obtener_ingreso(
    conn: &Connection,
    ingreso_id: &str,
) -> Result<Option<IngresoDto>, AppError> {
    let sql = format!("{SELECT_INGRESO} WHERE i.id = ?1");
    let fila = conn
        .query_row(&sql, [ingreso_id], |fila| Ok(mapear_ingreso(fila)))
        .optional()?;
    match fila {
        Some(resultado) => resultado.map(Some),
        None => Ok(None),
    }
}

/// Ingresos abiertos de una placa (sin salida registrada), del más antiguo al más reciente.
pub(crate) fn cargar_abiertos_por_placa(
    conn: &Connection,
    placa: &str,
) -> Result<Vec<IngresoDto>, AppError> {
    let sql = format!(
        "{SELECT_INGRESO}
         LEFT JOIN salidas s ON s.ingreso_id = i.id
         WHERE i.placa = ?1 AND s.id IS NULL
           AND NOT EXISTS (
             SELECT 1 FROM movimientos_equivocados me WHERE me.ingreso_id = i.id
           )
         ORDER BY i.ingreso_en, i.id"
    );
    let mut stmt = conn.prepare(&sql)?;
    let filas = stmt.query_map([placa], |fila| Ok(mapear_ingreso(fila)))?;
    let mut ingresos = Vec::new();
    for fila in filas {
        ingresos.push(fila??);
    }
    Ok(ingresos)
}

/// Ingreso abierto localizado por su código/ID único.
pub(crate) fn cargar_abierto_por_codigo(
    conn: &Connection,
    codigo: &str,
) -> Result<Option<IngresoDto>, AppError> {
    let sql = format!(
        "{SELECT_INGRESO}
         LEFT JOIN salidas s ON s.ingreso_id = i.id
         WHERE i.codigo = ?1 AND s.id IS NULL
           AND NOT EXISTS (
             SELECT 1 FROM movimientos_equivocados me WHERE me.ingreso_id = i.id
           )"
    );
    let fila = conn
        .query_row(&sql, [codigo], |fila| Ok(mapear_ingreso(fila)))
        .optional()?;
    match fila {
        Some(resultado) => resultado.map(Some),
        None => Ok(None),
    }
}

/// Devuelve el ingreso y su tiquete de entrada para consulta o reimpresión.
pub fn obtener_tiquete_ingreso(
    conn: &Connection,
    actor_id: &str,
    ingreso_id: &str,
) -> Result<IngresoRespuesta, AppError> {
    let _actor = cargar_actor(conn, actor_id)?;
    let ingreso = obtener_ingreso(conn, ingreso_id)?.ok_or_else(|| {
        AppError::nuevo(
            "INGRESO_NO_ENCONTRADO",
            "El ingreso seleccionado no existe.",
        )
    })?;
    let tiquete_id: Option<String> = conn
        .query_row(
            "SELECT id FROM tiquetes WHERE ingreso_id = ?1 AND tipo = 'INGRESO'",
            [ingreso_id],
            |fila| fila.get(0),
        )
        .optional()?;
    let tiquete_id = tiquete_id.ok_or_else(|| {
        AppError::nuevo(
            "TIQUETE_NO_ENCONTRADO",
            "El tiquete de ingreso no existe.",
        )
    })?;
    let tiquete = obtener_tiquete(conn, &tiquete_id)?.ok_or_else(|| {
        AppError::nuevo(
            "TIQUETE_NO_ENCONTRADO",
            "El tiquete de ingreso no existe.",
        )
    })?;
    Ok(IngresoRespuesta {
        ingreso,
        tiquete,
        alerta_ingreso_abierto: None,
    })
}

/// RF-03: registra un ingreso con la hora del equipo y crea el tiquete de ingreso.
/// Si la placa ya tiene un ingreso abierto, registra la alerta (no bloqueante)
/// y aun así guarda el nuevo ingreso (RN-12).
pub fn registrar_ingreso(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    input: RegistrarIngresoInput,
) -> Result<IngresoRespuesta, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;

    let placa = validar_placa_opcional(input.placa.as_deref())?;
    let codigo_solicitado = match input.codigo.as_deref() {
        Some(valor) => Some(validar_codigo_ingreso(valor)?),
        None => None,
    };
    let tipo_vehiculo = parse_tipo_vehiculo(&input.tipo_vehiculo)?;
    let parqueadero = parse_parqueadero(&input.parqueadero)?;

    let activo: Option<i64> = tx
        .query_row(
            "SELECT activo FROM parques WHERE codigo = ?1",
            [parqueadero.as_str()],
            |fila| fila.get(0),
        )
        .optional()?;
    if activo != Some(1) {
        return Err(AppError::campo(
            "PARQUEADERO_INACTIVO",
            "El parqueadero seleccionado no está activo.",
            "parqueadero",
        ));
    }

    if let Some(ref placa_actual) = placa {
        let abiertos: i64 = tx.query_row(
            "SELECT COUNT(*)
             FROM ingresos i LEFT JOIN salidas s ON s.ingreso_id = i.id
             WHERE i.placa = ?1 AND s.id IS NULL
               AND NOT EXISTS (
                 SELECT 1 FROM movimientos_equivocados me WHERE me.ingreso_id = i.id
               )",
            [placa_actual],
            |fila| fila.get(0),
        )?;
        if abiertos > 0 {
            return Err(AppError::campo(
                "PLACA_YA_EN_PATIO",
                "La placa ya tiene un ingreso abierto en patio.",
                "placa",
            ));
        }
    }

    if let Some(ref codigo_actual) = codigo_solicitado {
        let existe: i64 = tx.query_row(
            "SELECT (SELECT COUNT(*) FROM ingresos WHERE codigo = ?1)
                  + (SELECT COUNT(*) FROM tiquetes WHERE codigo = ?1)",
            [codigo_actual],
            |fila| fila.get(0),
        )?;
        if existe > 0 {
            return Err(AppError::campo(
                "CODIGO_YA_EXISTE",
                "El ID o código ya está registrado en el sistema.",
                "codigo",
            ));
        }
    }

    let ahora = reloj.ahora();
    let ahora_bd = formatear_bd(ahora);
    let ingreso_fecha = match input
        .ingreso_en
        .as_deref()
        .map(str::trim)
        .filter(|texto| !texto.is_empty())
    {
        Some(texto) => {
            let fecha = parsear_bd(texto).map_err(|_| {
                AppError::campo(
                    "FECHA_INVALIDA",
                    "La hora de entrada debe tener formato YYYY-MM-DD HH:MM:SS.",
                    "ingreso_en",
                )
            })?;
            if fecha > ahora {
                return Err(AppError::campo(
                    "FECHA_FUTURA",
                    "La hora de entrada no puede ser futura.",
                    "ingreso_en",
                ));
            }
            fecha
        }
        None => ahora,
    };
    let ingreso_bd = formatear_bd(ingreso_fecha);

    let ingreso_id = nuevo_id();
    let codigo = match codigo_solicitado {
        Some(codigo) => codigo,
        None => generar_codigo_unico(&tx, "ingresos", "ING", ingreso_fecha)?,
    };
    tx.execute(
        "INSERT INTO ingresos
           (id, codigo, placa, tipo_vehiculo, parqueadero, ingreso_en, registrado_por, creado_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            ingreso_id,
            codigo,
            placa,
            tipo_vehiculo.as_str(),
            parqueadero.as_str(),
            ingreso_bd,
            actor.id,
            ahora_bd
        ],
    )?;

    let contenido = construir_tiquete_ingreso(
        &codigo,
        placa.as_deref(),
        tipo_vehiculo,
        parqueadero,
        &ingreso_bd,
        &actor,
    );
    let tiquete_id = nuevo_id();
    tx.execute(
        "INSERT INTO tiquetes (id, codigo, tipo, ingreso_id, contenido, estado, creado_en)
         VALUES (?1, ?2, 'INGRESO', ?3, ?4, 'PENDIENTE', ?5)",
        params![tiquete_id, codigo, ingreso_id, contenido, ahora_bd],
    )?;

    registrar_log(
        &tx,
        &actor,
        &ahora_bd,
        AccionLog::IngresoRegistrado,
        format!(
            "Ingreso {codigo} registrado: {}, tipo {}, parqueadero {}, tiquete {codigo}.",
            identidad_vehiculo(placa.as_deref(), &codigo),
            tipo_vehiculo.as_str(),
            parqueadero.as_str()
        ),
    )?;

    let ingreso = obtener_ingreso(&tx, &ingreso_id)?.ok_or_else(AppError::interno)?;
    let tiquete = obtener_tiquete(&tx, &tiquete_id)?.ok_or_else(AppError::interno)?;
    tx.commit()?;

    Ok(IngresoRespuesta {
        ingreso,
        tiquete,
        alerta_ingreso_abierto: None,
    })
}
