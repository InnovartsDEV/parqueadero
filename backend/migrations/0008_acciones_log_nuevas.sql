-- Nuevas acciones de auditoría: reimpresión de tiquetes y cambio del texto QR.

BEGIN;

ALTER TABLE log_auditoria RENAME TO log_auditoria_old;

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
                   'REPORTE_EXPORTADO',
                   'INGRESO_MARCADO_EQUIVOCADO',
                   'SALIDA_MARCADA_EQUIVOCADA',
                   'INGRESO_CORREGIDO',
                   'TIQUETE_INGRESO_REIMPRESO',
                   'TIQUETE_SALIDA_REIMPRESO',
                   'QR_TEXTO_MODIFICADO'
                 )),
  detalle        TEXT NOT NULL CHECK (length(trim(detalle)) > 0)
) STRICT, WITHOUT ROWID;

INSERT INTO log_auditoria
  (id, usuario_id, usuario_email, usuario_cedula, fecha_hora, accion, detalle)
SELECT id, usuario_id, usuario_email, usuario_cedula, fecha_hora, accion, detalle
FROM log_auditoria_old;

DROP TABLE log_auditoria_old;

CREATE INDEX ix_log_fecha   ON log_auditoria (fecha_hora);
CREATE INDEX ix_log_usuario ON log_auditoria (usuario_id);
CREATE INDEX ix_log_accion  ON log_auditoria (accion);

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

COMMIT;
