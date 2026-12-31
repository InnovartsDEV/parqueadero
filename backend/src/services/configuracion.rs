use crate::actor::{cargar_actor, requerir_admin};
use crate::audit::{registrar_log, AccionLog};
use crate::error::AppError;
use crate::models::{ActualizarQrTextoInput, ConfiguracionDto};
use crate::tiempo::{formatear_bd, Reloj};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

pub const QR_TEXTO_POR_DEFECTO: &str = "00020101021126320014CO.COM.RBM.LLA0510009417684549250014CO.COM.RBM.RED0103RBM50310013CO.COM.RBM.CU0110009417684551250013CO.COM.RBM.CA0104999952049999530317055020256040.005802CO5914LAMARINA01202760051300161051300162200703000080200110363180270016CO.COM.RBM.CANAL0103APP81250015CO.COM.RBM.CIVA01020182260014CO.COM.RBM.IVA01040.0083270015CO.COM.RBM.BASE01040.0084250015CO.COM.RBM.CINC01020185260014CO.COM.RBM.INC01040.0090430016CO.COM.RBM.TRXID0119000000fqWOpZuvAjCYq91460014CO.COM.RBM.SEC0124HxxuKkxYRjJuiDqAB+DMEng063042EE8";

fn leer_qr_texto(conn: &Connection) -> Result<String, AppError> {
    let guardado: Option<String> = conn
        .query_row(
            "SELECT valor FROM configuracion WHERE clave = 'qr_texto'",
            [],
            |fila| fila.get(0),
        )
        .optional()?;
    Ok(guardado
        .map(|texto| texto.trim().to_string())
        .filter(|texto| !texto.is_empty())
        .unwrap_or_else(|| QR_TEXTO_POR_DEFECTO.to_string()))
}

pub fn obtener_configuracion(
    conn: &Connection,
    actor_id: &str,
) -> Result<ConfiguracionDto, AppError> {
    let _actor = cargar_actor(conn, actor_id)?;
    Ok(ConfiguracionDto {
        qr_texto: leer_qr_texto(conn)?,
    })
}

pub fn actualizar_qr_texto(
    conn: &mut Connection,
    reloj: &dyn Reloj,
    actor_id: &str,
    input: ActualizarQrTextoInput,
) -> Result<ConfiguracionDto, AppError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = cargar_actor(&tx, actor_id)?;
    requerir_admin(&actor)?;

    let texto = input.qr_texto.trim().to_string();
    let longitud = texto.chars().count();
    if longitud == 0 || longitud > 2000 {
        return Err(AppError::campo(
            "QR_TEXTO_INVALIDO",
            "El texto del código QR debe tener entre 1 y 2000 caracteres.",
            "qr_texto",
        ));
    }

    let ahora = formatear_bd(reloj.ahora());
    tx.execute(
        "INSERT INTO configuracion (clave, valor, actualizado_por, actualizado_en)
         VALUES ('qr_texto', ?1, ?2, ?3)
         ON CONFLICT(clave) DO UPDATE SET
           valor = excluded.valor,
           actualizado_por = excluded.actualizado_por,
           actualizado_en = excluded.actualizado_en",
        params![texto, actor.id, ahora],
    )?;
    registrar_log(
        &tx,
        &actor,
        &ahora,
        AccionLog::QrTextoModificado,
        format!("Texto del código QR de tiquetes actualizado ({} caracteres).", longitud),
    )?;
    tx.commit()?;

    Ok(ConfiguracionDto { qr_texto: texto })
}
