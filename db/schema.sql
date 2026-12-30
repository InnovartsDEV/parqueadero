-- Garita · esquema SQLite para parqueadero 24/7 con varios parques
-- Zona horaria de negocio: America/Bogota (UTC-5, sin horario de verano).
-- Todas las fechas se guardan como hora local canonica: 'YYYY-MM-DD HH:MM:SS'.
-- Cada vehiculo entra a un parque (parques.id) y cada parque tiene sus propias
-- tarifas por tipo de vehiculo. El dia de caja de un cobro es la fecha local
-- de la SALIDA (liquidaciones.fecha_salida) dentro del parque de la estancia.

PRAGMA foreign_keys = ON;

-- ============================================================================
-- 1. Parques (sedes donde se parquea)
-- ============================================================================

CREATE TABLE parques (
  id          INTEGER PRIMARY KEY,
  codigo      TEXT NOT NULL UNIQUE CHECK (
                length(codigo) BETWEEN 2 AND 12
                AND codigo = upper(codigo)
                AND codigo NOT GLOB '*[^A-Z0-9]*'
              ),
  nombre      TEXT NOT NULL UNIQUE CHECK (length(trim(nombre)) BETWEEN 2 AND 60),
  direccion   TEXT CHECK (direccion IS NULL OR length(trim(direccion)) BETWEEN 5 AND 120),
  activo      INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0, 1)),
  creado_en   TEXT NOT NULL DEFAULT (datetime('now', '-5 hours'))
                CHECK (creado_en IS datetime(creado_en))
) STRICT;

CREATE INDEX ix_parques_activo ON parques (activo);

-- ============================================================================
-- 2. Usuarios (operadores y administradores)
-- ============================================================================

CREATE TABLE usuarios (
  id               INTEGER PRIMARY KEY,
  nombre_completo  TEXT NOT NULL CHECK (length(trim(nombre_completo)) >= 5),
  tipo_documento   TEXT NOT NULL CHECK (tipo_documento IN ('CC', 'CE', 'TI', 'PAS', 'NIT')),
  numero_documento TEXT NOT NULL,
  rol              TEXT NOT NULL DEFAULT 'operador' CHECK (rol IN ('operador', 'administrador')),
  activo           INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0, 1)),
  creado_en        TEXT NOT NULL DEFAULT (datetime('now', '-5 hours'))
                     CHECK (creado_en IS datetime(creado_en)),
  UNIQUE (tipo_documento, numero_documento),
  CHECK (
    (tipo_documento = 'PAS'
      AND length(numero_documento) BETWEEN 5 AND 20
      AND numero_documento NOT GLOB '*[^A-Z0-9]*')
    OR
    (tipo_documento IN ('CC', 'CE', 'TI', 'NIT')
      AND length(numero_documento) BETWEEN 5 AND 12
      AND numero_documento NOT GLOB '*[^0-9]*')
  )
) STRICT;

-- ============================================================================
-- 3. Tipos de vehiculo
-- ============================================================================

CREATE TABLE tipos_vehiculo (
  codigo TEXT PRIMARY KEY CHECK (codigo IN ('carro', 'moto', 'camioneta', 'camion')),
  nombre TEXT NOT NULL UNIQUE,
  orden  INTEGER NOT NULL UNIQUE CHECK (orden > 0),
  activo INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0, 1))
) STRICT;

-- ============================================================================
-- 4. Tarifas por parque y tipo de vehiculo (con historial de vigencias)
--    Cada parque define su precio. Cada cambio cierra la tarifa anterior y
--    abre una nueva para ese parque y tipo de vehiculo.
-- ============================================================================

CREATE TABLE tarifas (
  id             INTEGER PRIMARY KEY,
  parque_id      INTEGER NOT NULL REFERENCES parques(id) ON UPDATE CASCADE,
  tipo_vehiculo  TEXT NOT NULL REFERENCES tipos_vehiculo(codigo) ON UPDATE CASCADE,
  valor_hora     INTEGER NOT NULL CHECK (valor_hora BETWEEN 0 AND 1000000),
  vigente_desde  TEXT NOT NULL CHECK (vigente_desde IS datetime(vigente_desde)),
  vigente_hasta  TEXT CHECK (vigente_hasta IS NULL OR vigente_hasta IS datetime(vigente_hasta)),
  creado_por     INTEGER REFERENCES usuarios(id) ON UPDATE CASCADE,
  creado_en      TEXT NOT NULL DEFAULT (datetime('now', '-5 hours'))
                   CHECK (creado_en IS datetime(creado_en)),
  CHECK (vigente_hasta IS NULL OR vigente_hasta > vigente_desde)
) STRICT;

