use chrono::{Duration, NaiveDateTime};
use garita_backend::db;
use garita_backend::ids::ADMIN_ID_INICIAL;
use garita_backend::models::*;
use garita_backend::services::{
    auditoria, catalogo, equivocados, ingresos, parametros, reportes, salidas, tiquetes, usuarios,
};
use garita_backend::{AppError, Reloj};
use rusqlite::{params, Connection};
use std::collections::HashSet;
use std::sync::Mutex;

const ADMIN: &str = ADMIN_ID_INICIAL;

struct RelojFijo {
    momento: Mutex<NaiveDateTime>,
}

impl RelojFijo {
    fn nuevo(texto: &str) -> Self {
        let momento = NaiveDateTime::parse_from_str(texto, "%Y-%m-%d %H:%M:%S").unwrap();
        Self {
            momento: Mutex::new(momento),
        }
    }

    fn fijar(&self, texto: &str) {
        *self.momento.lock().unwrap() =
            NaiveDateTime::parse_from_str(texto, "%Y-%m-%d %H:%M:%S").unwrap();
    }

    fn avanzar(&self, segundos: i64) {
        *self.momento.lock().unwrap() += Duration::seconds(segundos);
    }

    fn avanzar_min(&self, minutos: i64) {
        self.avanzar(minutos * 60);
    }
}

impl Reloj for RelojFijo {
    fn ahora(&self) -> NaiveDateTime {
        *self.momento.lock().unwrap()
    }
}

fn entorno() -> (Connection, RelojFijo) {
    (
        db::abrir_en_memoria().unwrap(),
        RelojFijo::nuevo("2026-12-30 08:00:00"),
    )
}

fn crear_usuario(
    conn: &mut Connection,
    reloj: &RelojFijo,
    actor_id: &str,
    email: &str,
    cedula: &str,
    perfil: &str,
) -> UsuarioDto {
    usuarios::crear_usuario(
        conn,
        reloj,
        actor_id,
        CrearUsuarioInput {
            email: Some(email.to_string()),
            tipo_documento: "CC".to_string(),
            nombre_completo: format!("Usuario {cedula}"),
            cedula: cedula.to_string(),
            perfil: perfil.to_string(),
            estado: Some("ACTIVO".to_string()),
        },
    )
    .unwrap()
}

fn crear_operador(conn: &mut Connection, reloj: &RelojFijo) -> String {
    crear_usuario(conn, reloj, ADMIN, "operador@garita.local", "1010101010", "OPERADOR").id
}

fn input_ingreso(placa: &str, tipo: &str, parque: &str) -> RegistrarIngresoInput {
    RegistrarIngresoInput {
        codigo: None,
        placa: Some(placa.to_string()),
        tipo_vehiculo: tipo.to_string(),
        parqueadero: parque.to_string(),
        ingreso_en: None,
    }
}

fn registrar(
    conn: &mut Connection,
    reloj: &RelojFijo,
    actor_id: &str,
    placa: &str,
    tipo: &str,
    parque: &str,
) -> IngresoRespuesta {
    ingresos::registrar_ingreso(conn, reloj, actor_id, input_ingreso(placa, tipo, parque)).unwrap()
}

fn calcular(
    conn: &mut Connection,
    reloj: &RelojFijo,
    actor_id: &str,
    placa: &str,
    ingreso_id: Option<&str>,
) -> SalidaPreviewRespuesta {
    salidas::calcular_salida(
        conn,
        reloj,
        actor_id,
        CalcularSalidaInput {
            identificador: placa.to_string(),
            confirmar_identificador: placa.to_string(),
            ingreso_id: ingreso_id.map(str::to_string),
        },
    )
    .unwrap()
}

fn confirmar(
    conn: &mut Connection,
    reloj: &RelojFijo,
    actor_id: &str,
    ingreso_id: impl AsRef<str>,
    pago_recibido: bool,
) -> SalidaConfirmacionRespuesta {
    salidas::confirmar_pago_y_salida(
        conn,
        reloj,
        actor_id,
        ConfirmarPagoInput {
            ingreso_id: Some(ingreso_id.as_ref().to_string()),
            pago_recibido,
            tipo_pago: Some("EFECTIVO".to_string()),
            factura_electronica: false,
            factura_identificacion: None,
            factura_correo: None,
        },
    )
    .unwrap()
}

fn error_de<T: std::fmt::Debug>(resultado: Result<T, AppError>) -> AppError {
    match resultado {
        Ok(valor) => panic!("se esperaba error, pero devolvió {valor:?}"),
        Err(error) => error,
    }
}

fn es_uuid(texto: &str) -> bool {
    texto.len() == 36
        && texto == texto.to_lowercase()
        && texto.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
        && texto.as_bytes().iter().enumerate().filter(|(_, c)| **c == b'-').count() == 4
        && [8, 13, 18, 23].iter().all(|i| texto.as_bytes()[*i] == b'-')
}

#[allow(clippy::too_many_arguments)]
fn insertar_salida_cruda(
    conn: &Connection,
    id: &str,
    codigo: &str,
    ingreso_id: &str,
    salida_en: &str,
    modalidad: &str,
    valor_tarifa: i64,
    segundos: i64,
    minutos: i64,
    horas: i64,
    total: i64,
) -> Result<usize, rusqlite::Error> {
    conn.execute(
        "INSERT INTO salidas
           (id, codigo, ingreso_id, salida_en, registrado_por, modalidad, valor_tarifa,
            segundos_permanencia, minutos_permanencia, horas_cobradas, total, creado_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?4)",
        params![
            id, codigo, ingreso_id, salida_en, ADMIN, modalidad, valor_tarifa, segundos, minutos,
            horas, total
        ],
    )
}

fn contar(conn: &Connection, tabla: &str) -> i64 {
    conn.query_row(&format!("SELECT COUNT(*) FROM {tabla}"), [], |fila| fila.get(0))
        .unwrap()
}

