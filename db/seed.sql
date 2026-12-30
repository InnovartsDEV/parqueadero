-- Garita · datos demo para parqueadero 24/7 con dos parques
-- Fecha de referencia de la demo: 2026-12-30 (America/Bogota, UTC-5).
-- Incluye:
--   * 2 parques: P1 Parque Central y P2 Parque Norte (nombres demo editables)
--   * 4 usuarios operadores
--   * 4 tipos de vehiculo y tarifas vigentes por parque
--     (5 tarifas para P1, incluida una historica de carro; 4 para P2)
--   * 11 estancias: 7 liquidadas y 4 aun en patio, repartidas entre los parques
--   * 1 salida que entro el 2026-12-29 y salio el 2026-12-30 (cruza medianoche)
--   * 1 vehiculo que entro el 2026-12-29 y sigue en patio (turno 24/7)

PRAGMA foreign_keys = ON;

BEGIN IMMEDIATE;

-- Parques -------------------------------------------------------------------
INSERT INTO parques (id, codigo, nombre, direccion, activo, creado_en) VALUES
  (1, 'P1', 'Parque Central', NULL, 1, '2026-10-30 08:00:00'),
  (2, 'P2', 'Parque Norte',   NULL, 1, '2026-10-30 08:05:00');

-- Usuarios ------------------------------------------------------------------
INSERT INTO usuarios (id, nombre_completo, tipo_documento, numero_documento, rol, activo, creado_en) VALUES
  (1, 'Laura Gómez',      'CC', '1020334556', 'operador', 1, '2026-10-30 09:00:00'),
  (2, 'Andrés Salazar',   'CC', '1032456789', 'operador', 1, '2026-10-30 09:15:00'),
  (3, 'Valentina Ríos',   'CE', '512345',     'operador', 1, '2026-10-30 09:30:00'),
  (4, 'Camilo Restrepo',  'CC', '1017234890', 'operador', 1, '2026-10-30 09:45:00');

-- Tipos de vehiculo ---------------------------------------------------------
INSERT INTO tipos_vehiculo (codigo, nombre, orden, activo) VALUES
  ('carro',     'Carro',     1, 1),
  ('moto',      'Moto',      2, 1),
  ('camioneta', 'Camioneta', 3, 1),
  ('camion',    'Camión',    4, 1);

-- Tarifas por parque --------------------------------------------------------
-- Parque Central (P1):
--   tarifa 1: precio anterior del carro (solo historial, ya no esta vigente).
--   tarifas 2 a 5: vigentes desde 2026-12-01 00:00:00.
-- Parque Norte (P2):
--   tarifas 6 a 9: vigentes desde 2026-12-01 00:00:00.
-- Cada parque tiene su propio historial; los valores demo son iguales en ambos.
INSERT INTO tarifas (id, parque_id, tipo_vehiculo, valor_hora, vigente_desde, vigente_hasta, creado_por, creado_en) VALUES
  (1, 1, 'carro',     4500,  '2026-11-01 00:00:00', '2026-12-01 00:00:00', 1, '2026-11-01 00:00:00'),
  (2, 1, 'carro',     5000,  '2026-12-01 00:00:00', NULL,                  1, '2026-12-01 00:00:00'),
  (3, 1, 'moto',      2500,  '2026-12-01 00:00:00', NULL,                  1, '2026-12-01 00:00:00'),
  (4, 1, 'camioneta', 6000,  '2026-12-01 00:00:00', NULL,                  1, '2026-12-01 00:00:00'),
  (5, 1, 'camion',    10000, '2026-12-01 00:00:00', NULL,                  1, '2026-12-01 00:00:00'),
  (6, 2, 'carro',     5000,  '2026-12-01 00:00:00', NULL,                  1, '2026-12-01 00:00:00'),
  (7, 2, 'moto',      2500,  '2026-12-01 00:00:00', NULL,                  1, '2026-12-01 00:00:00'),
  (8, 2, 'camioneta', 6000,  '2026-12-01 00:00:00', NULL,                  1, '2026-12-01 00:00:00'),
  (9, 2, 'camion',    10000, '2026-12-01 00:00:00', NULL,                  1, '2026-12-01 00:00:00');