-- Solo puede haber una tarifa abierta (vigente_hasta NULL) por parque y tipo.
CREATE UNIQUE INDEX ux_tarifas_abierta_por_parque_tipo
  ON tarifas (parque_id, tipo_vehiculo)
  WHERE vigente_hasta IS NULL;

CREATE INDEX ix_tarifas_parque_tipo_vigencia
  ON tarifas (parque_id, tipo_vehiculo, vigente_desde, vigente_hasta);

-- ============================================================================
-- 5. Estancias: historial de entradas (abiertas y ya liquidadas)
--    Cada entrada pertenece a un parque. No llevan fecha de negocio: una
--    entrada puede cruzar la medianoche.
-- ============================================================================

CREATE TABLE estancias (
  id                 INTEGER PRIMARY KEY,
  parque_id          INTEGER NOT NULL REFERENCES parques(id) ON UPDATE CASCADE,
  placa              TEXT NOT NULL CHECK (
                       length(placa) BETWEEN 5 AND 8
                       AND placa = upper(placa)
                       AND placa NOT GLOB '*[^A-Z0-9]*'
                     ),
  tipo_vehiculo      TEXT NOT NULL REFERENCES tipos_vehiculo(codigo) ON UPDATE CASCADE,
  entrada_en         TEXT NOT NULL CHECK (entrada_en IS datetime(entrada_en)),
  usuario_entrada_id INTEGER NOT NULL REFERENCES usuarios(id) ON UPDATE CASCADE,
  creado_en          TEXT NOT NULL DEFAULT (datetime('now', '-5 hours'))
                       CHECK (creado_en IS datetime(creado_en)),
  observaciones      TEXT CHECK (observaciones IS NULL OR length(trim(observaciones)) BETWEEN 1 AND 200)
) STRICT;

CREATE INDEX ix_estancias_parque  ON estancias (parque_id);
CREATE INDEX ix_estancias_placa   ON estancias (placa);
CREATE INDEX ix_estancias_entrada ON estancias (entrada_en);
CREATE INDEX ix_estancias_tipo    ON estancias (tipo_vehiculo);

-- ============================================================================
-- 6. Liquidaciones: una por estancia finalizada.
--    Guardan una foto de la tarifa, del tiempo y del pago. El parque se deriva
--    de la estancia (liquidaciones -> estancias.parque_id).
--    Calculos automaticos:
--      minutos_estadia = segundos transcurridos / 60 (truncado, como la app)
--      horas_fraccion  = max(1, ceil(minutos_estadia / 60))
--      total           = horas_fraccion * valor_hora
-- ============================================================================

CREATE TABLE liquidaciones (
  id                INTEGER PRIMARY KEY,
  estancia_id       INTEGER NOT NULL UNIQUE
                      REFERENCES estancias(id) ON UPDATE CASCADE ON DELETE RESTRICT,
  usuario_salida_id INTEGER NOT NULL REFERENCES usuarios(id) ON UPDATE CASCADE,
  tarifa_id         INTEGER NOT NULL REFERENCES tarifas(id) ON UPDATE CASCADE,
  entrada_en        TEXT NOT NULL CHECK (entrada_en IS datetime(entrada_en)),
  salida_en         TEXT NOT NULL CHECK (salida_en IS datetime(salida_en)),
  valor_hora        INTEGER NOT NULL CHECK (valor_hora BETWEEN 0 AND 1000000),
  metodo_pago       TEXT NOT NULL CHECK (metodo_pago IN ('efectivo', 'transferencia', 'validacion')),
  monto_validacion  INTEGER NOT NULL DEFAULT 0 CHECK (monto_validacion >= 0),
  entidad_valida    TEXT CHECK (entidad_valida IS NULL OR length(trim(entidad_valida)) BETWEEN 1 AND 48),
  creado_en         TEXT NOT NULL DEFAULT (datetime('now', '-5 hours'))
                      CHECK (creado_en IS datetime(creado_en)),

  minutos_estadia   INTEGER GENERATED ALWAYS AS (
                      (strftime('%s', salida_en) - strftime('%s', entrada_en)) / 60
                    ) STORED,
  horas_fraccion    INTEGER GENERATED ALWAYS AS (
                      MAX(1, (minutos_estadia + 59) / 60)
                    ) STORED,
  total             INTEGER GENERATED ALWAYS AS (
                      horas_fraccion * valor_hora
                    ) STORED,
  monto_efectivo    INTEGER GENERATED ALWAYS AS (
                      CASE
                        WHEN metodo_pago = 'efectivo' THEN total
                        WHEN metodo_pago = 'validacion' THEN total - monto_validacion
                        ELSE 0
                      END
                    ) STORED,
  monto_transferencia INTEGER GENERATED ALWAYS AS (
                      CASE WHEN metodo_pago = 'transferencia' THEN total ELSE 0 END
                    ) STORED,
  fecha_salida      TEXT GENERATED ALWAYS AS (date(salida_en)) STORED,

  CHECK (salida_en >= entrada_en),
  CHECK (
    (metodo_pago = 'validacion' AND monto_validacion BETWEEN 1 AND total)
    OR
    (metodo_pago IN ('efectivo', 'transferencia') AND monto_validacion = 0)
  ),
  CHECK (entidad_valida IS NULL OR metodo_pago = 'validacion'),
  CHECK (monto_efectivo + monto_transferencia + monto_validacion = total)
) STRICT;

