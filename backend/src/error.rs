use serde::Serialize;
use std::fmt;

/// Error uniforme para los servicios y para los comandos Tauri.
/// El frontend recibe `{ codigo, mensaje, campo? }`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AppError {
    pub codigo: String,
    pub mensaje: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campo: Option<String>,
}

impl AppError {
    pub fn nuevo(codigo: &str, mensaje: impl Into<String>) -> Self {
        Self {
            codigo: codigo.to_string(),
            mensaje: mensaje.into(),
            campo: None,
        }
    }

    pub fn campo(codigo: &str, mensaje: impl Into<String>, campo: &str) -> Self {
        Self {
            codigo: codigo.to_string(),
            mensaje: mensaje.into(),
            campo: Some(campo.to_string()),
        }
    }

    pub fn con_campo(mut self, campo: &str) -> Self {
        self.campo = Some(campo.to_string());
        self
    }

    pub fn interno() -> Self {
        Self::nuevo(
            "ERROR_INTERNO",
            "Ocurrió un error interno al procesar la solicitud.",
        )
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.mensaje, self.codigo)
    }
}

impl std::error::Error for AppError {}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        eprintln!("[garita_backend] error SQLite: {error}");
        Self::interno()
    }
}
