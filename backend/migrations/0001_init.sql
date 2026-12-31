-- Garita · backend Tauri · migracion inicial (UUID + codigos unicos de tiquete)
-- Requerimientos del aplicativo de parqueadero (sin inicio de sesion).
-- Fechas: hora local del equipo, texto canonico 'YYYY-MM-DD HH:MM:SS'.
-- IDs: UUID v7 en texto canonico (minusculas, 36 caracteres).
-- Tiquetes: codigo unico legible.
--   Ingreso: ING-AAAAMMDD-XXXXXXXX  (es el codigo de ingreso y del tiquete de ingreso)
--   Salida : SAL-AAAAMMDD-XXXXXXXX  (es el codigo de salida y del tiquete de salida)

PRAGMA foreign_keys = ON;

-- ============================================================================
-- Catalogos (claves naturales, no autoincrementales)
-- ============================================================================

CREATE TABLE parques (
  codigo TEXT PRIMARY KEY CHECK (codigo IN ('A', 'B')),
  nombre TEXT NOT NULL UNIQUE CHECK (length(trim(nombre)) BETWEEN 2 AND 60),
  activo INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0, 1))
) STRICT, WITHOUT ROWID;

CREATE TABLE tipos_vehiculo (
  codigo TEXT PRIMARY KEY CHECK (codigo IN ('VEHICULO', 'MOTO')),
  nombre TEXT NOT NULL UNIQUE,
  orden  INTEGER NOT NULL UNIQUE CHECK (orden > 0)
) STRICT, WITHOUT ROWID;

-- ============================================================================
-- Usuarios (sin credenciales de acceso: el frontend selecciona el actor activo
-- y el backend valida su perfil para las operaciones administrativas)
-- ============================================================================

CREATE TABLE usuarios (
  id             TEXT PRIMARY KEY CHECK (
                   length(id) = 36
                   AND id = lower(id)
                   AND id NOT GLOB '*[^0-9a-f-]*'
                   AND substr(id, 9, 1) = '-'
                   AND substr(id, 14, 1) = '-'
                   AND substr(id, 19, 1) = '-'
                   AND substr(id, 24, 1) = '-'
                 ),
  email          TEXT NOT NULL COLLATE NOCASE UNIQUE
                   CHECK (length(trim(email)) BETWEEN 5 AND 254),
  cedula         TEXT NOT NULL UNIQUE CHECK (
                   length(cedula) BETWEEN 1 AND 20
                   AND cedula NOT GLOB '*[^0-9]*'
                 ),
  perfil         TEXT NOT NULL CHECK (perfil IN ('ADMINISTRADOR', 'OPERADOR')),
  estado         TEXT NOT NULL DEFAULT 'ACTIVO' CHECK (estado IN ('ACTIVO', 'INACTIVO')),
  creado_en      TEXT NOT NULL CHECK (creado_en IS datetime(creado_en)),
  actualizado_en TEXT NOT NULL CHECK (actualizado_en IS datetime(actualizado_en))
) STRICT, WITHOUT ROWID;

CREATE INDEX ix_usuarios_estado ON usuarios (estado);

-- ============================================================================
-- Parametros: tarifa vigente por parqueadero y tipo de vehiculo
-- ============================================================================

CREATE TABLE tarifas (
  parqueadero     TEXT NOT NULL REFERENCES parques(codigo) ON UPDATE CASCADE,
  tipo_vehiculo   TEXT NOT NULL REFERENCES tipos_vehiculo(codigo) ON UPDATE CASCADE,
  modalidad       TEXT NOT NULL CHECK (modalidad IN ('HORA_FRACCION', 'TARIFA_UNICA')),
  valor           INTEGER NOT NULL CHECK (valor > 0),
  actualizado_por TEXT REFERENCES usuarios(id) ON UPDATE CASCADE,
  actualizado_en  TEXT NOT NULL CHECK (actualizado_en IS datetime(actualizado_en)),
  PRIMARY KEY (parqueadero, tipo_vehiculo)
) STRICT, WITHOUT ROWID;