CREATE INDEX ix_liquidaciones_salida ON liquidaciones (salida_en);
CREATE INDEX ix_liquidaciones_fecha  ON liquidaciones (fecha_salida);
CREATE INDEX ix_liquidaciones_tarifa ON liquidaciones (tarifa_id);

-- ============================================================================
-- 7. Reglas de integridad con triggers
-- ============================================================================

-- 7.1 Una tarifa no puede traslaparse con otra del mismo parque y tipo.
CREATE TRIGGER trg_tarifas_sin_traslape_insert
BEFORE INSERT ON tarifas
FOR EACH ROW
WHEN EXISTS (
  SELECT 1
  FROM tarifas t
  WHERE t.parque_id = NEW.parque_id
    AND t.tipo_vehiculo = NEW.tipo_vehiculo
    AND NEW.vigente_desde < COALESCE(t.vigente_hasta, '9999-12-31 23:59:59')
    AND COALESCE(NEW.vigente_hasta, '9999-12-31 23:59:59') > t.vigente_desde
)
BEGIN
  SELECT RAISE(ABORT, 'La tarifa se traslapa con otra vigencia del mismo parque y tipo de vehiculo');
END;

CREATE TRIGGER trg_tarifas_sin_traslape_update
BEFORE UPDATE OF parque_id, tipo_vehiculo, vigente_desde, vigente_hasta ON tarifas
FOR EACH ROW
WHEN EXISTS (
  SELECT 1
  FROM tarifas t
  WHERE t.id <> OLD.id
    AND t.parque_id = NEW.parque_id
    AND t.tipo_vehiculo = NEW.tipo_vehiculo
    AND NEW.vigente_desde < COALESCE(t.vigente_hasta, '9999-12-31 23:59:59')
    AND COALESCE(NEW.vigente_hasta, '9999-12-31 23:59:59') > t.vigente_desde
)
BEGIN
  SELECT RAISE(ABORT, 'La tarifa se traslapa con otra vigencia del mismo parque y tipo de vehiculo');
END;

-- 7.2 La liquidacion debe usar la estancia real, la tarifa del mismo parque y
--     tipo de vehiculo de la estancia, y una tarifa vigente al momento de salir.
CREATE TRIGGER trg_liquidaciones_validar_insert
BEFORE INSERT ON liquidaciones
FOR EACH ROW
BEGIN
  SELECT CASE
    WHEN NOT EXISTS (SELECT 1 FROM estancias WHERE id = NEW.estancia_id)
      THEN RAISE(ABORT, 'estancia_id no existe')
    WHEN (SELECT entrada_en FROM estancias WHERE id = NEW.estancia_id) <> NEW.entrada_en
      THEN RAISE(ABORT, 'entrada_en debe coincidir con la estancia')
    WHEN NOT EXISTS (
      SELECT 1
      FROM estancias e
      JOIN tarifas t
        ON t.id = NEW.tarifa_id
       AND t.parque_id = e.parque_id
       AND t.tipo_vehiculo = e.tipo_vehiculo
      WHERE e.id = NEW.estancia_id
        AND t.valor_hora = NEW.valor_hora
        AND NEW.salida_en >= t.vigente_desde
        AND (t.vigente_hasta IS NULL OR NEW.salida_en < t.vigente_hasta)
    )
      THEN RAISE(ABORT, 'tarifa_id no corresponde al parque o tipo de vehiculo, o no estaba vigente a la salida')
  END;
