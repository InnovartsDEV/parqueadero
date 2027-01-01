use serde::{Deserialize, Serialize};

// ============================================================================
// Enumeraciones del dominio (se serializan en MAYÚSCULAS para el frontend)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TipoVehiculo {
    #[serde(rename = "VEHICULO")]
    Vehiculo,
    #[serde(rename = "MOTO")]
    Moto,
}

impl TipoVehiculo {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Vehiculo => "VEHICULO",
            Self::Moto => "MOTO",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Parqueadero {
    #[serde(rename = "A")]
    A,
    #[serde(rename = "B")]
    B,
}

impl Parqueadero {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Modalidad {
    HoraFraccion,
    TarifaUnica,
}

impl Modalidad {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HoraFraccion => "HORA_FRACCION",
            Self::TarifaUnica => "TARIFA_UNICA",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TipoPago {
    Efectivo,
    Transferencia,
    Datafono,
}

impl TipoPago {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Efectivo => "EFECTIVO",
            Self::Transferencia => "TRANSFERENCIA",
            Self::Datafono => "DATAFONO",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Perfil {
    Administrador,
    Operador,
}

impl Perfil {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Administrador => "ADMINISTRADOR",
            Self::Operador => "OPERADOR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EstadoUsuario {
    Activo,
    Inactivo,
}

impl EstadoUsuario {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Activo => "ACTIVO",
            Self::Inactivo => "INACTIVO",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EstadoTiquete {
    Pendiente,
    Impreso,
}

impl EstadoTiquete {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pendiente => "PENDIENTE",
            Self::Impreso => "IMPRESO",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TipoTiquete {
    Ingreso,
    Salida,
}

impl TipoTiquete {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ingreso => "INGRESO",
            Self::Salida => "SALIDA",
        }
    }
}

// ============================================================================
// Actor autenticado por selección local (sin inicio de sesión)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Actor {
    pub id: String,
    pub tipo_documento: String,
    pub nombre_completo: String,
    pub email: String,
    pub cedula: String,
    pub perfil: Perfil,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsuarioRef {
    pub id: String,
    pub tipo_documento: String,
    pub nombre_completo: String,
    pub email: String,
    pub cedula: String,
    pub perfil: Perfil,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActorOpcion {
    pub id: String,
    pub tipo_documento: String,
    pub nombre_completo: String,
    pub email: String,
    pub cedula: String,
    pub perfil: Perfil,
}

// ============================================================================
// Usuarios
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsuarioDto {
    pub id: String,
    pub tipo_documento: String,
    pub nombre_completo: String,
    pub email: String,
    pub cedula: String,
    pub perfil: Perfil,
    pub estado: EstadoUsuario,
    pub creado_en: String,
    pub actualizado_en: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CrearUsuarioInput {
    #[serde(default)]
    pub email: Option<String>,
    pub tipo_documento: String,
    pub nombre_completo: String,
    pub cedula: String,
    pub perfil: String,
    #[serde(default)]
    pub estado: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegistrarOperadorInput {
    pub tipo_documento: String,
    pub numero_documento: String,
    pub nombre_completo: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActualizarUsuarioInput {
    #[serde(default)]
    pub email: Option<String>,
    pub tipo_documento: String,
    pub nombre_completo: String,
    pub cedula: String,
    pub perfil: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CambiarEstadoUsuarioInput {
    pub estado: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MarcarEquivocadoInput {
    pub motivo: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CorregirIngresoInput {
    #[serde(default)]
    pub motivo: Option<String>,
    #[serde(default)]
    pub placa: Option<String>,
    #[serde(default)]
    pub tipo_vehiculo: Option<String>,
    #[serde(default)]
    pub parqueadero: Option<String>,
}

// ============================================================================
// Parámetros (tarifas)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParametroDto {
    pub parqueadero: Parqueadero,
    pub tipo_vehiculo: TipoVehiculo,
    pub modalidad: Modalidad,
    pub valor: i64,
    pub actualizado_en: String,
    pub actualizado_por: Option<UsuarioRef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActualizarParametroInput {
    pub parqueadero: String,
    pub tipo_vehiculo: String,
    pub modalidad: String,
    pub valor: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfiguracionDto {
    pub qr_texto: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActualizarQrTextoInput {
    pub qr_texto: String,
}

// ============================================================================
// Ingresos (RF-03 / RF-09)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IngresoDto {
    pub id: String,
    pub codigo: String,
    pub placa: Option<String>,
    pub tipo_vehiculo: TipoVehiculo,
    pub parqueadero: Parqueadero,
    pub ingreso_en: String,
    pub registrado_por: UsuarioRef,
    pub tiquete_id: String,
    pub tiquete_impreso: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegistrarIngresoInput {
    #[serde(default)]
    pub placa: Option<String>,
    #[serde(default)]
    pub codigo: Option<String>,
    pub tipo_vehiculo: String,
    pub parqueadero: String,
    #[serde(default)]
    pub ingreso_en: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngresoRespuesta {
    pub ingreso: IngresoDto,
    pub tiquete: TiqueteDto,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alerta_ingreso_abierto: Option<String>,
}

// ============================================================================
// Tiquetes (RF-06 / RF-09)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TiqueteDto {
    pub id: String,
    pub codigo: String,
    pub tipo: TipoTiquete,
    pub ingreso_id: String,
    pub salida_id: Option<String>,
    pub estado: EstadoTiquete,
    pub contenido: String,
    pub creado_en: String,
    pub impreso_en: Option<String>,
    pub impreso_por: Option<UsuarioRef>,
}

// ============================================================================
// Salidas (RF-04 / RF-05 / RF-06)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalculoSalidaDto {
    pub ingreso: IngresoDto,
    pub salida_en: String,
    pub segundos_permanencia: i64,
    pub minutos_permanencia: i64,
    pub permanencia_texto: String,
    pub modalidad: Modalidad,
    pub valor_tarifa: i64,
    pub horas_cobradas: i64,
    pub total: i64,
    pub cobra: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalidaPreviewRespuesta {
    pub requiere_seleccion: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mensaje: Option<String>,
    pub opciones: Vec<IngresoDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculo: Option<CalculoSalidaDto>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CalcularSalidaInput {
    pub identificador: String,
    pub confirmar_identificador: String,
    #[serde(default)]
    pub ingreso_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SalidaDto {
    pub id: String,
    pub codigo: String,
    pub ingreso_id: String,
    pub codigo_ingreso: String,
    pub placa: Option<String>,
    pub tipo_vehiculo: TipoVehiculo,
    pub parqueadero: Parqueadero,
    pub ingreso_en: String,
    pub salida_en: String,
    pub segundos_permanencia: i64,
    pub minutos_permanencia: i64,
    pub permanencia_texto: String,
    pub modalidad: Modalidad,
    pub valor_tarifa: i64,
    pub horas_cobradas: i64,
    pub total: i64,
    pub tipo_pago: TipoPago,
    pub factura_electronica: bool,
    pub factura_identificacion: Option<String>,
    pub factura_correo: Option<String>,
    pub registrado_por: UsuarioRef,
    pub tiquete_id: String,
    pub tiquete_impreso: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConfirmarPagoInput {
    pub ingreso_id: Option<String>,
    pub pago_recibido: bool,
    #[serde(default)]
    pub tipo_pago: Option<String>,
    #[serde(default)]
    pub factura_electronica: bool,
    #[serde(default)]
    pub factura_identificacion: Option<String>,
    #[serde(default)]
    pub factura_correo: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalidaConfirmacionRespuesta {
    pub registrada: bool,
    pub mensaje: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salida: Option<SalidaDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiquete: Option<TiqueteDto>,
}

// ============================================================================
// Log de auditoría (RF-02 / RF-10)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogDto {
    pub id: String,
    pub usuario_id: String,
    pub usuario_nombre: String,
    pub usuario_tipo_documento: String,
    pub usuario_email: String,
    pub usuario_cedula: String,
    pub fecha_hora: String,
    pub accion: String,
    pub ubicacion: String,
    pub detalle: String,
}

// ============================================================================
// Reportes (RF-11)
// ============================================================================

#[derive(Debug, Clone, Default, Deserialize)]
pub struct FiltroReporteInput {
    #[serde(default)]
    pub desde: Option<String>,
    #[serde(default)]
    pub hasta: Option<String>,
    #[serde(default)]
    pub parqueadero: Option<String>,
    #[serde(default)]
    pub tipo_vehiculo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiltroAplicadoDto {
    pub desde: Option<String>,
    pub hasta: Option<String>,
    pub parqueadero: Option<Parqueadero>,
    pub tipo_vehiculo: Option<TipoVehiculo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SalidaRecaudoDto {
    pub salida_id: String,
    pub codigo_salida: String,
    pub codigo_ingreso: String,
    pub fecha_salida: String,
    pub hora_salida: String,
    pub ingreso_en: String,
    pub permanencia_texto: String,
    pub placa: Option<String>,
    pub tipo_vehiculo: TipoVehiculo,
    pub parqueadero: Parqueadero,
    pub modalidad: Modalidad,
    pub horas_cobradas: i64,
    pub valor_tarifa: i64,
    pub total: i64,
    pub tipo_pago: TipoPago,
    pub factura_electronica: bool,
    pub factura_identificacion: Option<String>,
    pub factura_correo: Option<String>,
    pub usuario_correo: String,
    pub usuario_cedula: String,
    pub usuario_nombre: String,
    pub usuario_ingreso_nombre: String,
    pub usuario_ingreso_cedula: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReporteRecaudoDto {
    pub filtros: FiltroAplicadoDto,
    pub total_recaudado: i64,
    pub cantidad_salidas: i64,
    pub salidas: Vec<SalidaRecaudoDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VehiculoReporteDto {
    pub ingreso_id: String,
    pub codigo_ingreso: String,
    pub codigo_salida: Option<String>,
    pub placa: Option<String>,
    pub tipo_vehiculo: TipoVehiculo,
    pub parqueadero: Parqueadero,
    pub ingreso_en: String,
    pub salida_en: Option<String>,
    pub estado: String,
    pub modalidad: Option<Modalidad>,
    pub horas_cobradas: Option<i64>,
    pub valor_tarifa: Option<i64>,
    pub total: Option<i64>,
    pub usuario_ingreso_correo: String,
    pub usuario_ingreso_cedula: String,
    pub usuario_salida_correo: Option<String>,
    pub usuario_salida_cedula: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReporteVehiculosDto {
    pub filtros: FiltroAplicadoDto,
    pub total_vehiculos: i64,
    pub en_patio: i64,
    pub finalizados: i64,
    pub vehiculos: Vec<VehiculoReporteDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchivoExportadoDto {
    pub nombre_archivo: String,
    pub contenido: String,
    pub mime: String,
    pub total_registros: i64,
}

// ============================================================================
// Catálogo para el frontend
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpcionCatalogoDto {
    pub valor: String,
    pub etiqueta: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogoDto {
    pub parques: Vec<OpcionCatalogoDto>,
    pub tipos_vehiculo: Vec<OpcionCatalogoDto>,
    pub tipos_documento: Vec<OpcionCatalogoDto>,
    pub perfiles: Vec<OpcionCatalogoDto>,
    pub estados_usuario: Vec<OpcionCatalogoDto>,
    pub modalidades: Vec<OpcionCatalogoDto>,
}