-- ============================================================================
-- Ingresos: un registro por cada ingreso. Una placa puede tener varios
-- ingresos abiertos al mismo tiempo (RN-12). Esta abierto si no tiene salida.
-- ============================================================================

CREATE TABLE ingresos (
  id              TEXT PRIMARY KEY CHECK (
                    length(id) = 36
                    AND id = lower(id)
                    AND id NOT GLOB '*[^0-9a-f-]*'
                    AND substr(id, 9, 1) = '-'
                    AND substr(id, 14, 1) = '-'
                    AND substr(id, 19, 1) = '-'
                    AND substr(id, 24, 1) = '-'
                  ),
  codigo          TEXT NOT NULL UNIQUE CHECK (
                    codigo GLOB 'ING-[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]-[0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F]'
                  ),
  placa           TEXT NOT NULL CHECK (
                    length(placa) BETWEEN 5 AND 8
                    AND placa = upper(placa)
                    AND placa NOT GLOB '*[^A-Z0-9]*'
                  ),
  tipo_vehiculo   TEXT NOT NULL REFERENCES tipos_vehiculo(codigo) ON UPDATE CASCADE,
  parqueadero     TEXT NOT NULL REFERENCES parques(codigo) ON UPDATE CASCADE,
  ingreso_en      TEXT NOT NULL CHECK (ingreso_en IS datetime(ingreso_en)),
  registrado_por  TEXT NOT NULL REFERENCES usuarios(id) ON UPDATE CASCADE,
  creado_en       TEXT NOT NULL CHECK (creado_en IS datetime(creado_en))
) STRICT, WITHOUT ROWID;

CREATE INDEX ix_ingresos_placa   ON ingresos (placa);
CREATE INDEX ix_ingresos_ingreso ON ingresos (ingreso_en);
CREATE INDEX ix_ingresos_parque  ON ingresos (parqueadero, tipo_vehiculo);

-- ============================================================================
-- Salidas: solo se insertan cuando el pago fue confirmado. Son inmutables.
-- Guardan foto de la modalidad, tarifa y calculo aplicado al momento de salir.
-- horas_cobradas = 0 cuando la permanencia es < 2 min o cuando es TARIFA_UNICA.
-- ============================================================================

CREATE TABLE salidas (
  id                    TEXT PRIMARY KEY CHECK (
                          length(id) = 36
                          AND id = lower(id)
                          AND id NOT GLOB '*[^0-9a-f-]*'
                          AND substr(id, 9, 1) = '-'
                          AND substr(id, 14, 1) = '-'
                          AND substr(id, 19, 1) = '-'
                          AND substr(id, 24, 1) = '-'
                        ),
  codigo                TEXT NOT NULL UNIQUE CHECK (
                          codigo GLOB 'SAL-[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]-[0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F]'
                        ),
  ingreso_id            TEXT NOT NULL UNIQUE
                          REFERENCES ingresos(id) ON UPDATE CASCADE ON DELETE RESTRICT,
  salida_en             TEXT NOT NULL CHECK (salida_en IS datetime(salida_en)),
  registrado_por        TEXT NOT NULL REFERENCES usuarios(id) ON UPDATE CASCADE,
  modalidad             TEXT NOT NULL CHECK (modalidad IN ('HORA_FRACCION', 'TARIFA_UNICA')),
  valor_tarifa          INTEGER NOT NULL CHECK (valor_tarifa > 0),
  segundos_permanencia  INTEGER NOT NULL CHECK (segundos_permanencia >= 0),
  minutos_permanencia   INTEGER NOT NULL CHECK (minutos_permanencia >= 0),
  horas_cobradas        INTEGER NOT NULL CHECK (horas_cobradas >= 0),
  total                 INTEGER NOT NULL CHECK (total >= 0),
  creado_en             TEXT NOT NULL CHECK (creado_en IS datetime(creado_en)),
  CHECK (minutos_permanencia = segundos_permanencia / 60)
) STRICT, WITHOUT ROWID;