END;

-- 7.3 Una liquidacion es un documento contable inmutable: no se edita ni se borra.
CREATE TRIGGER trg_liquidaciones_inmutable_update
BEFORE UPDATE ON liquidaciones
BEGIN
  SELECT RAISE(ABORT, 'Una liquidacion registrada no se modifica');
END;

CREATE TRIGGER trg_liquidaciones_inmutable_delete
BEFORE DELETE ON liquidaciones
BEGIN
  SELECT RAISE(ABORT, 'Una liquidacion registrada no se elimina');
END;

-- 7.4 Los datos de entrada de una estancia ya liquidada tampoco se cambian
--     (incluido el parque, porque define la tarifa aplicada).
CREATE TRIGGER trg_estancias_proteger_liquidada
BEFORE UPDATE ON estancias
FOR EACH ROW
WHEN EXISTS (SELECT 1 FROM liquidaciones WHERE estancia_id = OLD.id)
 AND (
   NEW.parque_id IS NOT OLD.parque_id
   OR NEW.placa IS NOT OLD.placa
   OR NEW.tipo_vehiculo IS NOT OLD.tipo_vehiculo
   OR NEW.entrada_en IS NOT OLD.entrada_en
   OR NEW.usuario_entrada_id IS NOT OLD.usuario_entrada_id
 )
BEGIN
  SELECT RAISE(ABORT, 'La estancia ya tiene liquidacion; no se pueden cambiar sus datos de entrada');
END;

-- ============================================================================
-- 8. Vistas de consulta
-- ============================================================================

-- 8.1 Tarifas vigentes ahora (America/Bogota) por parque y tipo de vehiculo.
CREATE VIEW v_tarifas_vigentes AS
WITH ahora(momento) AS (
  SELECT datetime('now', '-5 hours')
)
SELECT p.id             AS parque_id,
       p.codigo         AS parque_codigo,
       p.nombre         AS parque_nombre,
       tv.codigo        AS tipo_vehiculo,
       tv.nombre        AS tipo_nombre,
       tv.orden,
       t.id             AS tarifa_id,
       t.valor_hora,
       t.vigente_desde,
       (SELECT momento FROM ahora) AS consultado_en
FROM tipos_vehiculo tv
JOIN tarifas t
  ON t.tipo_vehiculo = tv.codigo
 AND t.vigente_desde <= (SELECT momento FROM ahora)
 AND (t.vigente_hasta IS NULL OR t.vigente_hasta > (SELECT momento FROM ahora))
JOIN parques p ON p.id = t.parque_id
WHERE tv.activo = 1
  AND p.activo = 1;

-- 8.2 Historial completo de entradas, con parque, estado y salida si existe.
CREATE VIEW v_historial_entradas AS
SELECT e.id                  AS estancia_id,
       e.parque_id,
       p.codigo              AS parque_codigo,
       p.nombre              AS parque_nombre,
       e.placa,
       e.tipo_vehiculo,
       tv.nombre             AS tipo_nombre,
       e.entrada_en,
       e.usuario_entrada_id,
       ue.nombre_completo    AS usuario_entrada,
       CASE WHEN l.id IS NULL THEN 'en_patio' ELSE 'finalizada' END AS estado,
       l.id                  AS liquidacion_id,
       l.salida_en,
       l.fecha_salida,
       l.usuario_salida_id,
       us.nombre_completo    AS usuario_salida,
       l.minutos_estadia,
       l.horas_fraccion,
       l.valor_hora,
       l.total
FROM estancias e
JOIN parques p        ON p.id = e.parque_id
JOIN tipos_vehiculo tv ON tv.codigo = e.tipo_vehiculo
JOIN usuarios ue      ON ue.id = e.usuario_entrada_id
LEFT JOIN liquidaciones l ON l.estancia_id = e.id
LEFT JOIN usuarios us     ON us.id = l.usuario_salida_id;

