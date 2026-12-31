//! Garita · backend para Tauri
//!
//! Capa de servicios y validaciones del parqueadero. Se puede usar como librería
//! Rust (pruebas, CLI) o exponer sus comandos a Tauri con la feature `tauri`.

pub mod actor;
pub mod audit;
pub mod db;
pub mod error;
pub mod ids;
pub mod models;
pub mod pricing;
pub mod services;
pub mod tiempo;
pub mod validation;

#[cfg(feature = "tauri")]
pub mod tauri_commands;

pub use error::AppError;
pub use tiempo::{Reloj, RelojSistema};