CREATE INDEX ix_salidas_fecha   ON salidas (salida_en);
CREATE INDEX ix_salidas_usuario ON salidas (registrado_por);

-- ============================================================================
-- Tiquetes: uno de INGRESO y uno de SALIDA por ingreso. Se imprimen una vez.
-- El codigo del tiquete es el codigo de ingreso (ING-...) o de salida (SAL-...).
-- ============================================================================

CREATE TABLE tiquetes (
  id           TEXT PRIMARY KEY CHECK (
                 length(id) = 36
                 AND id = lower(id)
                 AND id NOT GLOB '*[^0-9a-f-]*'
                 AND substr(id, 9, 1) = '-'
                 AND substr(id, 14, 1) = '-'
                 AND substr(id, 19, 1) = '-'
                 AND substr(id, 24, 1) = '-'
               ),
  codigo       TEXT NOT NULL UNIQUE CHECK (
                 (tipo = 'INGRESO' AND codigo GLOB 'ING-[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]-[0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F]')
                 OR (tipo = 'SALIDA' AND codigo GLOB 'SAL-[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]-[0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F]')
               ),
  tipo         TEXT NOT NULL CHECK (tipo IN ('INGRESO', 'SALIDA')),
  ingreso_id   TEXT NOT NULL REFERENCES ingresos(id) ON UPDATE CASCADE ON DELETE RESTRICT,
  salida_id    TEXT REFERENCES salidas(id) ON UPDATE CASCADE ON DELETE RESTRICT,
  contenido    TEXT NOT NULL CHECK (length(contenido) > 0),
  estado       TEXT NOT NULL DEFAULT 'PENDIENTE' CHECK (estado IN ('PENDIENTE', 'IMPRESO')),
  creado_en    TEXT NOT NULL CHECK (creado_en IS datetime(creado_en)),
  impreso_en   TEXT CHECK (impreso_en IS NULL OR impreso_en IS datetime(impreso_en)),
  impreso_por  TEXT REFERENCES usuarios(id) ON UPDATE CASCADE,
  UNIQUE (ingreso_id, tipo),
  CHECK (
    (tipo = 'INGRESO' AND salida_id IS NULL)
    OR (tipo = 'SALIDA' AND salida_id IS NOT NULL)
  ),
  CHECK (
    (estado = 'PENDIENTE' AND impreso_en IS NULL AND impreso_por IS NULL)
    OR (estado = 'IMPRESO' AND impreso_en IS NOT NULL AND impreso_por IS NOT NULL)
  )
) STRICT, WITHOUT ROWID;

CREATE INDEX ix_tiquetes_ingreso ON tiquetes (ingreso_id);
CREATE INDEX ix_tiquetes_salida  ON tiquetes (salida_id);

-- ============================================================================
-- Log de auditoria: inmutable, solo lo consulta el administrador.
-- Guarda foto del correo y cedula del usuario.
-- ============================================================================

CREATE TABLE log_auditoria (
  id             TEXT PRIMARY KEY CHECK (
                   length(id) = 36
                   AND id = lower(id)
                   AND id NOT GLOB '*[^0-9a-f-]*'
                   AND substr(id, 9, 1) = '-'
                   AND substr(id, 14, 1) = '-'
                   AND substr(id, 19, 1) = '-'
                   AND substr(id, 24, 1) = '-'
                 ),
  usuario_id     TEXT NOT NULL REFERENCES usuarios(id) ON UPDATE CASCADE,
  usuario_email  TEXT NOT NULL,
  usuario_cedula TEXT NOT NULL,
  fecha_hora     TEXT NOT NULL CHECK (fecha_hora IS datetime(fecha_hora)),
  accion         TEXT NOT NULL CHECK (accion IN (
                   'INGRESO_REGISTRADO',
                   'ALERTA_INGRESO_ABIERTO',
                   'TIQUETE_INGRESO_IMPRESO',
                   'SELECCION_INGRESO_A_CERRAR',
                   'CONFIRMACION_PAGO',
                   'PAGO_NO_RECIBIDO',
                   'SALIDA_REGISTRADA',
                   'TIQUETE_SALIDA_IMPRESO',
                   'USUARIO_CREADO',
                   'USUARIO_EDITADO',
                   'USUARIO_INACTIVADO',
                   'USUARIO_REACTIVADO',
                   'PARAMETRO_MODIFICADO',
                   'CONSULTA_LOG',
                   'REPORTE_GENERADO',
                   'REPORTE_EXPORTADO'
                 )),
  detalle        TEXT NOT NULL CHECK (length(trim(detalle)) > 0)
) STRICT, WITHOUT ROWID;

