use crate::error::AppError;
use crate::models::{EstadoUsuario, Modalidad, Parqueadero, Perfil, TipoPago, TipoVehiculo};

pub fn requerido(valor: &str, campo: &str, mensaje: &str) -> Result<String, AppError> {
    let limpio = valor.trim();
    if limpio.is_empty() {
        Err(AppError::campo("CAMPO_OBLIGATORIO", mensaje, campo))
    } else {
        Ok(limpio.to_string())
    }
}

/// Mayúsculas y sin espacios (RF-03). No elimina guiones ni otros símbolos.
pub fn normalizar_placa(valor: &str) -> String {
    valor
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(|c| c.to_uppercase())
        .collect()
}

/// Valida y devuelve la placa normalizada.
pub fn validar_placa(valor: &str) -> Result<String, AppError> {
    let _ = requerido(valor, "placa", "La placa es obligatoria.")?;
    let placa = normalizar_placa(valor);
    if !(5..=8).contains(&placa.len()) || !placa.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(AppError::campo(
            "PLACA_INVALIDA",
            "La placa debe tener entre 5 y 8 caracteres alfanuméricos, sin espacios.",
            "placa",
        ));
    }
    Ok(placa)
}

/// La placa es opcional: vacía o ausente se guarda como None.
pub fn validar_placa_opcional(valor: Option<&str>) -> Result<Option<String>, AppError> {
    match valor.map(str::trim).filter(|texto| !texto.is_empty()) {
        Some(texto) => validar_placa(texto).map(Some),
        None => Ok(None),
    }
}

/// Texto de identidad para logs: placa si existe, ID si no.
pub fn identidad_vehiculo(placa: Option<&str>, codigo: &str) -> String {
    match placa.map(str::trim).filter(|texto| !texto.is_empty()) {
        Some(placa) => format!("placa {placa} (ID {codigo})"),
        None => format!("ID {codigo}"),
    }
}

/// Normaliza un ID o código de ingreso: recorta y pasa a mayúsculas.
pub fn normalizar_codigo_ingreso(valor: &str) -> String {
    valor
        .trim()
        .chars()
        .flat_map(|c| c.to_uppercase())
        .collect()
}

/// Valida un ID o código personalizado de ingreso.
pub fn validar_codigo_ingreso(valor: &str) -> Result<String, AppError> {
    let _ = requerido(valor, "codigo", "El ID o código es obligatorio.")?;
    let codigo = normalizar_codigo_ingreso(valor);
    let longitud = codigo.chars().count();
    let valido = (1..=30).contains(&longitud)
        && codigo
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-' || c == '_')
        && !codigo.starts_with("SAL-");
    if !valido {
        return Err(AppError::campo(
            "CODIGO_INVALIDO",
            "El ID o código debe tener entre 1 y 30 caracteres (A-Z, 0-9, - o _), sin espacios ni el prefijo SAL-.",
            "codigo",
        ));
    }
    Ok(codigo)
}

/// Tipos de documento aceptados (identificación local e internacional).
pub const TIPOS_DOCUMENTO: &[(&str, &str)] = &[
    ("CC", "Cédula de ciudadanía"),
    ("CE", "Cédula de extranjería"),
    ("TI", "Tarjeta de identidad"),
    ("PAS", "Pasaporte"),
    ("PEP", "Permiso Especial de Permanencia"),
    ("PPT", "Permiso por Protección Temporal"),
    ("DNI", "Documento Nacional de Identidad"),
    ("NIT", "Número de Identificación Tributaria"),
    ("OTRO", "Otro documento"),
];

/// Valida formato de correo y lo devuelve en minúsculas.
pub fn validar_email(valor: &str) -> Result<String, AppError> {
    let email = requerido(
        valor,
        "email",
        "El correo electrónico es obligatorio.",
    )?;
    let lower = email.to_lowercase();
    if !es_email_valido(&lower) {
        return Err(AppError::campo(
            "EMAIL_INVALIDO",
            "Ingrese un correo electrónico con formato válido.",
            "email",
        ));
    }
    Ok(lower)
}

/// El correo es opcional: vacío o ausente se guarda como NULL.
pub fn validar_email_opcional(valor: Option<&str>) -> Result<Option<String>, AppError> {
    match valor.map(str::trim).filter(|texto| !texto.is_empty()) {
        Some(texto) => validar_email(texto).map(Some),
        None => Ok(None),
    }
}