-- 8.3 Vehiculos en patio ahora, por parque, con tiempo transcurrido, hora o
--     fraccion y la tarifa vigente de su parque y tipo. Es una estimacion,
--     no dinero recaudado.
CREATE VIEW v_estancias_activas AS
WITH ahora(momento) AS (
  SELECT datetime('now', '-5 hours')
),
calc AS (
  SELECT e.id               AS estancia_id,
         e.parque_id,
         p.codigo           AS parque_codigo,
         p.nombre           AS parque_nombre,
         e.placa,
         e.tipo_vehiculo,
         tv.nombre          AS tipo_nombre,
         e.entrada_en,
         ue.nombre_completo AS usuario_entrada,
         MAX(0, (strftime('%s', a.momento) - strftime('%s', e.entrada_en)) / 60) AS minutos_transcurridos
  FROM estancias e
  CROSS JOIN ahora a
  JOIN parques p         ON p.id = e.parque_id
  JOIN tipos_vehiculo tv ON tv.codigo = e.tipo_vehiculo
  JOIN usuarios ue       ON ue.id = e.usuario_entrada_id
  WHERE NOT EXISTS (SELECT 1 FROM liquidaciones l WHERE l.estancia_id = e.id)
)
SELECT c.estancia_id,
       c.parque_id,
       c.parque_codigo,
       c.parque_nombre,
       c.placa,
       c.tipo_vehiculo,
       c.tipo_nombre,
       c.entrada_en,
       c.usuario_entrada,
       c.minutos_transcurridos,
       t.id       AS tarifa_id,
       t.valor_hora,
       MAX(1, (c.minutos_transcurridos + 59) / 60) AS horas_fraccion_estimadas,
       MAX(1, (c.minutos_transcurridos + 59) / 60) * t.valor_hora AS total_estimado
FROM calc c
LEFT JOIN tarifas t
  ON t.parque_id = c.parque_id
 AND t.tipo_vehiculo = c.tipo_vehiculo
 AND t.vigente_desde <= (SELECT momento FROM ahora)
 AND (t.vigente_hasta IS NULL OR t.vigente_hasta > (SELECT momento FROM ahora));

-- 8.4 Detalle de cada liquidacion (el comprobante persistido), con su parque.
CREATE VIEW v_liquidaciones_detalle AS
SELECT l.id                  AS liquidacion_id,
       l.fecha_salida,
       l.estancia_id,
       e.parque_id,
       p.codigo              AS parque_codigo,
       p.nombre              AS parque_nombre,
       e.placa,
       e.tipo_vehiculo,
       tv.nombre             AS tipo_nombre,
       l.tarifa_id,
       l.valor_hora          AS tarifa_hora,
       l.entrada_en,
       l.salida_en,
       l.minutos_estadia,
       l.horas_fraccion,
       l.total,
       l.metodo_pago,
       l.monto_efectivo,
       l.monto_transferencia,
       l.monto_validacion,
       l.entidad_valida,
       e.usuario_entrada_id,
       ue.nombre_completo    AS usuario_entrada,
       l.usuario_salida_id,
       us.nombre_completo    AS usuario_salida,
       l.creado_en
FROM liquidaciones l
JOIN estancias e      ON e.id = l.estancia_id
JOIN parques p        ON p.id = e.parque_id
JOIN tipos_vehiculo tv ON tv.codigo = e.tipo_vehiculo
JOIN usuarios ue      ON ue.id = e.usuario_entrada_id
JOIN usuarios us      ON us.id = l.usuario_salida_id;

-- 8.5 Liquidacion agregada por dia, parque y tipo de tarifa (tipo + valor hora).
CREATE VIEW v_liquidacion_por_tipo AS
SELECT fecha_salida,
       parque_id,
       parque_codigo,
       parque_nombre,
       tipo_vehiculo,
       tipo_nombre,
       tarifa_hora,
       COUNT(*)                    AS liquidaciones,
       SUM(minutos_estadia)        AS minutos_estadia,
       SUM(horas_fraccion)         AS horas_fraccion,
       SUM(total)                  AS total,
       SUM(monto_efectivo)         AS efectivo,
       SUM(monto_transferencia)    AS transferencia,
       SUM(monto_validacion)       AS validacion
FROM v_liquidaciones_detalle
GROUP BY fecha_salida, parque_id, parque_codigo, parque_nombre, tipo_vehiculo, tipo_nombre, tarifa_hora;