CREATE INDEX ix_log_fecha   ON log_auditoria (fecha_hora);
CREATE INDEX ix_log_usuario ON log_auditoria (usuario_id);
CREATE INDEX ix_log_accion  ON log_auditoria (accion);

-- ============================================================================
-- Triggers de integridad e inmutabilidad
-- ============================================================================

-- La salida no puede ser anterior al ingreso, y el calculo debe cumplir la regla.
CREATE TRIGGER trg_salidas_validar_insert
BEFORE INSERT ON salidas
FOR EACH ROW
BEGIN
  SELECT CASE
    WHEN (SELECT ingreso_en FROM ingresos WHERE id = NEW.ingreso_id) IS NULL
      THEN RAISE(ABORT, 'El ingreso no existe')
    WHEN NEW.salida_en < (SELECT ingreso_en FROM ingresos WHERE id = NEW.ingreso_id)
      THEN RAISE(ABORT, 'La salida no puede ser anterior al ingreso')
    WHEN NOT EXISTS (
      SELECT 1
      FROM ingresos i
      JOIN tarifas t
        ON t.parqueadero = i.parqueadero
       AND t.tipo_vehiculo = i.tipo_vehiculo
      WHERE i.id = NEW.ingreso_id
        AND t.modalidad = NEW.modalidad
        AND t.valor = NEW.valor_tarifa
    )
      THEN RAISE(ABORT, 'La modalidad o tarifa no coincide con la vigente')
    WHEN NEW.segundos_permanencia < 120
      AND (NEW.horas_cobradas <> 0 OR NEW.total <> 0)
      THEN RAISE(ABORT, 'Permanencia menor a 2 minutos no se cobra')
    WHEN NEW.segundos_permanencia >= 120 AND NEW.modalidad = 'HORA_FRACCION'
      AND (
        NEW.horas_cobradas <> (NEW.segundos_permanencia + 3599) / 3600
        OR NEW.total <> NEW.horas_cobradas * NEW.valor_tarifa
      )
      THEN RAISE(ABORT, 'Calculo por hora o fraccion invalido')
    WHEN NEW.segundos_permanencia >= 120 AND NEW.modalidad = 'TARIFA_UNICA'
      AND (NEW.horas_cobradas <> 0 OR NEW.total <> NEW.valor_tarifa)
      THEN RAISE(ABORT, 'Calculo de tarifa unica invalido')
  END;
END;

CREATE TRIGGER trg_salidas_inmutable_update
BEFORE UPDATE ON salidas
BEGIN
  SELECT RAISE(ABORT, 'Una salida registrada no se modifica');
END;

CREATE TRIGGER trg_salidas_inmutable_delete
BEFORE DELETE ON salidas
BEGIN
  SELECT RAISE(ABORT, 'Una salida registrada no se elimina');
END;

CREATE TRIGGER trg_ingresos_proteger_cerrado
BEFORE UPDATE ON ingresos
FOR EACH ROW
WHEN EXISTS (SELECT 1 FROM salidas WHERE ingreso_id = OLD.id)
 AND (
   NEW.codigo IS NOT OLD.codigo
   OR NEW.placa IS NOT OLD.placa
   OR NEW.tipo_vehiculo IS NOT OLD.tipo_vehiculo
   OR NEW.parqueadero IS NOT OLD.parqueadero
   OR NEW.ingreso_en IS NOT OLD.ingreso_en
   OR NEW.registrado_por IS NOT OLD.registrado_por
 )
