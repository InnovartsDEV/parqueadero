use crate::error::AppError;
use chrono::{Local, NaiveDateTime};

pub const FORMATO_BD: &str = "%Y-%m-%d %H:%M:%S";
const FORMATO_TIQUETE: &str = "%d/%m/%Y %I:%M:%S %p";

/// Fuente de hora del sistema. En producción usa la hora local del equipo
/// (RNF-02); en pruebas se inyecta un reloj fijo.
pub trait Reloj: Send + Sync {
    fn ahora(&self) -> NaiveDateTime;
}

#[derive(Debug, Default)]
pub struct RelojSistema;

impl Reloj for RelojSistema {
    fn ahora(&self) -> NaiveDateTime {
        Local::now().naive_local()
    }
}

pub fn formatear_bd(fecha: NaiveDateTime) -> String {
    fecha.format(FORMATO_BD).to_string()
}

pub fn parsear_bd(texto: &str) -> Result<NaiveDateTime, AppError> {
    NaiveDateTime::parse_from_str(texto, FORMATO_BD)
        .map_err(|_| AppError::nuevo("FECHA_INVALIDA", "La fecha almacenada no tiene un formato válido."))
}

pub fn formatear_tiquete(texto_bd: &str) -> String {
    parsear_bd(texto_bd)
        .map(|fecha| fecha.format(FORMATO_TIQUETE).to_string())
        .unwrap_or_else(|_| texto_bd.to_string())
}

/// Texto legible de permanencia: "45 s", "45 min", "1 h 01 min".
pub fn formatear_duracion(segundos: i64) -> String {
    let segundos = segundos.max(0);
    if segundos < 60 {
        return format!("{segundos} s");
    }
    let minutos = segundos / 60;
    if minutos < 60 {
        return format!("{minutos} min");
    }
    let horas = minutos / 60;
    let resto = minutos % 60;
    format!("{horas} h {resto:02} min")
}

pub fn formatear_pesos(valor: i64) -> String {
    // Formato colombiano sencillo: $ 18.800
    let negativo = valor < 0;
    let digitos = valor.unsigned_abs().to_string();
    let mut con_puntos = String::new();
    for (indice, caracter) in digitos.chars().enumerate() {
        if indice > 0 && (digitos.len() - indice) % 3 == 0 {
            con_puntos.push('.');
        }
        con_puntos.push(caracter);
    }
    if negativo {
        format!("-$ {con_puntos}")
    } else {
        format!("$ {con_puntos}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duracion_legible() {
        assert_eq!(formatear_duracion(0), "0 s");
        assert_eq!(formatear_duracion(59), "59 s");
        assert_eq!(formatear_duracion(60), "1 min");
        assert_eq!(formatear_duracion(119), "1 min");
        assert_eq!(formatear_duracion(120), "2 min");
        assert_eq!(formatear_duracion(3600), "1 h 00 min");
        assert_eq!(formatear_duracion(3661), "1 h 01 min");
        assert_eq!(formatear_duracion(12600), "3 h 30 min");
    }

    #[test]
    fn pesos_con_miles() {
        assert_eq!(formatear_pesos(0), "$ 0");
        assert_eq!(formatear_pesos(500), "$ 500");
        assert_eq!(formatear_pesos(5000), "$ 5.000");
        assert_eq!(formatear_pesos(18800), "$ 18.800");
        assert_eq!(formatear_pesos(1234567), "$ 1.234.567");
    }
}