fn acciones_log(conn: &Connection) -> Vec<String> {
    let mut stmt = conn
        .prepare("SELECT accion FROM log_auditoria ORDER BY id")
        .unwrap();
    stmt.query_map([], |fila| fila.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

// ============================================================================
// Catálogo y parámetros iniciales
// ============================================================================

#[test]
fn catalogo_inicial_y_parametros() {
    let (mut conn, reloj) = entorno();
    let actores = usuarios::listar_actores_disponibles(&conn).unwrap();
    assert_eq!(actores.len(), 1);
    assert_eq!(actores[0].id, ADMIN);
    assert_eq!(actores[0].perfil, Perfil::Administrador);

    let catalogo = catalogo::obtener_catalogo(&conn, ADMIN).unwrap();
    let parques: Vec<&str> = catalogo.parques.iter().map(|p| p.valor.as_str()).collect();
    assert_eq!(parques, vec!["A", "B"]);
    let tipos: Vec<&str> = catalogo
        .tipos_vehiculo
        .iter()
        .map(|p| p.valor.as_str())
        .collect();
    assert_eq!(tipos, vec!["VEHICULO", "MOTO"]);

    let parametros = parametros::listar_parametros(&conn, ADMIN).unwrap();
    assert_eq!(parametros.len(), 4);
    let resumen: Vec<(Parqueadero, TipoVehiculo, Modalidad, i64)> = parametros
        .iter()
        .map(|p| (p.parqueadero, p.tipo_vehiculo, p.modalidad, p.valor))
        .collect();
    assert_eq!(
        resumen,
        vec![
            (Parqueadero::A, TipoVehiculo::Vehiculo, Modalidad::HoraFraccion, 9400),
            (Parqueadero::A, TipoVehiculo::Moto, Modalidad::HoraFraccion, 4700),
            (Parqueadero::B, TipoVehiculo::Vehiculo, Modalidad::HoraFraccion, 9400),
            (Parqueadero::B, TipoVehiculo::Moto, Modalidad::TarifaUnica, 6000),
        ]
    );

    // Un actor inexistente o inactivo no puede usar el catálogo.
    let error = error_de(catalogo::obtener_catalogo(&conn, "00000000-0000-4000-8000-000000000099"));
    assert_eq!(error.codigo, "USUARIO_NO_ENCONTRADO");

    // Actualizar un parámetro sin cambios no genera log.
    let antes = contar(&conn, "log_auditoria");
    let igual = parametros::actualizar_parametro(
        &mut conn,
        &reloj,
        ADMIN,
        ActualizarParametroInput {
            parqueadero: "A".into(),
            tipo_vehiculo: "MOTO".into(),
            modalidad: "HORA_FRACCION".into(),
            valor: Some(4700),
        },
    )
    .unwrap();
    assert_eq!(igual.valor, 4700);
    assert_eq!(contar(&conn, "log_auditoria"), antes);
}

// ============================================================================
// RF-08: usuarios, roles y estado
// ============================================================================

#[test]
fn usuarios_validaciones_roles_y_estado() {
    let (mut conn, reloj) = entorno();

    let operador = crear_usuario(
        &mut conn,
        &reloj,
        ADMIN,
        "  Operador@Garita.Local ",
        "1010101010",
        "operador",
    );
    assert_eq!(operador.email, "operador@garita.local");
    assert_eq!(operador.perfil, Perfil::Operador);
    assert_eq!(operador.estado, EstadoUsuario::Activo);
    let log = conn
        .query_row(
            "SELECT accion, usuario_email, usuario_cedula, detalle FROM log_auditoria ORDER BY id DESC LIMIT 1",
            [],
            |fila| {
                Ok((
                    fila.get::<_, String>(0)?,
                    fila.get::<_, String>(1)?,
                    fila.get::<_, String>(2)?,
                    fila.get::<_, String>(3)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(log.0, "USUARIO_CREADO");
    assert_eq!(log.1, "admin@garita.local");
    assert_eq!(log.2, "1000000000");
    assert!(log.3.contains("operador@garita.local"));

    // Duplicados y formatos.
    let dup_email = error_de(usuarios::crear_usuario(
        &mut conn,
        &reloj,
        ADMIN,
        CrearUsuarioInput {
            email: Some("OPERADOR@garita.local".into()),
            tipo_documento: "CC".into(),
            nombre_completo: "Operador Duplicado".into(),
            cedula: "2020202020".into(),
            perfil: "OPERADOR".into(),
            estado: Some("ACTIVO".into()),
        },
    ));
    assert_eq!((dup_email.codigo.as_str(), dup_email.campo.as_deref()), ("EMAIL_DUPLICADO", Some("email")));

    let dup_cedula = error_de(usuarios::crear_usuario(
        &mut conn,
        &reloj,
        ADMIN,
        CrearUsuarioInput {
            email: Some("otro@garita.local".into()),
            tipo_documento: "CC".into(),
            nombre_completo: "Otro Operador".into(),
            cedula: "1010101010".into(),
            perfil: "OPERADOR".into(),
            estado: Some("ACTIVO".into()),
        },
    ));
    assert_eq!((dup_cedula.codigo.as_str(), dup_cedula.campo.as_deref()), ("DOCUMENTO_DUPLICADO", Some("numero_documento")));

    let mal_email = error_de(usuarios::crear_usuario(
        &mut conn,
        &reloj,
        ADMIN,
        CrearUsuarioInput {
            email: Some("correo-malo".into()),
            tipo_documento: "CC".into(),
            nombre_completo: "Correo Malo".into(),
            cedula: "3030303030".into(),
            perfil: "OPERADOR".into(),
            estado: Some("ACTIVO".into()),
        },
    ));
    assert_eq!((mal_email.codigo.as_str(), mal_email.campo.as_deref()), ("EMAIL_INVALIDO", Some("email")));

    let mala_cedula = error_de(usuarios::crear_usuario(
        &mut conn,
        &reloj,
        ADMIN,
        CrearUsuarioInput {
            email: Some("bueno@garita.local".into()),
            tipo_documento: "CC".into(),
            nombre_completo: "Documento Malo".into(),
            cedula: "12AB".into(),
            perfil: "OPERADOR".into(),
            estado: Some("ACTIVO".into()),
        },
    ));
    assert_eq!((mala_cedula.codigo.as_str(), mala_cedula.campo.as_deref()), ("DOCUMENTO_INVALIDO", Some("numero_documento")));

    let mal_perfil = error_de(usuarios::crear_usuario(
        &mut conn,
        &reloj,
        ADMIN,
        CrearUsuarioInput {
            email: Some("bueno@garita.local".into()),
            tipo_documento: "CC".into(),
            nombre_completo: "Perfil Malo".into(),
            cedula: "3030303030".into(),
            perfil: "SUPERVISOR".into(),
            estado: Some("ACTIVO".into()),
        },
    ));
    assert_eq!(mal_perfil.codigo, "PERFIL_INVALIDO");

    let sin_estado = error_de(usuarios::crear_usuario(
        &mut conn,
        &reloj,
        ADMIN,
        CrearUsuarioInput {
            email: Some("bueno@garita.local".into()),
            tipo_documento: "CC".into(),
            nombre_completo: "Sin Estado".into(),
            cedula: "3030303030".into(),
            perfil: "OPERADOR".into(),
            estado: None,
        },
    ));
    assert_eq!(
        (sin_estado.codigo.as_str(), sin_estado.campo.as_deref()),
        ("CAMPO_OBLIGATORIO", Some("estado"))
    );

    // Permisos: operador no administra usuarios, parámetros ni log.
    let negado = error_de(usuarios::listar_usuarios(&conn, &operador.id));
    assert_eq!(negado.codigo, "NO_AUTORIZADO");
    // El operador puede consultar las tarifas vigentes para mostrarlas al registrar,
    // pero no modificarlas.
    let visibles = parametros::listar_parametros(&conn, &operador.id).unwrap();
    assert_eq!(visibles.len(), 4);
    let negado = error_de(parametros::actualizar_parametro(
        &mut conn,
        &reloj,
        &operador.id,
        ActualizarParametroInput {
            parqueadero: "A".into(),
            tipo_vehiculo: "MOTO".into(),
            modalidad: "HORA_FRACCION".into(),
            valor: Some(5000),
        },
    ));
    assert_eq!(negado.codigo, "NO_AUTORIZADO");
    let negado = error_de(auditoria::consultar_log(&mut conn, &reloj, &operador.id));
    assert_eq!(negado.codigo, "NO_AUTORIZADO");
    let negado = error_de(usuarios::crear_usuario(
        &mut conn,
        &reloj,
        &operador.id,
        CrearUsuarioInput {
            email: Some("nuevo@garita.local".into()),
            tipo_documento: "CC".into(),
            nombre_completo: "Nuevo Operador".into(),
            cedula: "4040404040".into(),
            perfil: "OPERADOR".into(),
            estado: Some("ACTIVO".into()),
        },
    ));
    assert_eq!(negado.codigo, "NO_AUTORIZADO");

    // Editar usuario (CA-25) y validar duplicado contra otro usuario.
    let editado = usuarios::actualizar_usuario(
        &mut conn,
        &reloj,
        ADMIN,
        &operador.id,
        ActualizarUsuarioInput {
            email: Some("operador2@garita.local".into()),
            tipo_documento: "CC".into(),
            nombre_completo: "Operador Editado".into(),
            cedula: "1010101011".into(),
            perfil: "ADMINISTRADOR".into(),
        },
    )
    .unwrap();
    assert_eq!(editado.email, "operador2@garita.local");
    assert_eq!(editado.cedula, "1010101011");
    assert_eq!(editado.perfil, Perfil::Administrador);
    assert_eq!(acciones_log(&conn).iter().filter(|a| *a == "USUARIO_EDITADO").count(), 1);

    // Inactivar (CA-26): no puede operar y desaparece de actores disponibles.
    let inactivo = usuarios::cambiar_estado_usuario(
        &mut conn,
        &reloj,
        ADMIN,
        &operador.id,
        CambiarEstadoUsuarioInput {
            estado: "INACTIVO".into(),
        },
    )
    .unwrap();
    assert_eq!(inactivo.estado, EstadoUsuario::Inactivo);
    assert_eq!(usuarios::listar_actores_disponibles(&conn).unwrap().len(), 1);
    let bloqueado = error_de(ingresos::registrar_ingreso(
        &mut conn,
        &reloj,
        &operador.id,
        input_ingreso("ABC123", "VEHICULO", "A"),
    ));
    assert_eq!(bloqueado.codigo, "USUARIO_INACTIVO");
    assert_eq!(bloqueado.mensaje, "Usuario inactivo");
    assert_eq!(contar(&conn, "ingresos"), 0);
    assert!(acciones_log(&conn).iter().any(|a| a == "USUARIO_INACTIVADO"));

    // Reactivar: vuelve a poder operar.
    let activo = usuarios::cambiar_estado_usuario(
        &mut conn,
        &reloj,
        ADMIN,
        &operador.id,
        CambiarEstadoUsuarioInput {
            estado: "ACTIVO".into(),
        },
    )
    .unwrap();
    assert_eq!(activo.estado, EstadoUsuario::Activo);
    assert!(acciones_log(&conn).iter().any(|a| a == "USUARIO_REACTIVADO"));
    let respuesta = registrar(&mut conn, &reloj, &operador.id, "ABC123", "VEHICULO", "A");
    assert_eq!(respuesta.ingreso.registrado_por.id, operador.id);
    assert_eq!(respuesta.ingreso.registrado_por.email, "operador2@garita.local");
    assert_eq!(respuesta.ingreso.registrado_por.perfil, Perfil::Administrador);
}

// ============================================================================
// RF-07: parámetros, log y aplicación de la tarifa nueva
// ============================================================================

#[test]
fn parametros_validaciones_log_y_vigencia() {
    let (mut conn, reloj) = entorno();
    let operador = crear_operador(&mut conn, &reloj);

    // CA-10: cambiar MOTO A de 4.700 a 5.000 y registrar el cambio.
    let actualizado = parametros::actualizar_parametro(
        &mut conn,
        &reloj,
        ADMIN,
        ActualizarParametroInput {
            parqueadero: "A".into(),
            tipo_vehiculo: "MOTO".into(),
            modalidad: "HORA_FRACCION".into(),
            valor: Some(5000),
        },
    )
    .unwrap();
    assert_eq!(actualizado.valor, 5000);
    assert_eq!(actualizado.modalidad, Modalidad::HoraFraccion);
    assert_eq!(actualizado.actualizado_por.as_ref().unwrap().id, ADMIN);
    let detalle: String = conn
        .query_row(
            "SELECT detalle FROM log_auditoria WHERE accion = 'PARAMETRO_MODIFICADO' ORDER BY id DESC LIMIT 1",
            [],
            |fila| fila.get(0),
        )
        .unwrap();
    assert!(detalle.contains("Parqueadero A / MOTO"));
    assert!(detalle.contains("4700 -> 5000"), "{detalle}");

    // Validaciones de parámetros.
    let base = |modalidad: &str, valor: Option<i64>| ActualizarParametroInput {
        parqueadero: "A".into(),
        tipo_vehiculo: "MOTO".into(),
        modalidad: modalidad.into(),
        valor,
    };
    let sin_valor = error_de(parametros::actualizar_parametro(&mut conn, &reloj, ADMIN, base("HORA_FRACCION", None)));
    assert_eq!((sin_valor.codigo.as_str(), sin_valor.campo.as_deref()), ("CAMPO_OBLIGATORIO", Some("valor")));
    let cero = error_de(parametros::actualizar_parametro(&mut conn, &reloj, ADMIN, base("HORA_FRACCION", Some(0))));
    assert_eq!(cero.codigo, "VALOR_INVALIDO");
    let negativo = error_de(parametros::actualizar_parametro(&mut conn, &reloj, ADMIN, base("HORA_FRACCION", Some(-1))));
    assert_eq!(negativo.codigo, "VALOR_INVALIDO");
    let modalidad = error_de(parametros::actualizar_parametro(&mut conn, &reloj, ADMIN, base("OTRA", Some(5000))));
    assert_eq!(modalidad.codigo, "MODALIDAD_INVALIDA");
    let parque = error_de(parametros::actualizar_parametro(
        &mut conn,
        &reloj,
        ADMIN,
        ActualizarParametroInput {
            parqueadero: "C".into(),
            tipo_vehiculo: "MOTO".into(),
            modalidad: "HORA_FRACCION".into(),
            valor: Some(5000),
        },
    ));
    assert_eq!(parque.codigo, "PARQUEADERO_INVALIDO");
    let tipo = error_de(parametros::actualizar_parametro(
        &mut conn,
        &reloj,
        ADMIN,
        ActualizarParametroInput {
            parqueadero: "A".into(),
            tipo_vehiculo: "BICICLETA".into(),
            modalidad: "HORA_FRACCION".into(),
            valor: Some(5000),
        },
    ));
    assert_eq!(tipo.codigo, "TIPO_VEHICULO_INVALIDO");

    // Tarifa nueva se usa en salidas registradas después de guardar.
    reloj.fijar("2026-12-30 12:00:00");
    let ingreso_moto = registrar(&mut conn, &reloj, ADMIN, "MOT123", "MOTO", "A");
    reloj.avanzar_min(135); // 12:15 -> 3 h * 5.000 = 15.000
    let calc = calcular(&mut conn, &reloj, ADMIN, "MOT123", None).calculo.unwrap();
    assert_eq!((calc.horas_cobradas, calc.total), (3, 15000));
    let moto = confirmar(&mut conn, &reloj, ADMIN, &ingreso_moto.ingreso.id, true);
    assert_eq!(moto.salida.unwrap().total, 15000);

    // Salida antigua conserva su tarifa; una salida posterior usa la nueva.
    reloj.fijar("2026-12-30 13:00:00");
    let viejo = registrar(&mut conn, &reloj, ADMIN, "CAR123", "VEHICULO", "A");
    reloj.avanzar_min(61); // 14:01
    let calc_viejo = calcular(&mut conn, &reloj, ADMIN, "CAR123", None).calculo.unwrap();
    assert_eq!(calc_viejo.total, 18800);
    confirmar(&mut conn, &reloj, ADMIN, &viejo.ingreso.id, true);

    let nuevo = registrar(&mut conn, &reloj, ADMIN, "CAR456", "VEHICULO", "A");
    reloj.avanzar_min(61); // 15:02
    let cambio = parametros::actualizar_parametro(
        &mut conn,
        &reloj,
        ADMIN,
        ActualizarParametroInput {
            parqueadero: "A".into(),
            tipo_vehiculo: "VEHICULO".into(),
            modalidad: "HORA_FRACCION".into(),
            valor: Some(10000),
        },
    )
    .unwrap();
    assert_eq!(cambio.valor, 10000);
    let calc_nuevo = calcular(&mut conn, &reloj, ADMIN, "CAR456", None).calculo.unwrap();
    assert_eq!((calc_nuevo.horas_cobradas, calc_nuevo.total), (2, 20000));
    let nuevo = confirmar(&mut conn, &reloj, ADMIN, &nuevo.ingreso.id, true);
    assert_eq!(nuevo.salida.unwrap().total, 20000);
    let total_anterior: i64 = conn
        .query_row("SELECT total FROM salidas WHERE ingreso_id = ?1", [&viejo.ingreso.id], |fila| fila.get(0))
        .unwrap();
    assert_eq!(total_anterior, 18800);

    // Cambiar modalidad también queda en el log.
    let modalidad = parametros::actualizar_parametro(
        &mut conn,
        &reloj,
        ADMIN,
        ActualizarParametroInput {
            parqueadero: "A".into(),
            tipo_vehiculo: "MOTO".into(),
            modalidad: "TARIFA_UNICA".into(),
            valor: Some(5000),
        },
    )
    .unwrap();
    assert_eq!(modalidad.modalidad, Modalidad::TarifaUnica);
    let detalle: String = conn
        .query_row(
            "SELECT detalle FROM log_auditoria WHERE accion = 'PARAMETRO_MODIFICADO' ORDER BY id DESC LIMIT 1",
            [],
            |fila| fila.get(0),
        )
        .unwrap();
    assert!(detalle.contains("HORA_FRACCION -> TARIFA_UNICA"), "{detalle}");
    let _ = operador;
}

// ============================================================================
// RF-03 / RF-09: ingreso, tiquete, placa normalizada y alerta no bloqueante
// ============================================================================

#[test]
fn registro_ingreso_tiquete_y_alerta_no_bloqueante() {
    let (mut conn, reloj) = entorno();
    let operador = crear_operador(&mut conn, &reloj);

    let primera = registrar(&mut conn, &reloj, &operador, " ab 123c ", "moto", "a");
    assert_eq!(primera.ingreso.placa.as_deref(), Some("AB123C"));
    assert_eq!(primera.ingreso.tipo_vehiculo, TipoVehiculo::Moto);
    assert_eq!(primera.ingreso.parqueadero, Parqueadero::A);
    assert_eq!(primera.ingreso.ingreso_en, "2026-12-30 08:00:00");
    assert!(!primera.ingreso.tiquete_impreso);
    assert_eq!(primera.tiquete.estado, EstadoTiquete::Pendiente);
    assert_eq!(primera.tiquete.tipo, TipoTiquete::Ingreso);
    assert!(primera.alerta_ingreso_abierto.is_none());
    for texto in [
        "TIQUETE DE INGRESO",
        "AB123C",
        "Tipo de vehículo: MOTO",
        "Parqueadero: A",
        "30/12/2026 08:00:00 AM",
        "operador@garita.local",
        "1010101010",
    ] {
        assert!(primera.tiquete.contenido.contains(texto), "falta {texto}: {}", primera.tiquete.contenido);
    }

    // RF-09 / CA-18: confirmar impresión una sola vez; no se reimprime.
    reloj.avanzar_min(1);
    let impreso = tiquetes::marcar_tiquete_impreso(&mut conn, &reloj, &operador, &primera.tiquete.id).unwrap();
    assert_eq!(impreso.estado, EstadoTiquete::Impreso);
    assert_eq!(impreso.impreso_en.as_deref(), Some("2026-12-30 08:01:00"));
    assert_eq!(impreso.impreso_por.as_ref().unwrap().id, operador);
    let reimpresion = error_de(tiquetes::marcar_tiquete_impreso(&mut conn, &reloj, &operador, &primera.tiquete.id));
    assert_eq!(reimpresion.codigo, "TIQUETE_YA_IMPRESO");
    assert_eq!(reimpresion.mensaje, "El tiquete ya fue impreso; no se permite reimprimir.");
    assert_eq!(acciones_log(&conn).iter().filter(|a| *a == "TIQUETE_INGRESO_IMPRESO").count(), 1);

    // Misma placa con ingreso abierto en patio: se rechaza.
    reloj.avanzar_min(5);
    let repetida = error_de(ingresos::registrar_ingreso(
        &mut conn,
        &reloj,
        &operador,
        input_ingreso("AB123C", "VEHICULO", "B"),
    ));
    assert_eq!(
        (repetida.codigo.as_str(), repetida.campo.as_deref()),
        ("PLACA_YA_EN_PATIO", Some("placa"))
    );
    let abiertos: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM ingresos i LEFT JOIN salidas s ON s.ingreso_id = i.id WHERE i.placa = 'AB123C' AND s.id IS NULL",
            [],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(abiertos, 1);
    let log = acciones_log(&conn);
    assert_eq!(log.iter().filter(|a| *a == "INGRESO_REGISTRADO").count(), 1);

    // Normalización de espacios y validaciones de campos.
    let con_espacios = registrar(&mut conn, &reloj, &operador, "zx 9 87", "VEHICULO", "B");
    assert_eq!(con_espacios.ingreso.placa.as_deref(), Some("ZX987"));

    let sin_placa = ingresos::registrar_ingreso(&mut conn, &reloj, &operador, input_ingreso("   ", "VEHICULO", "A")).unwrap();
    assert_eq!(sin_placa.ingreso.placa, None);
    assert_eq!(sin_placa.ingreso.codigo, sin_placa.tiquete.codigo);
    assert!(sin_placa.tiquete.contenido.contains(&format!("ID: {}", sin_placa.ingreso.codigo)));
    assert!(!sin_placa.tiquete.contenido.contains("Placa:"));
    let invalida = error_de(ingresos::registrar_ingreso(&mut conn, &reloj, &operador, input_ingreso("AB-123", "VEHICULO", "A")));
    assert_eq!((invalida.codigo.as_str(), invalida.campo.as_deref()), ("PLACA_INVALIDA", Some("placa")));
    let corta = error_de(ingresos::registrar_ingreso(&mut conn, &reloj, &operador, input_ingreso("AB12", "VEHICULO", "A")));
    assert_eq!(corta.codigo, "PLACA_INVALIDA");
    let sin_tipo = error_de(ingresos::registrar_ingreso(&mut conn, &reloj, &operador, input_ingreso("ABC123", "", "A")));
    assert_eq!((sin_tipo.codigo.as_str(), sin_tipo.campo.as_deref()), ("CAMPO_OBLIGATORIO", Some("tipo_vehiculo")));
    let tipo_malo = error_de(ingresos::registrar_ingreso(&mut conn, &reloj, &operador, input_ingreso("ABC123", "CAMION", "A")));
    assert_eq!(tipo_malo.codigo, "TIPO_VEHICULO_INVALIDO");
    let sin_parque = error_de(ingresos::registrar_ingreso(&mut conn, &reloj, &operador, input_ingreso("ABC123", "VEHICULO", "")));
    assert_eq!((sin_parque.codigo.as_str(), sin_parque.campo.as_deref()), ("CAMPO_OBLIGATORIO", Some("parqueadero")));
    let parque_malo = error_de(ingresos::registrar_ingreso(&mut conn, &reloj, &operador, input_ingreso("ABC123", "VEHICULO", "C")));
    assert_eq!(parque_malo.codigo, "PARQUEADERO_INVALIDO");
}

// ============================================================================
// RF-04 / RF-05 / RF-06: placas, pago No/Sí, tiquete de salida e inmutabilidad
// ============================================================================

#[test]
fn salida_placas_pago_no_pago_si_tiquete_e_inmutabilidad() {
    let (mut conn, reloj) = entorno();
    let operador = crear_operador(&mut conn, &reloj);
    let ingreso = registrar(&mut conn, &reloj, &operador, "ABC123", "VEHICULO", "A");
    let ingreso_id = ingreso.ingreso.id;
    reloj.avanzar_min(61); // 09:01 -> 61 min -> 2 h -> 18.800

    // CA-05: placas diferentes.
    let no_coinciden = error_de(salidas::calcular_salida(
        &mut conn,
        &reloj,
        &operador,
        CalcularSalidaInput {
            identificador: "ABC123".into(),
            confirmar_identificador: "ABC124".into(),
            ingreso_id: None,
        },
    ));
    assert_eq!(no_coinciden.codigo, "PLACAS_NO_COINCIDEN");
    assert_eq!(no_coinciden.mensaje, "La placa o ID no coincide");

    // CA-06: placa sin ingreso registrado.
    let sin_ingreso = error_de(salidas::calcular_salida(
        &mut conn,
        &reloj,
        &operador,
        CalcularSalidaInput {
            identificador: "ZZZ999".into(),
            confirmar_identificador: "ZZZ999".into(),
            ingreso_id: None,
        },
    ));
    assert_eq!(sin_ingreso.codigo, "SIN_INGRESO_ABIERTO");
    assert_eq!(sin_ingreso.mensaje, "La placa o ID no tiene un ingreso registrado");

    // Confirmación vacía.
    let sin_confirmacion = error_de(salidas::calcular_salida(
        &mut conn,
        &reloj,
        &operador,
        CalcularSalidaInput {
            identificador: "ABC123".into(),
            confirmar_identificador: "  ".into(),
            ingreso_id: None,
        },
    ));
    assert_eq!((sin_confirmacion.codigo.as_str(), sin_confirmacion.campo.as_deref()), ("CAMPO_OBLIGATORIO", Some("confirmar_identificador")));

    // CA-07 / CA-08: una sola coincidencia, cálculo automático a 61 minutos.
    let preview = calcular(&mut conn, &reloj, &operador, "abc 123", None);
    assert!(!preview.requiere_seleccion);
    assert!(preview.opciones.is_empty());
    let calculo = preview.calculo.unwrap();
    assert_eq!(calculo.ingreso.id, ingreso_id);
    assert_eq!(calculo.salida_en, "2026-12-30 09:01:00");
    assert_eq!(calculo.segundos_permanencia, 3660);
    assert_eq!(calculo.minutos_permanencia, 61);
    assert_eq!(calculo.permanencia_texto, "1 h 01 min");
    assert_eq!(calculo.modalidad, Modalidad::HoraFraccion);
    assert_eq!(calculo.valor_tarifa, 9400);
    assert_eq!(calculo.horas_cobradas, 2);
    assert_eq!(calculo.total, 18800);
    assert!(calculo.cobra);
    assert_eq!(contar(&conn, "salidas"), 0);
    assert!(acciones_log(&conn).iter().any(|a| a == "SELECCION_INGRESO_A_CERRAR"));

    // CA-14 / RN-19: responde No -> no se registra nada, el ingreso sigue abierto.
    let no = confirmar(&mut conn, &reloj, &operador, &ingreso_id, false);
    assert!(!no.registrada);
    assert_eq!(no.mensaje, "No se realizó el cobro");
    assert!(no.salida.is_none());
    assert!(no.tiquete.is_none());
    assert_eq!(contar(&conn, "salidas"), 0);
    assert!(acciones_log(&conn).iter().any(|a| a == "PAGO_NO_RECIBIDO"));
    let sigue_abierto = calcular(&mut conn, &reloj, &operador, "ABC123", None);
    assert!(sigue_abierto.calculo.is_some());

    // CA-09: responde Sí -> se registra salida y tiquete de salida.
    reloj.avanzar_min(1); // 09:02 -> 62 min -> sigue en 2 h -> 18.800
    let si = confirmar(&mut conn, &reloj, &operador, &ingreso_id, true);
    assert!(si.registrada);
    let salida = si.salida.unwrap();
    assert_eq!(salida.ingreso_id, ingreso_id);
    assert_eq!(salida.placa.as_deref(), Some("ABC123"));
    assert_eq!(salida.salida_en, "2026-12-30 09:02:00");
    assert_eq!(salida.minutos_permanencia, 62);
    assert_eq!(salida.segundos_permanencia, 3720);
    assert_eq!(salida.horas_cobradas, 2);
    assert_eq!(salida.total, 18800);
    assert_eq!(salida.registrado_por.id, operador);
    assert!(!salida.tiquete_impreso);
    let tiquete = si.tiquete.unwrap();
    assert_eq!(tiquete.tipo, TipoTiquete::Salida);
    assert_eq!(tiquete.estado, EstadoTiquete::Pendiente);
    for texto in [
        "TIQUETE DE SALIDA",
        "Placa: ABC123",
        "Tipo de vehículo: VEHICULO",
        "Parqueadero: A",
        "Fecha y hora de ingreso: 30/12/2026 08:00:00 AM",
        "Fecha y hora de salida: 30/12/2026 09:02:00 AM",
        "Tiempo de permanencia: 1 h 02 min",
        "Horas cobradas: 2",
        "Valor por hora: $ 9.400",
        "Total a pagar: $ 18.800",
        "operador@garita.local - Cédula 1010101010",
    ] {
        assert!(tiquete.contenido.contains(texto), "falta {texto}: {}", tiquete.contenido);
    }
    let log = acciones_log(&conn);
    assert_eq!(log.iter().filter(|a| *a == "CONFIRMACION_PAGO").count(), 1);
    assert_eq!(log.iter().filter(|a| *a == "SALIDA_REGISTRADA").count(), 1);

    // El ingreso quedó cerrado: no se puede volver a cobrar ni calcular.
    let repetido = error_de(salidas::confirmar_pago_y_salida(
        &mut conn,
        &reloj,
        &operador,
        ConfirmarPagoInput {
            ingreso_id: Some(ingreso_id.clone()),
            pago_recibido: true,
            tipo_pago: Some("EFECTIVO".to_string()),
            factura_electronica: false,
            factura_identificacion: None,
            factura_correo: None,
        },
    ));
    assert_eq!(repetido.codigo, "INGRESO_YA_CERRADO");
    let cerrado = error_de(salidas::calcular_salida(
        &mut conn,
        &reloj,
        &operador,
        CalcularSalidaInput {
            identificador: "ABC123".into(),
            confirmar_identificador: "ABC123".into(),
            ingreso_id: None,
        },
    ));
    assert_eq!(cerrado.codigo, "SIN_INGRESO_ABIERTO");
    assert_eq!(contar(&conn, "salidas"), 1);
    assert_eq!(contar(&conn, "tiquetes"), 2);

    // Imprimir tiquete de salida una sola vez.
    let impreso = tiquetes::marcar_tiquete_impreso(&mut conn, &reloj, &operador, &tiquete.id).unwrap();
    assert_eq!(impreso.estado, EstadoTiquete::Impreso);
    assert_eq!(impreso.impreso_por.unwrap().id, operador);
    assert!(acciones_log(&conn).iter().any(|a| a == "TIQUETE_SALIDA_IMPRESO"));
    let reimpreso = error_de(tiquetes::marcar_tiquete_impreso(&mut conn, &reloj, &operador, &tiquete.id));
    assert_eq!(reimpreso.codigo, "TIQUETE_YA_IMPRESO");

    // Inmutabilidad a nivel de base de datos (aunque se saltaran los servicios).
    let update = conn.execute("UPDATE salidas SET total = 0 WHERE id = ?1", [&salida.id]);
    assert!(update.is_err());
    let delete = conn.execute("DELETE FROM salidas WHERE id = ?1", [&salida.id]);
    assert!(delete.is_err());
    let update_ingreso = conn.execute("UPDATE ingresos SET placa = 'ZZZ999' WHERE id = ?1", [&ingreso_id]);
    assert!(update_ingreso.is_err());
    let delete_tiquete = conn.execute("DELETE FROM tiquetes WHERE id = ?1", [&tiquete.id]);
    assert!(delete_tiquete.is_err());

    // Errores de confirmación sin ingreso seleccionado / inexistente.
    let sin_id = error_de(salidas::confirmar_pago_y_salida(
        &mut conn,
        &reloj,
        &operador,
        ConfirmarPagoInput {
            ingreso_id: None,
            pago_recibido: true,
            tipo_pago: Some("EFECTIVO".to_string()),
            factura_electronica: false,
            factura_identificacion: None,
            factura_correo: None,
        },
    ));
    assert_eq!((sin_id.codigo.as_str(), sin_id.campo.as_deref()), ("CAMPO_OBLIGATORIO", Some("ingreso_id")));
    let no_existe = error_de(salidas::confirmar_pago_y_salida(
        &mut conn,
        &reloj,
        &operador,
        ConfirmarPagoInput {
            ingreso_id: Some("00000000-0000-4000-8000-000000000099".to_string()),
            pago_recibido: true,
            tipo_pago: Some("EFECTIVO".to_string()),
            factura_electronica: false,
            factura_identificacion: None,
            factura_correo: None,
        },
    ));
    assert_eq!(no_existe.codigo, "INGRESO_NO_ENCONTRADO");
}

// ============================================================================
// RN-18 / CA-24: varios ingresos abiertos para la misma placa
// ============================================================================

#[test]
fn no_permite_misma_placa_dos_veces_en_patio() {
    let (mut conn, reloj) = entorno();
    let operador = crear_operador(&mut conn, &reloj);

    reloj.fijar("2026-12-30 08:00:00");
    let primero = registrar(&mut conn, &reloj, &operador, "MUL123", "VEHICULO", "A");

    reloj.fijar("2026-12-30 09:00:00");
    let repetida = error_de(ingresos::registrar_ingreso(
        &mut conn,
        &reloj,
        &operador,
        input_ingreso("mul 123", "MOTO", "B"),
    ));
    assert_eq!(
        (repetida.codigo.as_str(), repetida.campo.as_deref()),
        ("PLACA_YA_EN_PATIO", Some("placa"))
    );
    assert_eq!(contar(&conn, "ingresos"), 1);
    assert_eq!(contar(&conn, "tiquetes"), 1);

    // Al marcar la entrada como equivocada deja de contar en patio y permite volver a ingresar.
    equivocados::marcar_ingreso_equivocado(
        &mut conn,
        &reloj,
        &operador,
        &primero.ingreso.id,
        MarcarEquivocadoInput {
            motivo: "Otro error".into(),
        },
    )
    .unwrap();
    let nuevo = registrar(&mut conn, &reloj, &operador, "MUL123", "VEHICULO", "A");
    assert_eq!(nuevo.ingreso.placa.as_deref(), Some("MUL123"));

    // Con salida registrada la placa puede volver a ingresar.
    reloj.avanzar_min(30);
    let cerrado = confirmar(&mut conn, &reloj, &operador, &nuevo.ingreso.id, true);
    assert!(cerrado.registrada);
    let reingreso = registrar(&mut conn, &reloj, &operador, "MUL123", "MOTO", "B");
    assert_eq!(reingreso.ingreso.placa.as_deref(), Some("MUL123"));
}

// ============================================================================
// RF-05 / RN-07: matriz de cálculo de punta a punta
// ============================================================================

fn flujo_cobro(
    conn: &mut Connection,
    reloj: &RelojFijo,
    placa: &str,
    tipo: &str,
    parque: &str,
    segundos: i64,
) -> (SalidaDto, TiqueteDto) {
    let ingreso = registrar(conn, reloj, ADMIN, placa, tipo, parque);
    reloj.avanzar(segundos);
    let preview = calcular(conn, reloj, ADMIN, placa, None);
    assert!(preview.calculo.is_some());
    let respuesta = confirmar(conn, reloj, ADMIN, ingreso.ingreso.id, true);
    (respuesta.salida.unwrap(), respuesta.tiquete.unwrap())
}

#[test]
fn matriz_calculos_punta_a_punta() {
    let (mut conn, reloj) = entorno();

    // CA-12 / CA-23: 1 minuto -> $0 (también MOTO B).
    let (salida, tiquete) = flujo_cobro(&mut conn, &reloj, "EJE001", "VEHICULO", "A", 60);
    assert_eq!((salida.horas_cobradas, salida.total, salida.modalidad), (0, 0, Modalidad::HoraFraccion));
    assert!(tiquete.contenido.contains("Horas cobradas: 0"));
    assert!(tiquete.contenido.contains("Total a pagar: $ 0"));
    let (salida, tiquete) = flujo_cobro(&mut conn, &reloj, "EJE002", "MOTO", "B", 60);
    assert_eq!((salida.horas_cobradas, salida.total, salida.modalidad), (0, 0, Modalidad::TarifaUnica));
    assert!(tiquete.contenido.contains("Total a pagar: $ 0"));
    assert!(tiquete.contenido.contains("Horas cobradas: 0"));

    // CA-13: 15 minutos exactos -> primera hora / tarifa única.
    let (salida, _) = flujo_cobro(&mut conn, &reloj, "EJE003", "VEHICULO", "A", 900);
    assert_eq!((salida.horas_cobradas, salida.total), (1, 9400));
    let (salida, tiquete) = flujo_cobro(&mut conn, &reloj, "EJE004", "MOTO", "B", 900);
    assert_eq!((salida.horas_cobradas, salida.total), (0, 6000));
    assert!(tiquete.contenido.contains("Horas cobradas: Tarifa única"));

    // CA-08: 1 h 1 min -> 2 h.
    let (salida, _) = flujo_cobro(&mut conn, &reloj, "EJE005", "VEHICULO", "A", 61 * 60);
    assert_eq!((salida.horas_cobradas, salida.total), (2, 18800));

    // MOTO A 135 min -> 3 h x 4.700 = 14.100.
    let (salida, _) = flujo_cobro(&mut conn, &reloj, "EJE006", "MOTO", "A", 135 * 60);
    assert_eq!((salida.horas_cobradas, salida.total), (3, 14100));

    // VEHICULO B 135 min -> 3 h x 9.400 = 28.200.
    let (salida, _) = flujo_cobro(&mut conn, &reloj, "EJE007", "VEHICULO", "B", 135 * 60);
    assert_eq!((salida.horas_cobradas, salida.total), (3, 28200));

    // CA-21: MOTO B 3 h 30 min -> tarifa única 6.000.
    let (salida, tiquete) = flujo_cobro(&mut conn, &reloj, "EJE008", "MOTO", "B", 210 * 60);
    assert_eq!((salida.horas_cobradas, salida.total), (0, 6000));
    assert_eq!(salida.permanencia_texto, "3 h 30 min");
    assert!(tiquete.contenido.contains("Tiempo de permanencia: 3 h 30 min"));
    assert!(tiquete.contenido.contains("Valor tarifa única: $ 6.000"));
    assert!(tiquete.contenido.contains("Horas cobradas: Tarifa única"));
    assert!(tiquete.contenido.contains("Total a pagar: $ 6.000"));

    // MOTO B más de 12 h -> $12.000.
    let (salida, _) = flujo_cobro(&mut conn, &reloj, "EJE010", "MOTO", "B", 13 * 3600);
    assert_eq!((salida.horas_cobradas, salida.total), (0, 12000));

    // CA-22: MOTO A 61 min -> 2 h x 4.700 = 9.400.
    let (salida, _) = flujo_cobro(&mut conn, &reloj, "EJE009", "MOTO", "A", 61 * 60);
    assert_eq!((salida.horas_cobradas, salida.total), (2, 9400));
}

// ============================================================================
// RF-02 / RF-10: log de auditoría
// ============================================================================

#[test]
fn log_auditoria_consulta_completa_e_inmutabilidad() {
    let (mut conn, reloj) = entorno();
    let operador = crear_operador(&mut conn, &reloj);

    reloj.fijar("2026-12-30 09:00:00");
    let ingreso = registrar(&mut conn, &reloj, &operador, "LOG123", "VEHICULO", "A");
    tiquetes::marcar_tiquete_impreso(&mut conn, &reloj, &operador, &ingreso.tiquete.id).unwrap();
    reloj.avanzar_min(15);
    let preview = calcular(&mut conn, &reloj, &operador, "LOG123", Some(&ingreso.ingreso.id));
    let calculo = preview.calculo.unwrap();
    let no = confirmar(&mut conn, &reloj, &operador, &ingreso.ingreso.id, false);
    assert!(!no.registrada);
    let si = confirmar(&mut conn, &reloj, &operador, &ingreso.ingreso.id, true);
    assert_eq!(si.salida.unwrap().total, calculo.total);
    let tiquete_salida = si.tiquete.unwrap();
    tiquetes::marcar_tiquete_impreso(&mut conn, &reloj, &operador, &tiquete_salida.id).unwrap();

    // Solo el administrador consulta; la consulta misma se registra.
    let negado = error_de(auditoria::consultar_log(&mut conn, &reloj, &operador));
    assert_eq!(negado.codigo, "NO_AUTORIZADO");
    let logs = auditoria::consultar_log(&mut conn, &reloj, ADMIN).unwrap();
    assert_eq!(logs.first().unwrap().accion, "CONSULTA_LOG");
    assert_eq!(logs.first().unwrap().usuario_email, "admin@garita.local");
    assert_eq!(logs.first().unwrap().usuario_cedula, "1000000000");
    assert!(logs.windows(2).all(|par| par[0].id > par[1].id), "orden descendente por id");

    let acciones: Vec<&str> = logs.iter().map(|l| l.accion.as_str()).collect();
    for esperada in [
        "INGRESO_REGISTRADO",
        "TIQUETE_INGRESO_IMPRESO",
        "SELECCION_INGRESO_A_CERRAR",
        "PAGO_NO_RECIBIDO",
        "CONFIRMACION_PAGO",
        "SALIDA_REGISTRADA",
        "TIQUETE_SALIDA_IMPRESO",
        "USUARIO_CREADO",
        "CONSULTA_LOG",
    ] {
        assert!(acciones.contains(&esperada), "falta acción {esperada} en {acciones:?}");
    }
    let ingreso_log = logs
        .iter()
        .filter(|l| l.accion == "INGRESO_REGISTRADO" && l.detalle.contains("LOG123"))
        .last()
        .unwrap();
    assert_eq!(ingreso_log.usuario_email, "operador@garita.local");
    assert_eq!(ingreso_log.usuario_cedula, "1010101010");
    assert_eq!(ingreso_log.fecha_hora, "2026-12-30 09:00:00");
    assert!(ingreso_log.detalle.contains("LOG123"));
    let pago_log = logs.iter().find(|l| l.accion == "CONFIRMACION_PAGO").unwrap();
    assert!(pago_log.detalle.contains("$ 9.400"), "{}", pago_log.detalle);

    // Inmutabilidad del log incluso por SQL directo.
    let update = conn.execute("UPDATE log_auditoria SET detalle = 'cambiado' WHERE id = (SELECT id FROM log_auditoria ORDER BY fecha_hora, id LIMIT 1)", []);
    assert!(update.is_err());
    let delete = conn.execute("DELETE FROM log_auditoria WHERE id = (SELECT id FROM log_auditoria ORDER BY fecha_hora, id LIMIT 1)", []);
    assert!(delete.is_err());

    // Un usuario inexistente no consulta.
    let inexistente = error_de(auditoria::consultar_log(&mut conn, &reloj, "00000000-0000-4000-8000-000000000099"));
    assert_eq!(inexistente.codigo, "USUARIO_NO_ENCONTRADO");
}

// ============================================================================
// RF-11: reportes y exportación
// ============================================================================

fn escenario_reportes() -> (Connection, RelojFijo, String) {
    let (mut conn, reloj) = entorno();
    let operador = crear_operador(&mut conn, &reloj);

    reloj.fijar("2026-12-30 08:00:00");
    let r1 = registrar(&mut conn, &reloj, &operador, "REP001", "VEHICULO", "A");
    reloj.avanzar_min(61); // 09:01 -> 18.800
    confirmar(&mut conn, &reloj, &operador, &r1.ingreso.id, true);

    reloj.fijar("2026-12-30 10:00:00");
    let r2 = registrar(&mut conn, &reloj, &operador, "REP002", "MOTO", "B");
    reloj.avanzar_min(30); // 10:30 -> tarifa única 6.000
    confirmar(&mut conn, &reloj, &operador, &r2.ingreso.id, true);

    let _abierto1 = registrar(&mut conn, &reloj, &operador, "REP003", "MOTO", "A");

    reloj.fijar("2026-12-31 09:00:00");
    let r4 = registrar(&mut conn, &reloj, &operador, "REP004", "VEHICULO", "A");
    reloj.avanzar_min(15); // 09:15 -> 1 h -> 9.400
    confirmar(&mut conn, &reloj, &operador, &r4.ingreso.id, true);

    let _abierto2 = registrar(&mut conn, &reloj, &operador, "REP005", "VEHICULO", "B");
    (conn, reloj, operador)
}

fn filtros(desde: Option<&str>, hasta: Option<&str>, parque: Option<&str>, tipo: Option<&str>) -> FiltroReporteInput {
    FiltroReporteInput {
        desde: desde.map(str::to_string),
        hasta: hasta.map(str::to_string),
        parqueadero: parque.map(str::to_string),
        tipo_vehiculo: tipo.map(str::to_string),
    }
}

#[test]
fn reportes_recaudo_y_vehiculos_con_filtros() {
    let (mut conn, reloj, operador) = escenario_reportes();

    // CA-19: recaudo solo de salidas con pago confirmado.
    let recaudo = reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(None, None, None, None)).unwrap();
    assert_eq!(recaudo.cantidad_salidas, 3);
    assert_eq!(recaudo.total_recaudado, 34200);
    let placas: Vec<&str> = recaudo.salidas.iter().map(|s| s.placa.as_deref().unwrap_or("")).collect();
    assert_eq!(placas, vec!["REP001", "REP002", "REP004"]);
    assert_eq!(recaudo.salidas[0].fecha_salida, "2026-12-30");
    assert_eq!(recaudo.salidas[0].hora_salida, "09:01:00");
    assert_eq!(recaudo.salidas[0].horas_cobradas, 2);
    assert_eq!(recaudo.salidas[0].valor_tarifa, 9400);
    assert_eq!(recaudo.salidas[0].total, 18800);
    assert_eq!(recaudo.salidas[0].usuario_correo, "operador@garita.local");
    assert_eq!(recaudo.salidas[0].usuario_cedula, "1010101010");
    assert_eq!(recaudo.salidas[1].modalidad, Modalidad::TarifaUnica);
    assert_eq!((recaudo.salidas[1].horas_cobradas, recaudo.salidas[1].total), (0, 6000));
    assert_eq!(recaudo.salidas[2].fecha_salida, "2026-12-31");
    assert_eq!(recaudo.salidas[2].total, 9400);
    assert!(recaudo.filtros.desde.is_none());

    // Filtros por fecha, parqueadero y tipo.
    let dia30 = reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(Some("2026-12-30"), Some("2026-12-30"), None, None)).unwrap();
    assert_eq!((dia30.cantidad_salidas, dia30.total_recaudado), (2, 24800));
    assert_eq!(dia30.filtros.desde.as_deref(), Some("2026-12-30"));
    let parque_b = reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(None, None, Some("B"), None)).unwrap();
    assert_eq!((parque_b.cantidad_salidas, parque_b.total_recaudado), (1, 6000));
    assert_eq!(parque_b.salidas[0].placa.as_deref(), Some("REP002"));
    let motos = reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(None, None, None, Some("MOTO"))).unwrap();
    assert_eq!((motos.cantidad_salidas, motos.total_recaudado), (1, 6000));
    let parque_a = reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(None, None, Some("A"), None)).unwrap();
    assert_eq!((parque_a.cantidad_salidas, parque_a.total_recaudado), (2, 28200));
    let dia31 = reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(Some("2026-12-31"), None, None, None)).unwrap();
    assert_eq!((dia31.cantidad_salidas, dia31.total_recaudado), (1, 9400));
    let vacio = reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(Some("2026-12-01"), Some("2026-12-02"), None, None)).unwrap();
    assert_eq!((vacio.cantidad_salidas, vacio.total_recaudado), (0, 0));
    // Cadenas vacías se tratan como filtros ausentes.
    let sin_filtros = reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(Some(""), Some("  "), Some(""), Some(""))).unwrap();
    assert_eq!(sin_filtros.cantidad_salidas, 3);

    // CA-20: reporte de vehículos; los abiertos van sin salida ni valor.
    let vehiculos = reportes::generar_reporte_vehiculos(&mut conn, &reloj, &operador, filtros(None, None, None, None)).unwrap();
    assert_eq!(vehiculos.total_vehiculos, 5);
    assert_eq!(vehiculos.en_patio, 2);
    assert_eq!(vehiculos.finalizados, 3);
    let estados: Vec<(&str, &str)> = vehiculos.vehiculos.iter().map(|v| (v.placa.as_deref().unwrap_or(""), v.estado.as_str())).collect();
    assert_eq!(
        estados,
        vec![
            ("REP001", "FINALIZADO"),
            ("REP002", "FINALIZADO"),
            ("REP003", "EN_PATIO"),
            ("REP004", "FINALIZADO"),
            ("REP005", "EN_PATIO"),
        ]
    );
    let rep1 = &vehiculos.vehiculos[0];
    assert_eq!(rep1.total, Some(18800));
    assert_eq!(rep1.horas_cobradas, Some(2));
    assert_eq!(rep1.modalidad, Some(Modalidad::HoraFraccion));
    assert_eq!(rep1.salida_en.as_deref(), Some("2026-12-30 09:01:00"));
    assert_eq!(rep1.usuario_salida_correo.as_deref(), Some("operador@garita.local"));
    let rep3 = &vehiculos.vehiculos[2];
    assert_eq!(rep3.placa.as_deref(), Some("REP003"));
    assert!(rep3.salida_en.is_none());
    assert!(rep3.modalidad.is_none());
    assert!(rep3.horas_cobradas.is_none());
    assert!(rep3.valor_tarifa.is_none());
    assert!(rep3.total.is_none());
    assert!(rep3.usuario_salida_correo.is_none());
    assert_eq!(rep3.usuario_ingreso_correo, "operador@garita.local");
    let rep2 = &vehiculos.vehiculos[1];
    assert_eq!(rep2.modalidad, Some(Modalidad::TarifaUnica));
    assert_eq!(rep2.total, Some(6000));

    // Filtros del reporte de vehículos: por fecha de ingreso, parque y tipo.
    let solo30 = reportes::generar_reporte_vehiculos(&mut conn, &reloj, &operador, filtros(Some("2026-12-30"), Some("2026-12-30"), None, None)).unwrap();
    assert_eq!((solo30.total_vehiculos, solo30.en_patio, solo30.finalizados), (3, 1, 2));
    let solo31 = reportes::generar_reporte_vehiculos(&mut conn, &reloj, &operador, filtros(Some("2026-12-31"), None, None, None)).unwrap();
    assert_eq!((solo31.total_vehiculos, solo31.en_patio, solo31.finalizados), (2, 1, 1));
    let parque_a = reportes::generar_reporte_vehiculos(&mut conn, &reloj, &operador, filtros(None, None, Some("A"), None)).unwrap();
    assert_eq!((parque_a.total_vehiculos, parque_a.en_patio, parque_a.finalizados), (3, 1, 2));
    let motos = reportes::generar_reporte_vehiculos(&mut conn, &reloj, &operador, filtros(None, None, None, Some("MOTO"))).unwrap();
    assert_eq!(motos.total_vehiculos, 2);
    let placas_moto: Vec<&str> = motos.vehiculos.iter().map(|v| v.placa.as_deref().unwrap_or("")).collect();
    assert_eq!(placas_moto, vec!["REP002", "REP003"]);

    // CA-17/RNF: el administrador también puede generar reportes.
    let admin_recaudo = reportes::generar_reporte_recaudo(&mut conn, &reloj, ADMIN, filtros(None, None, None, None)).unwrap();
    assert_eq!(admin_recaudo.total_recaudado, 34200);

    // Validaciones de filtros.
    let mala_fecha = error_de(reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(Some("30-12-2026"), None, None, None)));
    assert_eq!((mala_fecha.codigo.as_str(), mala_fecha.campo.as_deref()), ("FECHA_INVALIDA", Some("desde")));
    let mal_hasta = error_de(reportes::generar_reporte_vehiculos(&mut conn, &reloj, &operador, filtros(None, Some("2026-13-01"), None, None)));
    assert_eq!((mal_hasta.codigo.as_str(), mal_hasta.campo.as_deref()), ("FECHA_INVALIDA", Some("hasta")));
    let rango = error_de(reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(Some("2026-12-31"), Some("2026-12-30"), None, None)));
    assert_eq!(rango.codigo, "RANGO_FECHAS_INVALIDO");
    let mal_parque = error_de(reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(None, None, Some("C"), None)));
    assert_eq!(mal_parque.codigo, "PARQUEADERO_INVALIDO");
    let mal_tipo = error_de(reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(None, None, None, Some("CAMION"))));
    assert_eq!(mal_tipo.codigo, "TIPO_VEHICULO_INVALIDO");

    // Log: la generación quedó registrada con el usuario y el detalle.
    let logs = auditoria::consultar_log(&mut conn, &reloj, ADMIN).unwrap();
    let generados: Vec<&LogDto> = logs.iter().filter(|l| l.accion == "REPORTE_GENERADO").collect();
    assert!(!generados.is_empty());
    assert!(generados.iter().any(|l| l.usuario_email == "operador@garita.local" && l.detalle.contains("Reporte de recaudo generado") && l.detalle.contains("total $ 34.200")));
    assert!(generados.iter().any(|l| l.usuario_email == "operador@garita.local" && l.detalle.contains("Reporte de vehículos generado") && l.detalle.contains("2 en patio")));
}