BEGIN
  SELECT RAISE(ABORT, 'El ingreso ya tiene salida; no se pueden cambiar sus datos');
END;

-- El codigo del tiquete debe ser el del ingreso (INGRESO) o el de la salida (SALIDA).
CREATE TRIGGER trg_tiquetes_codigo_valido
BEFORE INSERT ON tiquetes
FOR EACH ROW
BEGIN
  SELECT CASE
    WHEN NEW.tipo = 'INGRESO'
      AND NEW.codigo <> (SELECT codigo FROM ingresos WHERE id = NEW.ingreso_id)
      THEN RAISE(ABORT, 'El codigo del tiquete de ingreso no coincide con el ingreso')
    WHEN NEW.tipo = 'SALIDA'
      AND NEW.codigo <> (SELECT codigo FROM salidas WHERE id = NEW.salida_id)
      THEN RAISE(ABORT, 'El codigo del tiquete de salida no coincide con la salida')
  END;
END;

CREATE TRIGGER trg_tiquetes_no_eliminar
BEFORE DELETE ON tiquetes
BEGIN
  SELECT RAISE(ABORT, 'Un tiquete no se elimina');
END;

CREATE TRIGGER trg_tiquetes_contenido_inmutable
BEFORE UPDATE OF codigo, tipo, ingreso_id, salida_id, contenido, creado_en ON tiquetes
BEGIN
  SELECT RAISE(ABORT, 'El contenido del tiquete no se modifica');
END;

CREATE TRIGGER trg_tiquetes_no_reimprimir
BEFORE UPDATE OF estado ON tiquetes
FOR EACH ROW
WHEN OLD.estado = 'IMPRESO'
BEGIN
  SELECT RAISE(ABORT, 'Un tiquete impreso no se reimprime');
END;

CREATE TRIGGER trg_log_no_modificar
BEFORE UPDATE ON log_auditoria
BEGIN
  SELECT RAISE(ABORT, 'El log de auditoria no se modifica');
END;

CREATE TRIGGER trg_log_no_eliminar
BEFORE DELETE ON log_auditoria
BEGIN
  SELECT RAISE(ABORT, 'El log de auditoria no se elimina');
END;

-- ============================================================================
-- Datos iniciales
-- ============================================================================

INSERT INTO parques (codigo, nombre, activo) VALUES
  ('A', 'Parqueadero A', 1),
  ('B', 'Parqueadero B', 1);

INSERT INTO tipos_vehiculo (codigo, nombre, orden) VALUES
  ('VEHICULO', 'Vehículo', 1),
  ('MOTO', 'Moto', 2);

-- Administrador inicial para poder arrancar sin inicio de sesion (RF-08).
-- UUID fijo de arranque: el frontend lo usa como actor mientras crea los demas.
INSERT INTO usuarios (id, email, cedula, perfil, estado, creado_en, actualizado_en) VALUES
  ('01900000-0000-7000-8000-000000000001', 'admin@garita.local', '1000000000',
   'ADMINISTRADOR', 'ACTIVO', '2000-01-01 00:00:00', '2000-01-01 00:00:00');

INSERT INTO tarifas (parqueadero, tipo_vehiculo, modalidad, valor, actualizado_por, actualizado_en) VALUES
  ('A', 'VEHICULO', 'HORA_FRACCION', 9400, NULL, '2000-01-01 00:00:00'),
  ('A', 'MOTO',     'HORA_FRACCION', 4700, NULL, '2000-01-01 00:00:00'),
  ('B', 'VEHICULO', 'HORA_FRACCION', 9400, NULL, '2000-01-01 00:00:00'),
  ('B', 'MOTO',     'TARIFA_UNICA',  6000, NULL, '2000-01-01 00:00:00');
