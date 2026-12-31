use crate::error::AppError;
use crate::models::Modalidad;

pub const SEGUNDOS_MINIMOS_COBRO: i64 = 15 * 60;
/// La tarifa única cubre hasta 12 horas; después se cobra el doble (MOTO-B).
pub const SEGUNDOS_TARIFA_UNICA_BASE: i64 = 12 * 3600;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultadoCalculo {
    pub segundos_permanencia: i64,
    pub minutos_permanencia: i64,
    pub horas_cobradas: i64,
    pub total: i64,
    pub cobra: bool,
}

/// RF-05 / RN-07:
/// - Menos de 15 minutos (900 s): no se cobra (aplica también a MOTO-B).
/// - HORA_FRACCION: toda fracción iniciada se cobra como hora completa.
/// - TARIFA_UNICA: valor configurado hasta 12 h; después se cobra el doble.
pub fn calcular(
    segundos_permanencia: i64,
    modalidad: Modalidad,
    valor_tarifa: i64,
) -> Result<ResultadoCalculo, AppError> {
    if segundos_permanencia < 0 {
        return Err(AppError::nuevo(
            "SALIDA_ANTERIOR_INGRESO",
            "La hora de salida no puede ser anterior a la hora de ingreso.",
        ));
    }
    if valor_tarifa <= 0 {
        return Err(AppError::nuevo(
            "TARIFA_INVALIDA",
            "La tarifa configurada debe ser mayor que cero.",
        ));
    }

    let minutos_permanencia = segundos_permanencia / 60;

    if segundos_permanencia < SEGUNDOS_MINIMOS_COBRO {
        return Ok(ResultadoCalculo {
            segundos_permanencia,
            minutos_permanencia,
            horas_cobradas: 0,
            total: 0,
            cobra: false,
        });
    }

    match modalidad {
        Modalidad::HoraFraccion => {
            // ceil(segundos / 3600): cualquier fracción de hora cuenta como hora.
            let horas_cobradas = (segundos_permanencia + 3599) / 3600;
            let total = horas_cobradas.checked_mul(valor_tarifa).ok_or_else(|| {
                AppError::nuevo("VALOR_FUERA_DE_RANGO", "El valor calculado excede el rango permitido.")
            })?;
            Ok(ResultadoCalculo {
                segundos_permanencia,
                minutos_permanencia,
                horas_cobradas,
                total,
                cobra: true,
            })
        }
        Modalidad::TarifaUnica => {
            let total = if segundos_permanencia > SEGUNDOS_TARIFA_UNICA_BASE {
                valor_tarifa.checked_mul(2).ok_or_else(|| {
                    AppError::nuevo(
                        "VALOR_FUERA_DE_RANGO",
                        "El valor calculado excede el rango permitido.",
                    )
                })?
            } else {
                valor_tarifa
            };
            Ok(ResultadoCalculo {
                segundos_permanencia,
                minutos_permanencia,
                horas_cobradas: 0,
                total,
                cobra: true,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc(minutos: i64, modalidad: Modalidad, valor: i64) -> ResultadoCalculo {
        calcular(minutos * 60, modalidad, valor).unwrap()
    }

    #[test]
    fn ejemplos_del_documento() {
        // Menos de 15 min = $0; desde 15 min se cobra la primera hora.
        let r = calc(14, Modalidad::HoraFraccion, 9400);
        assert_eq!((r.horas_cobradas, r.total, r.cobra), (0, 0, false));
        let r = calc(15, Modalidad::HoraFraccion, 9400);
        assert_eq!((r.horas_cobradas, r.total), (1, 9400));
        // VEHICULO A 61 min = 2 horas = $18.800
        let r = calc(61, Modalidad::HoraFraccion, 9400);
        assert_eq!((r.horas_cobradas, r.total), (2, 18800));
        // MOTO A 135 min = 3 horas = $14.100
        let r = calc(135, Modalidad::HoraFraccion, 4700);
        assert_eq!((r.horas_cobradas, r.total), (3, 14100));
        // VEHICULO B 135 min = 3 horas = $28.200
        let r = calc(135, Modalidad::HoraFraccion, 9400);
        assert_eq!((r.horas_cobradas, r.total), (3, 28200));
        // MOTO B 210 min = tarifa única $6.000
        let r = calc(210, Modalidad::TarifaUnica, 6000);
        assert_eq!((r.horas_cobradas, r.total), (0, 6000));
        // MOTO B 14 min = $0
        let r = calc(14, Modalidad::TarifaUnica, 6000);
        assert_eq!((r.horas_cobradas, r.total, r.cobra), (0, 0, false));
    }

    #[test]
    fn fronteras_de_segundos() {
        // 899 s aún no cobra; 900 s (15 min) cobra la primera hora / tarifa única.
        let r = calcular(899, Modalidad::HoraFraccion, 9400).unwrap();
        assert_eq!((r.horas_cobradas, r.total), (0, 0));
        let r = calcular(900, Modalidad::HoraFraccion, 9400).unwrap();
        assert_eq!((r.horas_cobradas, r.total), (1, 9400));
        let r = calcular(899, Modalidad::TarifaUnica, 6000).unwrap();
        assert_eq!((r.horas_cobradas, r.total), (0, 0));
        let r = calcular(900, Modalidad::TarifaUnica, 6000).unwrap();
        assert_eq!((r.horas_cobradas, r.total), (0, 6000));

        // 1 h exacta = 1 hora; 1 h + 1 s = 2 horas.
        let r = calcular(3600, Modalidad::HoraFraccion, 9400).unwrap();
        assert_eq!((r.horas_cobradas, r.total), (1, 9400));
        let r = calcular(3601, Modalidad::HoraFraccion, 9400).unwrap();
        assert_eq!((r.horas_cobradas, r.total), (2, 18800));

        // MOTO B: hasta 12 h $6.000; más de 12 h $12.000.
        let r = calcular(12 * 3600, Modalidad::TarifaUnica, 6000).unwrap();
        assert_eq!((r.horas_cobradas, r.total), (0, 6000));
        let r = calcular(12 * 3600 + 1, Modalidad::TarifaUnica, 6000).unwrap();
        assert_eq!((r.horas_cobradas, r.total), (0, 12000));
        let r = calcular(13 * 3600, Modalidad::TarifaUnica, 6000).unwrap();
        assert_eq!((r.horas_cobradas, r.total), (0, 12000));
    }

    #[test]
    fn casos_de_aceptacion() {
        // 1 h y 1 min -> 2 horas.
        let r = calc(61, Modalidad::HoraFraccion, 9400);
        assert_eq!((r.horas_cobradas, r.total), (2, 18800));
        // MOTO A 61 min -> 2 h x 4.700 = 9.400.
        let r = calc(61, Modalidad::HoraFraccion, 4700);
        assert_eq!((r.horas_cobradas, r.total), (2, 9400));
        // MOTO B 3 h 30 min -> tarifa única 6.000.
        let r = calc(210, Modalidad::TarifaUnica, 6000);
        assert_eq!((r.horas_cobradas, r.total), (0, 6000));
        // MOTO B 13 h -> 12.000.
        let r = calc(13 * 60, Modalidad::TarifaUnica, 6000);
        assert_eq!((r.horas_cobradas, r.total), (0, 12000));
    }
}