-- 8.6 Recaudo diario por parque: solo salidas liquidadas, agrupadas por fecha
--     local de salida y parque. Un cobro pertenece al dia en que sale el
--     vehiculo, aunque haya entrado antes o sea de otro parque.
CREATE VIEW v_recaudo_por_parque AS
SELECT fecha_salida,
       parque_id,
       parque_codigo,
       parque_nombre,
       COUNT(*)                    AS liquidaciones,
       SUM(horas_fraccion)         AS horas_fraccion,
       SUM(monto_efectivo)         AS efectivo,
       SUM(monto_transferencia)    AS transferencia,
       SUM(monto_validacion)       AS validacion,
       SUM(total)                  AS total_recaudado,
       SUM(CASE WHEN metodo_pago = 'validacion' THEN 1 ELSE 0 END) AS validaciones,
       SUM(CASE WHEN metodo_pago = 'validacion' AND monto_efectivo > 0 THEN 1 ELSE 0 END) AS validaciones_parciales,
       SUM(CASE WHEN metodo_pago = 'validacion' AND monto_efectivo = 0 THEN 1 ELSE 0 END) AS validaciones_totales,
       CAST(ROUND(AVG(total)) AS INTEGER) AS promedio_por_vehiculo
FROM v_liquidaciones_detalle
GROUP BY fecha_salida, parque_id, parque_codigo, parque_nombre;

-- 8.7 Recaudo diario global: suma de todos los parques por fecha de salida.
CREATE VIEW v_recaudo_diario AS
SELECT fecha_salida,
       COUNT(*)                    AS liquidaciones,
       SUM(horas_fraccion)         AS horas_fraccion,
       SUM(monto_efectivo)         AS efectivo,
       SUM(monto_transferencia)    AS transferencia,
       SUM(monto_validacion)       AS validacion,
       SUM(total)                  AS total_recaudado,
       SUM(CASE WHEN metodo_pago = 'validacion' THEN 1 ELSE 0 END) AS validaciones,
       SUM(CASE WHEN metodo_pago = 'validacion' AND monto_efectivo > 0 THEN 1 ELSE 0 END) AS validaciones_parciales,
       SUM(CASE WHEN metodo_pago = 'validacion' AND monto_efectivo = 0 THEN 1 ELSE 0 END) AS validaciones_totales,
       CAST(ROUND(AVG(total)) AS INTEGER) AS promedio_por_vehiculo
FROM v_liquidaciones_detalle
GROUP BY fecha_salida;

-- 8.8 Cierre del dia actual por parque (America/Bogota). Devuelve una fila por
--     parque activo, incluso si hoy no tuvo salidas (todo en cero).
CREATE VIEW v_cierre_por_parque_actual AS
WITH hoy(fecha) AS (
  SELECT date('now', '-5 hours')
)
SELECT p.id          AS parque_id,
       p.codigo      AS parque_codigo,
       p.nombre      AS parque_nombre,
       h.fecha,
       COUNT(l.liquidacion_id)                                      AS liquidaciones,
       COALESCE(SUM(l.horas_fraccion), 0)                           AS horas_fraccion,
       COALESCE(SUM(l.monto_efectivo), 0)                           AS efectivo,
       COALESCE(SUM(l.monto_transferencia), 0)                      AS transferencia,
       COALESCE(SUM(l.monto_validacion), 0)                         AS validacion,
       COALESCE(SUM(l.total), 0)                                    AS total_recaudado,
       COALESCE(SUM(CASE WHEN l.metodo_pago = 'validacion' THEN 1 ELSE 0 END), 0) AS validaciones
FROM parques p
CROSS JOIN hoy h
LEFT JOIN v_liquidaciones_detalle l
  ON l.parque_id = p.id
 AND l.fecha_salida = h.fecha
WHERE p.activo = 1
GROUP BY p.id, p.codigo, p.nombre, h.fecha;

-- 8.9 Cierre del dia calendario actual global (America/Bogota). Siempre
--     devuelve una fila, incluso si hoy no hay salidas (todo en cero).
CREATE VIEW v_cierre_dia_actual AS
WITH hoy(fecha) AS (
  SELECT date('now', '-5 hours')
)
SELECT h.fecha,
       COUNT(l.liquidacion_id)                                      AS liquidaciones,
       COALESCE(SUM(l.horas_fraccion), 0)                           AS horas_fraccion,
       COALESCE(SUM(l.monto_efectivo), 0)                           AS efectivo,
       COALESCE(SUM(l.monto_transferencia), 0)                      AS transferencia,
       COALESCE(SUM(l.monto_validacion), 0)                         AS validacion,
       COALESCE(SUM(l.total), 0)                                    AS total_recaudado,
       COALESCE(SUM(CASE WHEN l.metodo_pago = 'validacion' THEN 1 ELSE 0 END), 0) AS validaciones
FROM hoy h
LEFT JOIN v_liquidaciones_detalle l ON l.fecha_salida = h.fecha
GROUP BY h.fecha;