#[test]
fn exportacion_reportes_csv_y_log() {
    let (mut conn, reloj, operador) = escenario_reportes();

    let antes = contar(&conn, "log_auditoria");
    let archivo = reportes::exportar_reporte_recaudo(&mut conn, &reloj, &operador, filtros(Some("2026-12-30"), Some("2026-12-30"), None, None)).unwrap();
    assert_eq!(archivo.nombre_archivo, "reporte_recaudo_20261231_091500.csv");
    assert_eq!(archivo.mime, "text/csv; charset=utf-8");
    assert_eq!(archivo.total_registros, 2);
    let lineas: Vec<&str> = archivo.contenido.lines().collect();
    assert_eq!(lineas.len(), 3, "encabezado + 2 salidas");
    assert_eq!(
        lineas[0],
        "salida_id,codigo_salida,codigo_ingreso,fecha_salida,hora_salida,placa,tipo_vehiculo,parqueadero,modalidad,horas_cobradas,valor_tarifa,total,tipo_pago,factura_electronica,factura_identificacion,factura_correo,usuario_correo,usuario_cedula"
    );
    let salida1: Vec<&str> = lineas[1].split(',').collect();
    assert_eq!(salida1.len(), 18);
    assert_eq!(salida1[0].len(), 36, "salida_id debe ser UUID");
    assert!(salida1[1].starts_with("SAL-20261230-"), "{}", salida1[1]);
    assert!(salida1[2].starts_with("ING-20261230-"), "{}", salida1[2]);
    assert_eq!(&salida1[3..7], &["2026-12-30", "09:01:00", "REP001", "VEHICULO"]);
    assert_eq!(&salida1[7..18], &["A", "HORA_FRACCION", "2", "9400", "18800", "EFECTIVO", "NO", "", "", "operador@garita.local", "1010101010"]);
    let salida2: Vec<&str> = lineas[2].split(',').collect();
    assert_eq!(salida2[0].len(), 36, "salida_id debe ser UUID");
    assert!(salida2[1].starts_with("SAL-20261230-"), "{}", salida2[1]);
    assert!(salida2[2].starts_with("ING-20261230-"), "{}", salida2[2]);
    assert_eq!(&salida2[3..18], &["2026-12-30", "10:30:00", "REP002", "MOTO", "B", "TARIFA_UNICA", "0", "6000", "6000", "EFECTIVO", "NO", "", "", "operador@garita.local", "1010101010"]);
    // Exportar registra generación + exportación (CA-28).
    assert_eq!(contar(&conn, "log_auditoria"), antes + 2);
    let ultimos: Vec<String> = {
        let mut stmt = conn.prepare("SELECT accion FROM log_auditoria ORDER BY id DESC LIMIT 2").unwrap();
        stmt.query_map([], |fila| fila.get(0)).unwrap().map(Result::unwrap).collect()
    };
    assert_eq!(ultimos, vec!["REPORTE_EXPORTADO", "REPORTE_GENERADO"]);
    let detalle_export: String = conn.query_row("SELECT detalle FROM log_auditoria ORDER BY id DESC LIMIT 1", [], |fila| fila.get(0)).unwrap();
    assert!(detalle_export.contains("reporte_recaudo_20261231_091500.csv"));
    assert!(detalle_export.contains("2 registro(s)"));

    let vehiculos = reportes::exportar_reporte_vehiculos(&mut conn, &reloj, &operador, filtros(None, None, None, None)).unwrap();
    assert_eq!(vehiculos.nombre_archivo, "reporte_vehiculos_20261231_091500.csv");
    assert_eq!(vehiculos.total_registros, 5);
    let lineas: Vec<&str> = vehiculos.contenido.lines().collect();
    assert_eq!(lineas.len(), 6, "encabezado + 5 vehículos");
    assert_eq!(
        lineas[0],
        "ingreso_id,codigo_ingreso,placa,tipo_vehiculo,parqueadero,fecha_ingreso,hora_ingreso,fecha_salida,hora_salida,codigo_salida,estado,modalidad,horas_cobradas,valor_tarifa,total,usuario_ingreso_correo,usuario_ingreso_cedula,usuario_salida_correo,usuario_salida_cedula"
    );
    let v1: Vec<&str> = lineas[1].split(',').collect();
    assert_eq!(v1.len(), 19);
    assert_eq!(v1[0].len(), 36, "ingreso_id debe ser UUID");
    assert!(v1[1].starts_with("ING-20261230-"), "{}", v1[1]);
    assert_eq!(&v1[2..9], &["REP001", "VEHICULO", "A", "2026-12-30", "08:00:00", "2026-12-30", "09:01:00"]);
    assert!(v1[9].starts_with("SAL-20261230-"), "{}", v1[9]);
    assert_eq!(&v1[10..19], &["FINALIZADO", "HORA_FRACCION", "2", "9400", "18800", "operador@garita.local", "1010101010", "operador@garita.local", "1010101010"]);
    let v3: Vec<&str> = lineas[3].split(',').collect();
    assert_eq!(v3.len(), 19);
    assert_eq!(v3[0].len(), 36, "ingreso_id debe ser UUID");
    assert!(v3[1].starts_with("ING-20261230-"), "{}", v3[1]);
    assert_eq!(&v3[2..7], &["REP003", "MOTO", "A", "2026-12-30", "10:30:00"]);
    assert_eq!(&v3[7..15], &["", "", "", "EN_PATIO", "", "", "", ""]);
    assert_eq!(&v3[15..19], &["operador@garita.local", "1010101010", "", ""]);
    let logs = auditoria::consultar_log(&mut conn, &reloj, ADMIN).unwrap();
    assert_eq!(logs[0].accion, "CONSULTA_LOG");
    assert_eq!(
        logs.iter().filter(|l| l.accion == "REPORTE_EXPORTADO" && l.detalle.contains("reporte_vehiculos_20261231_091500.csv")).count(),
        1
    );
}