-- Estancias (historial de entradas) -----------------------------------------
-- parque_id indica donde se parquea el vehiculo. La fecha de entrada es
-- independiente del dia de caja; por eso hay entradas del 2026-12-29 que siguen
-- en patio o que salieron el 2026-12-30.
INSERT INTO estancias (id, parque_id, placa, tipo_vehiculo, entrada_en, usuario_entrada_id, creado_en, observaciones) VALUES
  (1,  1, 'DKP418', 'carro',     '2026-12-29 23:10:00', 4, '2026-12-29 23:10:00', 'Entrada turno nocturno'),
  (2,  2, 'CJZ552', 'carro',     '2026-12-30 07:24:00', 3, '2026-12-30 07:24:00', NULL),
  (3,  1, 'TQS410', 'camion',    '2026-12-30 07:15:00', 4, '2026-12-30 07:15:00', NULL),
  (4,  2, 'GTR604', 'camioneta', '2026-12-30 06:30:00', 4, '2026-12-30 06:30:00', NULL),
  (5,  1, 'LKM119', 'carro',     '2026-12-30 11:07:00', 2, '2026-12-30 11:07:00', NULL),
  (6,  1, 'HBD720', 'carro',     '2026-12-30 08:57:00', 1, '2026-12-30 08:57:00', NULL),
  (7,  2, 'RQT83C', 'moto',      '2026-12-30 12:23:00', 3, '2026-12-30 12:23:00', NULL),
  (8,  1, 'NRT905', 'camioneta', '2026-12-29 22:40:00', 1, '2026-12-29 22:40:00', 'Sigue en patio; turno 24/7'),
  (9,  2, 'PXT318', 'carro',     '2026-12-30 10:18:00', 1, '2026-12-30 10:18:00', NULL),
  (10, 1, 'KLM482', 'carro',     '2026-12-30 11:42:00', 2, '2026-12-30 11:42:00', NULL),
  (11, 2, 'JHG27D', 'moto',      '2026-12-30 13:13:00', 3, '2026-12-30 13:13:00', NULL);

-- Liquidaciones -------------------------------------------------------------
-- minutos_estadia, horas_fraccion, total, monto_efectivo, monto_transferencia
-- y fecha_salida son columnas generadas: aqui solo se ingresan los datos base.
-- El parque del cobro es el de la estancia; tarifa_id debe ser de ese parque.
--
-- Reparto demo:
--   Parque Central (P1): ids 1, 3, 5 y 6 -> 4 liquidaciones, total 70.000.
--   Parque Norte   (P2): ids 2, 4 y 7    -> 3 liquidaciones, total 45.000.
--
-- id 1: DKP418 cruza medianoche (23:10 -> 01:20 = 130 min = 3 h * 5000 = 15.000).
-- id 2: CJZ552 61 min -> 2 h (regla de hora o fraccion).
-- resto: mismos recorridos del demo de la app, con hora fija de referencia 14:00.
INSERT INTO liquidaciones (
  id, estancia_id, usuario_salida_id, tarifa_id,
  entrada_en, salida_en, valor_hora,
  metodo_pago, monto_validacion, entidad_valida, creado_en
) VALUES
  (1, 1, 2, 2, '2026-12-29 23:10:00', '2026-12-30 01:20:00', 5000,  'transferencia', 0,     NULL,                          '2026-12-30 01:20:00'),
  (2, 2, 1, 6, '2026-12-30 07:24:00', '2026-12-30 08:25:00', 5000,  'validacion',    6000,  'Restaurante El Fogón',        '2026-12-30 08:25:00'),
  (3, 3, 4, 5, '2026-12-30 07:15:00', '2026-12-30 09:20:00', 10000, 'efectivo',      0,     NULL,                          '2026-12-30 09:20:00'),
  (4, 4, 2, 8, '2026-12-30 06:30:00', '2026-12-30 10:50:00', 6000,  'validacion',    30000, 'Centro Comercial Plaza Norte','2026-12-30 10:50:00'),
  (5, 5, 1, 2, '2026-12-30 11:07:00', '2026-12-30 11:55:00', 5000,  'transferencia', 0,     NULL,                          '2026-12-30 11:55:00'),
  (6, 6, 1, 2, '2026-12-30 08:57:00', '2026-12-30 12:42:00', 5000,  'validacion',    15000, 'Clínica San Rafael',          '2026-12-30 12:42:00'),
  (7, 7, 1, 7, '2026-12-30 12:23:00', '2026-12-30 13:35:00', 2500,  'efectivo',      0,     NULL,                          '2026-12-30 13:35:00');

COMMIT;
