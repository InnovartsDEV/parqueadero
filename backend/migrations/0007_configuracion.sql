-- Configuración general editable desde la vista de Tarifas.
-- Se usa para guardar, entre otros, el texto que codifica el QR de los tiquetes.

BEGIN;

CREATE TABLE configuracion (
  clave           TEXT PRIMARY KEY CHECK (length(trim(clave)) BETWEEN 2 AND 60),
  valor           TEXT NOT NULL,
  actualizado_por TEXT REFERENCES usuarios(id) ON UPDATE CASCADE,
  actualizado_en  TEXT NOT NULL CHECK (actualizado_en IS datetime(actualizado_en))
) STRICT, WITHOUT ROWID;

COMMIT;
