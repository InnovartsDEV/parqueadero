//! Adaptador Tauri 2. Cada comando delega en `services::*`.
//!
//! Registrar en `tauri::Builder::invoke_handler`:
//! `tauri::generate_handler![ ... todos los comandos de este módulo ... ]`
//! y administrar el estado con `app.manage(BackendState::desde_archivo(&ruta)?)`.

use crate::db;
use crate::error::AppError;
use crate::models::{
    ActorOpcion, ActualizarParametroInput, ActualizarQrTextoInput, ActualizarUsuarioInput,
    ArchivoExportadoDto, CambiarEstadoUsuarioInput, CalcularSalidaInput, CatalogoDto,
    ConfiguracionDto, ConfirmarPagoInput, CorregirIngresoInput, CrearUsuarioInput,
    FiltroReporteInput, IngresoRespuesta, LogDto, MarcarEquivocadoInput, OpcionCatalogoDto,
    ParametroDto, RegistrarIngresoInput, RegistrarOperadorInput, ReporteRecaudoDto,
    ReporteVehiculosDto, SalidaConfirmacionRespuesta, SalidaPreviewRespuesta, TiqueteDto,
    UsuarioDto,
};
use crate::services::{
    auditoria, catalogo, configuracion, equivocados, ingresos, parametros, reportes, salidas,
    tiquetes, usuarios,
};
use crate::tiempo::{Reloj, RelojSistema};
use rusqlite::Connection;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::State;

pub struct BackendState {
    pub conn: Mutex<Connection>,
    pub reloj: Arc<dyn Reloj>,
}

impl BackendState {
    pub fn nuevo(conn: Connection, reloj: Arc<dyn Reloj>) -> Self {
        Self {
            conn: Mutex::new(conn),
            reloj,
        }
    }

    pub fn con_reloj_sistema(conn: Connection) -> Self {
        Self::nuevo(conn, Arc::new(RelojSistema))
    }

    /// Abre la base en disco (crea carpeta y aplica migraciones) con reloj del sistema.
    pub fn desde_archivo(ruta: &Path) -> Result<Self, AppError> {
        let conn = db::abrir_archivo(ruta)?;
        Ok(Self::con_reloj_sistema(conn))
    }
}

fn conexion<'a>(state: &'a State<'_, BackendState>) -> Result<MutexGuard<'a, Connection>, AppError> {
    state.conn.lock().map_err(|_| AppError::interno())
}

// ============================================================================
// Catálogo y selección de actor (sin inicio de sesión)
// ============================================================================

#[tauri::command(rename_all = "snake_case")]
pub fn listar_actores_disponibles(state: State<'_, BackendState>) -> Result<Vec<ActorOpcion>, AppError> {
    let conn = conexion(&state)?;
    usuarios::listar_actores_disponibles(&conn)
}

#[tauri::command(rename_all = "snake_case")]
pub fn listar_tipos_documento() -> Vec<OpcionCatalogoDto> {
    catalogo::listar_tipos_documento()
}

#[tauri::command(rename_all = "snake_case")]
pub fn obtener_catalogo(state: State<'_, BackendState>, actor_id: String) -> Result<CatalogoDto, AppError> {
    let conn = conexion(&state)?;
    catalogo::obtener_catalogo(&conn, &actor_id)
}

// ============================================================================
// Usuarios (RF-08)
// ============================================================================

#[tauri::command(rename_all = "snake_case")]
pub fn registrar_operador(
    state: State<'_, BackendState>,
    input: RegistrarOperadorInput,
) -> Result<UsuarioDto, AppError> {
    let mut conn = conexion(&state)?;
    usuarios::registrar_operador(&mut conn, state.reloj.as_ref(), input)
}