pub fn parse_tipo_documento(valor: &str) -> Result<String, AppError> {
    let texto = requerido(
        valor,
        "tipo_documento",
        "El tipo de documento es obligatorio.",
    )?
    .to_uppercase();
    if TIPOS_DOCUMENTO.iter().any(|(codigo, _)| *codigo == texto) {
        Ok(texto)
    } else {
        Err(AppError::campo(
            "TIPO_DOCUMENTO_INVALIDO",
            "Seleccione un tipo de documento válido.",
            "tipo_documento",
        ))
    }
}

/// Normaliza y valida el número según el tipo de documento.
/// CC, TI y NIT son numéricos; los demás admiten letras y guiones.
pub fn validar_documento(tipo_documento: &str, valor: &str) -> Result<String, AppError> {
    let limpio = requerido(valor, "numero_documento", "El número de documento es obligatorio")?;
    let numero: String = limpio
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(|c| c.to_uppercase())
        .collect();
    let numerico = matches!(tipo_documento, "CC" | "TI" | "NIT");
    if numerico {
        if numero.is_empty() || numero.len() > 20 || !numero.chars().all(|c| c.is_ascii_digit()) {
            return Err(AppError::campo(
                "DOCUMENTO_INVALIDO",
                "Para este tipo de documento el número solo admite dígitos (máximo 20).",
                "numero_documento",
            ));
        }
    } else if numero.is_empty()
        || numero.len() > 30
        || !numero
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Err(AppError::campo(
            "DOCUMENTO_INVALIDO",
            "El número de documento debe tener entre 1 y 30 caracteres alfanuméricos.",
            "numero_documento",
        ));
    }
    Ok(numero)
}

pub fn validar_nombre_completo(valor: &str) -> Result<String, AppError> {
    let nombre = requerido(
        valor,
        "nombre_completo",
        "El nombre completo es obligatorio.",
    )?;
    let longitud = nombre.chars().count();
    let valido = (2..=120).contains(&longitud)
        && nombre.chars().any(|c| c.is_alphanumeric())
        && nombre
            .chars()
            .all(|c| c.is_alphanumeric() || c.is_whitespace() || matches!(c, '\'' | '-' | '.'));
    if !valido {
        return Err(AppError::campo(
            "NOMBRE_INVALIDO",
            "Ingrese un nombre completo válido (entre 2 y 120 caracteres).",
            "nombre_completo",
        ));
    }
    Ok(nombre.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn es_email_valido(email: &str) -> bool {
    if email.len() < 5 || email.len() > 254 || email.chars().any(char::is_whitespace) {
        return false;
    }
    let mut partes = email.split('@');
    let Some(local) = partes.next() else {
        return false;
    };
    let Some(dominio) = partes.next() else {
        return false;
    };
    if partes.next().is_some() || local.is_empty() || local.len() > 64 {
        return false;
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return false;
    }
    if !local
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-'))
    {
        return false;
    }
    let etiquetas: Vec<&str> = dominio.split('.').collect();
    if etiquetas.len() < 2 {
        return false;
    }
    for etiqueta in &etiquetas {
        if etiqueta.is_empty() || etiqueta.len() > 63 {
            return false;
        }
        if etiqueta.starts_with('-') || etiqueta.ends_with('-') {
            return false;
        }
        if !etiqueta
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return false;
        }
    }
    let tld = etiquetas.last().copied().unwrap_or("");
    tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())
}

/// La cédula solo admite dígitos (sin espacios ni símbolos).
pub fn validar_cedula(valor: &str) -> Result<String, AppError> {
    let cedula = requerido(valor, "cedula", "La cédula es obligatoria.")?;
    if cedula.len() > 20 || !cedula.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::campo(
            "CEDULA_INVALIDA",
            "La cédula solo admite números.",
            "cedula",
        ));
    }
    Ok(cedula)
}

pub fn parse_tipo_vehiculo(valor: &str) -> Result<TipoVehiculo, AppError> {
    let texto = requerido(
        valor,
        "tipo_vehiculo",
        "El tipo de vehículo es obligatorio.",
    )?
    .to_uppercase();
    match texto.as_str() {
        "VEHICULO" => Ok(TipoVehiculo::Vehiculo),
        "MOTO" => Ok(TipoVehiculo::Moto),
        _ => Err(AppError::campo(
            "TIPO_VEHICULO_INVALIDO",
            "Seleccione un tipo de vehículo válido (VEHICULO o MOTO).",
            "tipo_vehiculo",
        )),
    }
}

