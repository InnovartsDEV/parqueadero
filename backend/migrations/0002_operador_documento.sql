-- Operador registrado directamente: tipo de documento, nombre completo y
-- correo electronico opcional. Unicidad por (tipo_documento, numero).
-- La tabla usuarios se reconstruye porque SQLite no permite relajar CHECK
-- ni quitar NOT NULL con ALTER TABLE. Ejecutar con foreign_keys = OFF.

BEGIN;

CREATE TABLE usuarios_nuevo (
  id             TEXT PRIMARY KEY CHECK (
                   length(id) = 36
                   AND id = lower(id)
                   AND id NOT GLOB '*[^0-9a-f-]*'
                   AND substr(id, 9, 1) = '-'
                   AND substr(id, 14, 1) = '-'
                   AND substr(id, 19, 1) = '-'
                   AND substr(id, 24, 1) = '-'
                 ),
  tipo_documento TEXT NOT NULL CHECK (tipo_documento IN (
                   'CC', 'CE', 'TI', 'PAS', 'PEP', 'PPT', 'DNI', 'NIT', 'OTRO'
                 )),
  cedula         TEXT NOT NULL CHECK (
                   length(cedula) BETWEEN 1 AND 30
                   AND cedula = upper(cedula)
                   AND cedula NOT GLOB '*[^A-Z0-9-]*'
                 ),
  nombre_completo TEXT NOT NULL CHECK (length(trim(nombre_completo)) BETWEEN 2 AND 120),
  email          TEXT COLLATE NOCASE UNIQUE
                   CHECK (email IS NULL OR length(trim(email)) BETWEEN 5 AND 254),
  perfil         TEXT NOT NULL CHECK (perfil IN ('ADMINISTRADOR', 'OPERADOR')),
  estado         TEXT NOT NULL DEFAULT 'ACTIVO' CHECK (estado IN ('ACTIVO', 'INACTIVO')),
  creado_en      TEXT NOT NULL CHECK (creado_en IS datetime(creado_en)),
  actualizado_en TEXT NOT NULL CHECK (actualizado_en IS datetime(actualizado_en)),
  UNIQUE (tipo_documento, cedula)
) STRICT, WITHOUT ROWID;

INSERT INTO usuarios_nuevo (
  id, tipo_documento, cedula, nombre_completo, email, perfil, estado,
  creado_en, actualizado_en
)
SELECT
  id,
  'CC',
  upper(trim(cedula)),
  CASE
    WHEN perfil = 'ADMINISTRADOR' THEN 'Administrador'
    WHEN length(trim(COALESCE(email, ''))) > 0 THEN trim(email)
    ELSE 'Operador'
  END,
  email,
  perfil,
  estado,
  creado_en,
  actualizado_en
FROM usuarios;

DROP TABLE usuarios;
ALTER TABLE usuarios_nuevo RENAME TO usuarios;
CREATE INDEX ix_usuarios_estado ON usuarios (estado);

COMMIT;