#[tauri::command(rename_all = "snake_case")]
pub fn listar_usuarios(state: State<'_, BackendState>, actor_id: String) -> Result<Vec<UsuarioDto>, AppError> {
    let conn = conexion(&state)?;
    usuarios::listar_usuarios(&conn, &actor_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn crear_usuario(
    state: State<'_, BackendState>,
    actor_id: String,
    input: CrearUsuarioInput,
) -> Result<UsuarioDto, AppError> {
    let mut conn = conexion(&state)?;
    usuarios::crear_usuario(&mut conn, state.reloj.as_ref(), &actor_id, input)
}

#[tauri::command(rename_all = "snake_case")]
pub fn actualizar_usuario(
    state: State<'_, BackendState>,
    actor_id: String,
    usuario_id: String,
    input: ActualizarUsuarioInput,
) -> Result<UsuarioDto, AppError> {
    let mut conn = conexion(&state)?;
    usuarios::actualizar_usuario(&mut conn, state.reloj.as_ref(), &actor_id, &usuario_id, input)
}

#[tauri::command(rename_all = "snake_case")]
pub fn cambiar_estado_usuario(
    state: State<'_, BackendState>,
    actor_id: String,
    usuario_id: String,
    input: CambiarEstadoUsuarioInput,
) -> Result<UsuarioDto, AppError> {
    let mut conn = conexion(&state)?;
    usuarios::cambiar_estado_usuario(&mut conn, state.reloj.as_ref(), &actor_id, &usuario_id, input)
}

// ============================================================================
// Parámetros (RF-07)
// ============================================================================

#[tauri::command(rename_all = "snake_case")]
pub fn listar_parametros(state: State<'_, BackendState>, actor_id: String) -> Result<Vec<ParametroDto>, AppError> {
    let conn = conexion(&state)?;
    parametros::listar_parametros(&conn, &actor_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn actualizar_parametro(
    state: State<'_, BackendState>,
    actor_id: String,
    input: ActualizarParametroInput,
) -> Result<ParametroDto, AppError> {
    let mut conn = conexion(&state)?;
    parametros::actualizar_parametro(&mut conn, state.reloj.as_ref(), &actor_id, input)
}

#[tauri::command(rename_all = "snake_case")]
pub fn obtener_configuracion(
    state: State<'_, BackendState>,
    actor_id: String,
) -> Result<ConfiguracionDto, AppError> {
    let conn = conexion(&state)?;
    configuracion::obtener_configuracion(&conn, &actor_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn actualizar_qr_texto(
    state: State<'_, BackendState>,
    actor_id: String,
    input: ActualizarQrTextoInput,
) -> Result<ConfiguracionDto, AppError> {
    let mut conn = conexion(&state)?;
    configuracion::actualizar_qr_texto(&mut conn, state.reloj.as_ref(), &actor_id, input)
}

// ============================================================================
// Ingresos y salidas (RF-03 a RF-06, RF-09)
// ============================================================================

#[tauri::command(rename_all = "snake_case")]
pub fn registrar_ingreso(
    state: State<'_, BackendState>,
    actor_id: String,
    input: RegistrarIngresoInput,
) -> Result<IngresoRespuesta, AppError> {
    let mut conn = conexion(&state)?;
    ingresos::registrar_ingreso(&mut conn, state.reloj.as_ref(), &actor_id, input)
}

#[tauri::command(rename_all = "snake_case")]
pub fn calcular_salida(
    state: State<'_, BackendState>,
    actor_id: String,
    input: CalcularSalidaInput,
) -> Result<SalidaPreviewRespuesta, AppError> {
    let mut conn = conexion(&state)?;
    salidas::calcular_salida(&mut conn, state.reloj.as_ref(), &actor_id, input)
}

#[tauri::command(rename_all = "snake_case")]
pub fn confirmar_pago_y_salida(
    state: State<'_, BackendState>,
    actor_id: String,
    input: ConfirmarPagoInput,
) -> Result<SalidaConfirmacionRespuesta, AppError> {
    let mut conn = conexion(&state)?;
    salidas::confirmar_pago_y_salida(&mut conn, state.reloj.as_ref(), &actor_id, input)
}

#[tauri::command(rename_all = "snake_case")]
pub fn obtener_tiquete_ingreso(
    state: State<'_, BackendState>,
    actor_id: String,
    ingreso_id: String,
) -> Result<IngresoRespuesta, AppError> {
    let conn = conexion(&state)?;
    ingresos::obtener_tiquete_ingreso(&conn, &actor_id, &ingreso_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn obtener_tiquete_salida(
    state: State<'_, BackendState>,
    actor_id: String,
    salida_id: String,
) -> Result<SalidaConfirmacionRespuesta, AppError> {
    let conn = conexion(&state)?;
    salidas::obtener_tiquete_salida(&conn, &actor_id, &salida_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn marcar_tiquete_impreso(
    state: State<'_, BackendState>,
    actor_id: String,
    tiquete_id: String,
) -> Result<TiqueteDto, AppError> {
    let mut conn = conexion(&state)?;
    tiquetes::marcar_tiquete_impreso(&mut conn, state.reloj.as_ref(), &actor_id, &tiquete_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn registrar_reimpresion_tiquete(
    state: State<'_, BackendState>,
    actor_id: String,
    tiquete_id: String,
) -> Result<(), AppError> {
    let mut conn = conexion(&state)?;
    tiquetes::registrar_reimpresion_tiquete(&mut conn, state.reloj.as_ref(), &actor_id, &tiquete_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn marcar_ingreso_equivocado(
    state: State<'_, BackendState>,
    actor_id: String,
    ingreso_id: String,
    input: MarcarEquivocadoInput,
) -> Result<(), AppError> {
    let mut conn = conexion(&state)?;
    equivocados::marcar_ingreso_equivocado(
        &mut conn,
        state.reloj.as_ref(),
        &actor_id,
        &ingreso_id,
        input,
    )
}

#[tauri::command(rename_all = "snake_case")]
pub fn corregir_ingreso(
    state: State<'_, BackendState>,
    actor_id: String,
    ingreso_id: String,
    input: CorregirIngresoInput,
) -> Result<(), AppError> {
    let mut conn = conexion(&state)?;
    equivocados::corregir_ingreso(
        &mut conn,
        state.reloj.as_ref(),
        &actor_id,
        &ingreso_id,
        input,
    )
}

#[tauri::command(rename_all = "snake_case")]
pub fn marcar_salida_equivocada(
    state: State<'_, BackendState>,
    actor_id: String,
    salida_id: String,
    input: MarcarEquivocadoInput,
) -> Result<(), AppError> {
    let mut conn = conexion(&state)?;
    equivocados::marcar_salida_equivocada(
        &mut conn,
        state.reloj.as_ref(),
        &actor_id,
        &salida_id,
        input,
    )
}

// ============================================================================
// Log y reportes (RF-10 / RF-11)
// ============================================================================

#[tauri::command(rename_all = "snake_case")]
pub fn consultar_log(state: State<'_, BackendState>, actor_id: String) -> Result<Vec<LogDto>, AppError> {
    let mut conn = conexion(&state)?;
    auditoria::consultar_log(&mut conn, state.reloj.as_ref(), &actor_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn listar_logs(state: State<'_, BackendState>, actor_id: String) -> Result<Vec<LogDto>, AppError> {
    let mut conn = conexion(&state)?;
    auditoria::listar_logs(&mut conn, state.reloj.as_ref(), &actor_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn generar_reporte_recaudo(
    state: State<'_, BackendState>,
    actor_id: String,
    filtros: FiltroReporteInput,
) -> Result<ReporteRecaudoDto, AppError> {
    let mut conn = conexion(&state)?;
    reportes::generar_reporte_recaudo(&mut conn, state.reloj.as_ref(), &actor_id, filtros)
}

#[tauri::command(rename_all = "snake_case")]
pub fn generar_reporte_vehiculos(
    state: State<'_, BackendState>,
    actor_id: String,
    filtros: FiltroReporteInput,
) -> Result<ReporteVehiculosDto, AppError> {
    let mut conn = conexion(&state)?;
    reportes::generar_reporte_vehiculos(&mut conn, state.reloj.as_ref(), &actor_id, filtros)
}

#[tauri::command(rename_all = "snake_case")]
pub fn exportar_reporte_recaudo(
    state: State<'_, BackendState>,
    actor_id: String,
    filtros: FiltroReporteInput,
) -> Result<ArchivoExportadoDto, AppError> {
    let mut conn = conexion(&state)?;
    reportes::exportar_reporte_recaudo(&mut conn, state.reloj.as_ref(), &actor_id, filtros)
}

#[tauri::command(rename_all = "snake_case")]
pub fn exportar_reporte_vehiculos(
    state: State<'_, BackendState>,
    actor_id: String,
    filtros: FiltroReporteInput,
) -> Result<ArchivoExportadoDto, AppError> {
    let mut conn = conexion(&state)?;
    reportes::exportar_reporte_vehiculos(&mut conn, state.reloj.as_ref(), &actor_id, filtros)
}