pub fn parse_tipo_pago(valor: &str) -> Result<TipoPago, AppError> {
    let texto = requerido(
        valor,
        "tipo_pago",
        "El tipo de pago es obligatorio.",
    )?
    .to_uppercase();
    match texto.as_str() {
        "EFECTIVO" => Ok(TipoPago::Efectivo),
        "TRANSFERENCIA" => Ok(TipoPago::Transferencia),
        "DATAFONO" => Ok(TipoPago::Datafono),
        _ => Err(AppError::campo(
            "TIPO_PAGO_INVALIDO",
            "Seleccione un tipo de pago válido (EFECTIVO, TRANSFERENCIA o DATAFONO).",
            "tipo_pago",
        )),
    }
}

pub fn parse_parqueadero(valor: &str) -> Result<Parqueadero, AppError> {
    let texto = requerido(valor, "parqueadero", "El parqueadero es obligatorio.")?.to_uppercase();
    match texto.as_str() {
        "A" => Ok(Parqueadero::A),
        "B" => Ok(Parqueadero::B),
        _ => Err(AppError::campo(
            "PARQUEADERO_INVALIDO",
            "Seleccione un parqueadero válido (A o B).",
            "parqueadero",
        )),
    }
}

pub fn parse_modalidad(valor: &str) -> Result<Modalidad, AppError> {
    let texto = requerido(valor, "modalidad", "La modalidad es obligatoria.")?.to_uppercase();
    match texto.as_str() {
        "HORA_FRACCION" => Ok(Modalidad::HoraFraccion),
        "TARIFA_UNICA" => Ok(Modalidad::TarifaUnica),
        _ => Err(AppError::campo(
            "MODALIDAD_INVALIDA",
            "Seleccione una modalidad válida (HORA_FRACCION o TARIFA_UNICA).",
            "modalidad",
        )),
    }
}

pub fn parse_perfil(valor: &str) -> Result<Perfil, AppError> {
    let texto = requerido(valor, "perfil", "El perfil es obligatorio.")?.to_uppercase();
    match texto.as_str() {
        "ADMINISTRADOR" => Ok(Perfil::Administrador),
        "OPERADOR" => Ok(Perfil::Operador),
        _ => Err(AppError::campo(
            "PERFIL_INVALIDO",
            "Seleccione un perfil válido (ADMINISTRADOR u OPERADOR).",
            "perfil",
        )),
    }
}

pub fn parse_estado_usuario(valor: &str) -> Result<EstadoUsuario, AppError> {
    let texto = requerido(valor, "estado", "El estado es obligatorio.")?.to_uppercase();
    match texto.as_str() {
        "ACTIVO" => Ok(EstadoUsuario::Activo),
        "INACTIVO" => Ok(EstadoUsuario::Inactivo),
        _ => Err(AppError::campo(
            "ESTADO_INVALIDO",
            "Seleccione un estado válido (ACTIVO o INACTIVO).",
            "estado",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placas_se_normalizan_y_validan() {
        assert_eq!(validar_placa(" ab 123c ").unwrap(), "AB123C");
        assert_eq!(validar_placa("xyz987").unwrap(), "XYZ987");
        assert!(validar_placa("").is_err());
        assert!(validar_placa("AB-123").is_err());
        assert!(validar_placa("AB12").is_err());
        assert!(validar_placa("ABCDEFGHI").is_err());
    }

    #[test]
    fn correos_validos_e_invalidos() {
        assert_eq!(validar_email("  Admin@Garita.Local ").unwrap(), "admin@garita.local");
        for bueno in ["operador@parking.com", "a.b+tag@sub.dominio.co"] {
            assert!(validar_email(bueno).is_ok(), "{bueno}");
        }
        for malo in ["", "sin-arroba.com", "a@b", "a@b.c", "a b@c.com", "@b.com", "a@.com", "a@b..com"] {
            assert!(validar_email(malo).is_err(), "{malo}");
        }
    }

    #[test]
    fn cedula_solo_digitos() {
        assert_eq!(validar_cedula(" 1020334556 ").unwrap(), "1020334556");
        assert!(validar_cedula("10203A").is_err());
        assert!(validar_cedula("10 203").is_err());
        assert!(validar_cedula("").is_err());
    }
}