// ============================================================================
// Defensa adicional: triggers de la base de datos
// ============================================================================

#[test]
fn identificadores_uuid_y_codigos_unicos() {
    let (mut conn, reloj) = entorno();
    let operador = crear_operador(&mut conn, &reloj);
    assert!(es_uuid(ADMIN), "UUID admin inválido: {ADMIN}");
    assert!(es_uuid(&operador), "UUID operador inválido: {operador}");

    reloj.fijar("2026-12-30 08:00:00");
    let primero = registrar(&mut conn, &reloj, &operador, "COD123", "VEHICULO", "A");
    assert!(es_uuid(&primero.ingreso.id), "id ingreso: {}", primero.ingreso.id);
    assert!(es_uuid(&primero.tiquete.id), "id tiquete: {}", primero.tiquete.id);
    assert!(es_uuid(&primero.ingreso.registrado_por.id));
    assert!(primero.ingreso.codigo.starts_with("ING-20261230-"));
    assert_eq!(primero.ingreso.codigo.len(), 21);
    assert_eq!(primero.tiquete.codigo, primero.ingreso.codigo);
    assert!(primero.tiquete.contenido.contains(&format!(
        "Código de ingreso / tiquete: {}",
        primero.ingreso.codigo
    )));

    reloj.avanzar_min(61); // 09:01 -> 2 h -> 18.800
    let calculo = calcular(&mut conn, &reloj, &operador, "COD123", None).calculo.unwrap();
    assert_eq!(calculo.ingreso.codigo, primero.ingreso.codigo);
    let respuesta = confirmar(&mut conn, &reloj, &operador, &primero.ingreso.id, true);
    let salida = respuesta.salida.unwrap();
    let tiquete_salida = respuesta.tiquete.unwrap();
    assert!(es_uuid(&salida.id), "id salida: {}", salida.id);
    assert!(es_uuid(&tiquete_salida.id), "id tiquete salida: {}", tiquete_salida.id);
    assert!(salida.codigo.starts_with("SAL-20261230-"));
    assert_eq!(salida.codigo.len(), 21);
    assert_eq!(tiquete_salida.codigo, salida.codigo);
    assert_eq!(tiquete_salida.salida_id.as_deref(), Some(salida.id.as_str()));
    assert_ne!(tiquete_salida.codigo, primero.tiquete.codigo);
    assert_ne!(tiquete_salida.id, primero.tiquete.id);
    // El tiquete de salida muestra el código de ingreso y el de salida.
    assert!(tiquete_salida.contenido.contains(&format!(
        "Código de ingreso: {}",
        primero.ingreso.codigo
    )));
    assert!(tiquete_salida.contenido.contains(&format!(
        "Código de salida / tiquete: {}",
        salida.codigo
    )));
    assert!(tiquete_salida.contenido.contains("Fecha y hora de ingreso: 30/12/2026 08:00:00 AM"));
    assert!(tiquete_salida.contenido.contains("Fecha y hora de salida: 30/12/2026 09:01:00 AM"));

    // Dos ingresos el mismo día: UUID y códigos distintos.
    reloj.avanzar_min(30);
    let segundo = registrar(&mut conn, &reloj, &operador, "COD456", "MOTO", "B");
    assert!(es_uuid(&segundo.ingreso.id));
    assert!(es_uuid(&segundo.tiquete.id));
    assert!(segundo.ingreso.codigo.starts_with("ING-20261230-"));
    assert_ne!(segundo.ingreso.id, primero.ingreso.id);
    assert_ne!(segundo.ingreso.codigo, primero.ingreso.codigo);
    assert_ne!(segundo.tiquete.id, primero.tiquete.id);
    assert_eq!(segundo.tiquete.codigo, segundo.ingreso.codigo);

    // Todos los IDs del log son UUID únicos; los códigos de tiquete son únicos.
    let logs = auditoria::consultar_log(&mut conn, &reloj, ADMIN).unwrap();
    let mut ids_log = HashSet::new();
    for log in &logs {
        assert!(es_uuid(&log.id), "id log: {}", log.id);
        assert!(es_uuid(&log.usuario_id), "usuario_id log: {}", log.usuario_id);
        assert!(ids_log.insert(log.id.clone()), "id de log repetido");
    }
    let codigos: Vec<String> = conn
        .prepare("SELECT codigo FROM tiquetes ORDER BY codigo")
        .unwrap()
        .query_map([], |fila| fila.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let unicos: HashSet<&String> = codigos.iter().collect();
    assert_eq!(codigos.len(), unicos.len());
    assert_eq!(codigos.len(), 3);
}

#[test]
fn triggers_rechazan_calculos_invalidos() {
    let (conn, _) = entorno();
    const RAW_ING_1: &str = "01900000-0000-7000-8000-000000000050";
    const RAW_ING_2: &str = "01900000-0000-7000-8000-000000000051";
    const RAW_SAL_2: &str = "01900000-0000-7000-8000-000000000052";

    // Ingresos directos para probar los triggers de salidas y tiquetes.
    conn.execute(
        "INSERT INTO ingresos (id, codigo, placa, tipo_vehiculo, parqueadero, ingreso_en, registrado_por, creado_en)
         VALUES (?1, 'ING-20261230-00000050', 'RAW123', 'VEHICULO', 'A', '2026-12-30 08:00:00', ?2, '2026-12-30 08:00:00')",
        params![RAW_ING_1, ADMIN],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO ingresos (id, codigo, placa, tipo_vehiculo, parqueadero, ingreso_en, registrado_por, creado_en)
         VALUES (?1, 'ING-20261230-00000051', 'RAW456', 'MOTO', 'B', '2026-12-30 08:00:00', ?2, '2026-12-30 08:00:00')",
        params![RAW_ING_2, ADMIN],
    )
    .unwrap();

    // 14 minutos no puede cobrar.
    let error = insertar_salida_cruda(
        &conn, "01900000-0000-7000-8000-000000000061", "SAL-20261230-00000001", RAW_ING_1,
        "2026-12-30 08:14:00", "HORA_FRACCION", 9400, 840, 14, 1, 9400,
    )
    .unwrap_err();
    assert!(error.to_string().contains("Permanencia menor a 15 minutos"));

    // 61 minutos debe cobrar 2 horas.
    let error = insertar_salida_cruda(
        &conn, "01900000-0000-7000-8000-000000000062", "SAL-20261230-00000002", RAW_ING_1,
        "2026-12-30 09:01:00", "HORA_FRACCION", 9400, 3660, 61, 1, 9400,
    )
    .unwrap_err();
    assert!(error.to_string().contains("Calculo por hora o fraccion invalido"));

    // MOTO B con modalidad/tarifa equivocada (no coincide con la vigente).
    let error = insertar_salida_cruda(
        &conn, "01900000-0000-7000-8000-000000000063", "SAL-20261230-00000003", RAW_ING_2,
        "2026-12-30 08:15:00", "HORA_FRACCION", 9400, 900, 15, 1, 9400,
    )
    .unwrap_err();
    assert!(error.to_string().contains("La modalidad o tarifa no coincide con la vigente"));

    // Salida anterior al ingreso.
    let error = insertar_salida_cruda(
        &conn, "01900000-0000-7000-8000-000000000064", "SAL-20261230-00000004", RAW_ING_2,
        "2026-12-30 07:59:00", "TARIFA_UNICA", 6000, 0, 0, 0, 6000,
    )
    .unwrap_err();
    assert!(error.to_string().contains("La salida no puede ser anterior al ingreso"));

    // Con los datos correctos sí se inserta.
    insertar_salida_cruda(
        &conn, RAW_SAL_2, "SAL-20261230-00000005", RAW_ING_2,
        "2026-12-30 11:30:00", "TARIFA_UNICA", 6000, 12600, 210, 0, 6000,
    )
    .unwrap();
    let (horas, total): (i64, i64) = conn
        .query_row(
            "SELECT horas_cobradas, total FROM salidas WHERE ingreso_id = ?1",
            [RAW_ING_2],
            |fila| Ok((fila.get(0)?, fila.get(1)?)),
        )
        .unwrap();
    assert_eq!((horas, total), (0, 6000));

    // El tiquete debe llevar el código de su ingreso o salida.
    let error = conn
        .execute(
            "INSERT INTO tiquetes (id, codigo, tipo, ingreso_id, contenido, estado, creado_en)
             VALUES ('01900000-0000-7000-8000-000000000071', 'ING-20261230-DEADBEEF', 'INGRESO', ?1, 'contenido', 'PENDIENTE', '2026-12-30 08:00:00')",
            [RAW_ING_2],
        )
        .unwrap_err();
    assert!(error.to_string().contains("El codigo del tiquete de ingreso no coincide con el ingreso"));

    conn.execute(
        "INSERT INTO tiquetes (id, codigo, tipo, ingreso_id, contenido, estado, creado_en)
         VALUES ('01900000-0000-7000-8000-000000000072', 'ING-20261230-00000051', 'INGRESO', ?1, 'contenido', 'PENDIENTE', '2026-12-30 08:00:00')",
        [RAW_ING_2],
    )
    .unwrap();
    let error = conn
        .execute(
            "INSERT INTO tiquetes (id, codigo, tipo, ingreso_id, salida_id, contenido, estado, creado_en)
             VALUES ('01900000-0000-7000-8000-000000000073', 'SAL-20261230-DEADBEEF', 'SALIDA', ?1, ?2, 'contenido', 'PENDIENTE', '2026-12-30 11:30:00')",
            params![RAW_ING_2, RAW_SAL_2],
        )
        .unwrap_err();
    assert!(error.to_string().contains("El codigo del tiquete de salida no coincide con la salida"));
}

// ============================================================================
// Registro directo de operador (tipo de documento + número + nombre)
// ============================================================================

#[test]
fn registro_directo_de_operador_valida_y_evita_duplicados() {
    let (mut conn, reloj) = entorno();

    let tipos: Vec<String> = catalogo::listar_tipos_documento()
        .into_iter()
        .map(|item| item.valor)
        .collect();
    for esperado in ["CC", "CE", "TI", "PAS", "PEP", "PPT", "DNI", "NIT", "OTRO"] {
        assert!(tipos.contains(&esperado.to_string()), "falta {esperado}");
    }

    // Registro sin correo: queda OPERADOR ACTIVO y asociado a la sesión por su id.
    let creado = usuarios::registrar_operador(
        &mut conn,
        &reloj,
        RegistrarOperadorInput {
            tipo_documento: "pas".to_string(),
            numero_documento: " ab-12345 ".to_string(),
            nombre_completo: "  María   Fernanda Gómez ".to_string(),
        },
    )
    .unwrap();
    assert_eq!(creado.tipo_documento, "PAS");
    assert_eq!(creado.cedula, "AB-12345");
    assert_eq!(creado.nombre_completo, "María Fernanda Gómez");
    assert_eq!(creado.email, "");
    assert_eq!(creado.perfil, Perfil::Operador);
    assert_eq!(creado.estado, EstadoUsuario::Activo);
    assert!(es_uuid(&creado.id));

    let actor = usuarios::listar_actores_disponibles(&conn).unwrap();
    assert!(actor.iter().any(|item| item.id == creado.id && item.nombre_completo == "María Fernanda Gómez"));
    let log = acciones_log(&conn);
    assert!(log.iter().any(|accion| accion == "USUARIO_CREADO"));

    // Mismo tipo + mismo número: duplicado.
    let duplicado = error_de(usuarios::registrar_operador(
        &mut conn,
        &reloj,
        RegistrarOperadorInput {
            tipo_documento: "PAS".to_string(),
            numero_documento: "AB-12345".to_string(),
            nombre_completo: "Otra Persona".into(),
        },
    ));
    assert_eq!(
        (duplicado.codigo.as_str(), duplicado.campo.as_deref()),
        ("DOCUMENTO_DUPLICADO", Some("numero_documento"))
    );

    // Mismo número con otro tipo: permitido (unicidad por tipo + número).
    let otro_tipo = usuarios::registrar_operador(
        &mut conn,
        &reloj,
        RegistrarOperadorInput {
            tipo_documento: "CE".to_string(),
            numero_documento: "AB-12345".to_string(),
            nombre_completo: "Otra Persona".into(),
        },
    )
    .unwrap();
    assert_eq!(otro_tipo.tipo_documento, "CE");

    // Validaciones de campos.
    let tipo_malo = error_de(usuarios::registrar_operador(
        &mut conn,
        &reloj,
        RegistrarOperadorInput {
            tipo_documento: "XYZ".to_string(),
            numero_documento: "123".to_string(),
            nombre_completo: "Persona Válida".into(),
        },
    ));
    assert_eq!((tipo_malo.codigo.as_str(), tipo_malo.campo.as_deref()), ("TIPO_DOCUMENTO_INVALIDO", Some("tipo_documento")));

    let numero_cc_malo = error_de(usuarios::registrar_operador(
        &mut conn,
        &reloj,
        RegistrarOperadorInput {
            tipo_documento: "CC".to_string(),
            numero_documento: "12AB".to_string(),
            nombre_completo: "Persona Válida".into(),
        },
    ));
    assert_eq!((numero_cc_malo.codigo.as_str(), numero_cc_malo.campo.as_deref()), ("DOCUMENTO_INVALIDO", Some("numero_documento")));

    let nombre_malo = error_de(usuarios::registrar_operador(
        &mut conn,
        &reloj,
        RegistrarOperadorInput {
            tipo_documento: "CC".to_string(),
            numero_documento: "123456".to_string(),
            nombre_completo: " ".into(),
        },
    ));
    assert_eq!((nombre_malo.codigo.as_str(), nombre_malo.campo.as_deref()), ("CAMPO_OBLIGATORIO", Some("nombre_completo")));

    // El operador registrado puede operar: genera ingreso y tiquete con su nombre/documento.
    let ingreso = registrar(&mut conn, &reloj, &creado.id, "REG123", "VEHICULO", "A");
    assert_eq!(ingreso.ingreso.registrado_por.id, creado.id);
    assert_eq!(ingreso.ingreso.registrado_por.nombre_completo, "María Fernanda Gómez");
    assert_eq!(ingreso.ingreso.registrado_por.tipo_documento, "PAS");
    assert!(ingreso.tiquete.contenido.contains("María Fernanda Gómez - Pasaporte AB-12345"));
}

#[test]
fn vista_logs_lista_todos_con_fecha_accion_quien_y_donde() {
    let (mut conn, reloj) = entorno();
    let operador = crear_operador(&mut conn, &reloj);
    reloj.fijar("2026-12-30 10:00:00");
    registrar(&mut conn, &reloj, &operador, "LOG999", "VEHICULO", "A");

    let logs = auditoria::listar_logs(&mut conn, &reloj, &operador).unwrap();
    assert_eq!(logs.first().unwrap().accion, "CONSULTA_LOG");
    assert_eq!(logs.first().unwrap().usuario_cedula, "1010101010");
    assert_eq!(logs.first().unwrap().ubicacion, "Logs");
    let ingreso = logs
        .iter()
        .find(|l| l.accion == "INGRESO_REGISTRADO" && l.detalle.contains("LOG999"))
        .unwrap();
    assert_eq!(ingreso.fecha_hora, "2026-12-30 10:00:00");
    assert_eq!(ingreso.usuario_id, operador);
    assert_eq!(ingreso.usuario_nombre, "Usuario 1010101010");
    assert_eq!(ingreso.usuario_tipo_documento, "CC");
    assert_eq!(ingreso.usuario_cedula, "1010101010");
    assert_eq!(ingreso.ubicacion, "Entrada · Parqueadero A");
    assert!(ingreso.detalle.contains("placa LOG999"));
}

#[test]
fn marcar_entradas_y_salidas_equivocadas() {
    let (mut conn, reloj) = entorno();
    let operador = crear_operador(&mut conn, &reloj);

    // Entrada equivocada: desaparece de patio/opciones y queda en logs.
    reloj.fijar("2026-12-30 08:00:00");
    let entrada = registrar(&mut conn, &reloj, &operador, "ERR123", "VEHICULO", "A");
    equivocados::marcar_ingreso_equivocado(
        &mut conn,
        &reloj,
        &operador,
        &entrada.ingreso.id,
        MarcarEquivocadoInput {
            motivo: "Placa equivocada".into(),
        },
    )
    .unwrap();
    let abiertos = error_de(salidas::calcular_salida(
        &mut conn,
        &reloj,
        &operador,
        CalcularSalidaInput {
            identificador: "ERR123".into(),
            confirmar_identificador: "ERR123".into(),
            ingreso_id: None,
        },
    ));
    assert_eq!(abiertos.codigo, "SIN_INGRESO_ABIERTO");
    let reporte = reportes::generar_reporte_vehiculos(&mut conn, &reloj, &operador, FiltroReporteInput::default()).unwrap();
    assert_eq!(reporte.total_vehiculos, 0);

    // Salida equivocada: desaparece de historial/recaudo y queda en logs.
    reloj.fijar("2026-12-30 10:00:00");
    let segundo = registrar(&mut conn, &reloj, &operador, "ERR456", "MOTO", "B");
    reloj.avanzar_min(60);
    let salida_resp = confirmar(&mut conn, &reloj, &operador, &segundo.ingreso.id, true);
    let salida = salida_resp.salida.unwrap();
    let con_salida = error_de(equivocados::marcar_ingreso_equivocado(
        &mut conn,
        &reloj,
        &operador,
        &segundo.ingreso.id,
        MarcarEquivocadoInput {
            motivo: "Error de digitación".into(),
        },
    ));
    assert_eq!(con_salida.codigo, "INGRESO_CON_SALIDA");

    equivocados::marcar_salida_equivocada(
        &mut conn,
        &reloj,
        &operador,
        &salida.id,
        MarcarEquivocadoInput {
            motivo: "Cobro equivocado".into(),
        },
    )
    .unwrap();
    let recaudo = reportes::generar_reporte_recaudo(&mut conn, &reloj, &operador, FiltroReporteInput::default()).unwrap();
    assert_eq!((recaudo.cantidad_salidas, recaudo.total_recaudado), (0, 0));
    let reporte = reportes::generar_reporte_vehiculos(&mut conn, &reloj, &operador, FiltroReporteInput::default()).unwrap();
    assert_eq!(reporte.total_vehiculos, 0);

    let logs = auditoria::listar_logs(&mut conn, &reloj, &operador).unwrap();
    assert!(logs.iter().any(|l| l.accion == "INGRESO_MARCADO_EQUIVOCADO"
        && l.ubicacion == "Entrada · Parqueadero A"
        && l.detalle.contains("Placa equivocada")));
    assert!(logs.iter().any(|l| l.accion == "SALIDA_MARCADA_EQUIVOCADA"
        && l.ubicacion == "Salida · Parqueadero B"
        && l.detalle.contains("Cobro equivocado")));

    let repetido = error_de(equivocados::marcar_salida_equivocada(
        &mut conn,
        &reloj,
        &operador,
        &salida.id,
        MarcarEquivocadoInput {
            motivo: "Otra vez".into(),
        },
    ));
    assert_eq!(repetido.codigo, "SALIDA_YA_EQUIVOCADA");
}

#[test]
fn corregir_datos_de_ingreso_abierto() {
    let (mut conn, reloj) = entorno();
    let operador = crear_operador(&mut conn, &reloj);

    reloj.fijar("2026-12-30 08:00:00");
    let entrada = registrar(&mut conn, &reloj, &operador, "ERR123", "VEHICULO", "A");

    // Placa equivocada: se corrige y el ingreso sigue abierto en patio.
    equivocados::corregir_ingreso(
        &mut conn,
        &reloj,
        &operador,
        &entrada.ingreso.id,
        CorregirIngresoInput {
            motivo: Some("Placa equivocada".into()),
            placa: Some("ok123".into()),
            tipo_vehiculo: None,
            parqueadero: None,
        },
    )
    .unwrap();
    let reporte = reportes::generar_reporte_vehiculos(&mut conn, &reloj, &operador, FiltroReporteInput::default()).unwrap();
    assert_eq!(reporte.en_patio, 1);
    assert_eq!(reporte.vehiculos[0].placa.as_deref(), Some("OK123"));
    assert_eq!(reporte.vehiculos[0].estado, "EN_PATIO");

    // Tipo de vehículo y parqueadero equivocados.
    equivocados::corregir_ingreso(
        &mut conn,
        &reloj,
        &operador,
        &entrada.ingreso.id,
        CorregirIngresoInput {
            motivo: Some("Tipo de vehículo equivocado".into()),
            placa: None,
            tipo_vehiculo: Some("MOTO".into()),
            parqueadero: None,
        },
    )
    .unwrap();
    equivocados::corregir_ingreso(
        &mut conn,
        &reloj,
        &operador,
        &entrada.ingreso.id,
        CorregirIngresoInput {
            motivo: Some("Parqueadero equivocado".into()),
            placa: None,
            tipo_vehiculo: None,
            parqueadero: Some("B".into()),
        },
    )
    .unwrap();
    let reporte = reportes::generar_reporte_vehiculos(&mut conn, &reloj, &operador, FiltroReporteInput::default()).unwrap();
    assert_eq!(reporte.vehiculos[0].tipo_vehiculo, TipoVehiculo::Moto);
    assert_eq!(reporte.vehiculos[0].parqueadero, Parqueadero::B);

    let sin_cambios = error_de(equivocados::corregir_ingreso(
        &mut conn,
        &reloj,
        &operador,
        &entrada.ingreso.id,
        CorregirIngresoInput {
            motivo: Some("Placa equivocada".into()),
            placa: Some("OK123".into()),
            tipo_vehiculo: None,
            parqueadero: None,
        },
    ));
    assert_eq!(sin_cambios.codigo, "SIN_CAMBIOS");

    let logs = auditoria::listar_logs(&mut conn, &reloj, &operador).unwrap();
    assert!(logs.iter().any(|l| l.accion == "INGRESO_CORREGIDO"
        && l.detalle.contains("ERR123 -> OK123")));
}

#[test]
fn importacion_con_id_personalizado_y_placa_opcional() {
    let (mut conn, reloj) = entorno();
    let operador = crear_operador(&mut conn, &reloj);

    reloj.fijar("2026-12-30 08:00:00");
    let sin_placa = ingresos::registrar_ingreso(
        &mut conn,
        &reloj,
        &operador,
        RegistrarIngresoInput {
            codigo: Some("veh-0001".into()),
            placa: None,
            tipo_vehiculo: "VEHICULO".into(),
            parqueadero: "A".into(),
            ingreso_en: None,
        },
    )
    .unwrap();
    assert_eq!(sin_placa.ingreso.codigo, "VEH-0001");
    assert_eq!(sin_placa.ingreso.placa, None);
    assert_eq!(sin_placa.tiquete.codigo, "VEH-0001");
    assert!(sin_placa.tiquete.contenido.contains("ID: VEH-0001"));
    assert!(!sin_placa.tiquete.contenido.contains("Placa:"));
    let logs = auditoria::listar_logs(&mut conn, &reloj, &operador).unwrap();
    assert!(logs.iter().any(|l| l.accion == "INGRESO_REGISTRADO"
        && l.detalle.contains("ID VEH-0001")));

    let con_placa = ingresos::registrar_ingreso(
        &mut conn,
        &reloj,
        &operador,
        RegistrarIngresoInput {
            codigo: Some("VEH-0002".into()),
            placa: Some("abc 123".into()),
            tipo_vehiculo: "MOTO".into(),
            parqueadero: "B".into(),
            ingreso_en: None,
        },
    )
    .unwrap();
    assert_eq!(con_placa.ingreso.codigo, "VEH-0002");
    assert_eq!(con_placa.ingreso.placa.as_deref(), Some("ABC123"));
    assert!(con_placa.tiquete.contenido.contains("Placa: ABC123"));
    assert!(con_placa.tiquete.contenido.contains("Código de ingreso / tiquete: VEH-0002"));

    let duplicado = error_de(ingresos::registrar_ingreso(
        &mut conn,
        &reloj,
        &operador,
        RegistrarIngresoInput {
            codigo: Some("VEH-0001".into()),
            placa: None,
            tipo_vehiculo: "VEHICULO".into(),
            parqueadero: "A".into(),
            ingreso_en: None,
        },
    ));
    assert_eq!(
        (duplicado.codigo.as_str(), duplicado.campo.as_deref()),
        ("CODIGO_YA_EXISTE", Some("codigo"))
    );

    let vacio = error_de(ingresos::registrar_ingreso(
        &mut conn,
        &reloj,
        &operador,
        RegistrarIngresoInput {
            codigo: Some("   ".into()),
            placa: None,
            tipo_vehiculo: "VEHICULO".into(),
            parqueadero: "A".into(),
            ingreso_en: None,
        },
    ));
    assert_eq!(
        (vacio.codigo.as_str(), vacio.campo.as_deref()),
        ("CAMPO_OBLIGATORIO", Some("codigo"))
    );

    let reservado = error_de(ingresos::registrar_ingreso(
        &mut conn,
        &reloj,
        &operador,
        RegistrarIngresoInput {
            codigo: Some("SAL-20261230-ABCDEF01".into()),
            placa: None,
            tipo_vehiculo: "VEHICULO".into(),
            parqueadero: "A".into(),
            ingreso_en: None,
        },
    ));
    assert_eq!(reservado.codigo, "CODIGO_INVALIDO");

    reloj.avanzar_min(61);
    let preview = salidas::calcular_salida(
        &mut conn,
        &reloj,
        &operador,
        CalcularSalidaInput {
            identificador: "veh-0001".into(),
            confirmar_identificador: "VEH-0001".into(),
            ingreso_id: None,
        },
    )
    .unwrap();
    let calculo = preview.calculo.unwrap();
    assert_eq!(calculo.ingreso.codigo, "VEH-0001");
    assert_eq!(calculo.ingreso.placa, None);

    let confirmada = salidas::confirmar_pago_y_salida(
        &mut conn,
        &reloj,
        &operador,
        ConfirmarPagoInput {
            ingreso_id: Some(sin_placa.ingreso.id.clone()),
            pago_recibido: true,
            tipo_pago: Some("EFECTIVO".into()),
            factura_electronica: false,
            factura_identificacion: None,
            factura_correo: None,
        },
    )
    .unwrap();
    assert!(confirmada.registrada);
    let salida = confirmada.salida.unwrap();
    assert_eq!(salida.codigo_ingreso, "VEH-0001");
    assert_eq!(salida.placa, None);
    let tiquete = confirmada.tiquete.unwrap();
    assert!(tiquete.contenido.contains("Código de ingreso: VEH-0001"));
    assert!(tiquete.contenido.contains("ID: VEH-0001"));
    assert!(!tiquete.contenido.contains("Placa:"));

    let recaudo = reportes::generar_reporte_recaudo(
        &mut conn,
        &reloj,
        &operador,
        FiltroReporteInput::default(),
    )
    .unwrap();
    assert_eq!(recaudo.salidas.len(), 1);
    assert_eq!(recaudo.salidas[0].codigo_ingreso, "VEH-0001");
    assert_eq!(recaudo.salidas[0].placa, None);

    let vehiculos = reportes::generar_reporte_vehiculos(
        &mut conn,
        &reloj,
        &operador,
        FiltroReporteInput::default(),
    )
    .unwrap();
    let finalizado = vehiculos
        .vehiculos
        .iter()
        .find(|v| v.codigo_ingreso == "VEH-0001")
        .unwrap();
    assert_eq!(finalizado.placa, None);
    assert_eq!(finalizado.estado, "FINALIZADO");
}
