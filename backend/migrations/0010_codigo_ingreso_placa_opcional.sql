-- Código/ID personalizado para ingresos importados y placa opcional.
-- Reconstruye ingresos y tiquetes porque SQLite no permite modificar sus CHECK.

BEGIN;

DROP TRIGGER trg_salidas_validar_insert;
DROP TRIGGER trg_tiquetes_codigo_valido;
DROP TRIGGER trg_ingresos_proteger_cerrado;

CREATE TABLE ingresos_nueva (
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
                    length(codigo) BETWEEN 1 AND 30
                    AND codigo = upper(codigo)
                    AND codigo NOT GLOB '*[^A-Z0-9_-]*'
                  ),
  placa           TEXT CHECK (
                    placa IS NULL OR (
                      length(placa) BETWEEN 5 AND 8
                      AND placa = upper(placa)
                      AND placa NOT GLOB '*[^A-Z0-9]*'
                    )
                  ),
  tipo_vehiculo   TEXT NOT NULL REFERENCES tipos_vehiculo(codigo) ON UPDATE CASCADE,
  parqueadero     TEXT NOT NULL REFERENCES parques(codigo) ON UPDATE CASCADE,
  ingreso_en      TEXT NOT NULL CHECK (ingreso_en IS datetime(ingreso_en)),
  registrado_por  TEXT NOT NULL REFERENCES usuarios(id) ON UPDATE CASCADE,
  creado_en       TEXT NOT NULL CHECK (creado_en IS datetime(creado_en))
) STRICT, WITHOUT ROWID;

INSERT INTO ingresos_nueva
  (id, codigo, placa, tipo_vehiculo, parqueadero, ingreso_en, registrado_por, creado_en)
SELECT id, codigo, placa, tipo_vehiculo, parqueadero, ingreso_en, registrado_por, creado_en
FROM ingresos;

CREATE TABLE tiquetes_nueva (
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
                 (
                   tipo = 'INGRESO'
                   AND length(codigo) BETWEEN 1 AND 30
                   AND codigo = upper(codigo)
                   AND codigo NOT GLOB '*[^A-Z0-9_-]*'
                 )
                 OR (
                   tipo = 'SALIDA'
                   AND codigo GLOB 'SAL-[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]-[0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F][0-9A-F]'
                 )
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

INSERT INTO tiquetes_nueva
  (id, codigo, tipo, ingreso_id, salida_id, contenido, estado, creado_en, impreso_en, impreso_por)
SELECT id, codigo, tipo, ingreso_id, salida_id, contenido, estado, creado_en, impreso_en, impreso_por
FROM tiquetes;

DROP TABLE tiquetes;
DROP TABLE ingresos;
ALTER TABLE ingresos_nueva RENAME TO ingresos;
ALTER TABLE tiquetes_nueva RENAME TO tiquetes;

CREATE INDEX ix_ingresos_placa   ON ingresos (placa);
CREATE INDEX ix_ingresos_ingreso ON ingresos (ingreso_en);
CREATE INDEX ix_ingresos_parque  ON ingresos (parqueadero, tipo_vehiculo);
CREATE INDEX ix_tiquetes_ingreso ON tiquetes (ingreso_id);
CREATE INDEX ix_tiquetes_salida  ON tiquetes (salida_id);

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
    WHEN NEW.segundos_permanencia < 900
      AND (NEW.horas_cobradas <> 0 OR NEW.total <> 0)
      THEN RAISE(ABORT, 'Permanencia menor a 15 minutos no se cobra')
    WHEN NEW.segundos_permanencia >= 900 AND NEW.modalidad = 'HORA_FRACCION'
      AND (
        NEW.horas_cobradas <> (NEW.segundos_permanencia + 3599) / 3600
        OR NEW.total <> NEW.horas_cobradas * NEW.valor_tarifa
      )
      THEN RAISE(ABORT, 'Calculo por hora o fraccion invalido')
    WHEN NEW.segundos_permanencia >= 900 AND NEW.modalidad = 'TARIFA_UNICA'
      AND (
        NEW.horas_cobradas <> 0
        OR NEW.total <> CASE
          WHEN NEW.segundos_permanencia > 43200 THEN NEW.valor_tarifa * 2
          ELSE NEW.valor_tarifa
        END
      )
      THEN RAISE(ABORT, 'Calculo de tarifa unica invalido')
  END;
END;

COMMIT;
