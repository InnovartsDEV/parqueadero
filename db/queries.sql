-- Garita · consultas de operacion y cierre (dos parques)
-- Ejecutar con:  sqlite3 -header -column parqueadero.db ".read queries.sql"
-- Los valores esperados corresponden a los datos demo del 2026-12-30:
--   Parque Central (P1): 4 liquidaciones, total 70.000.
--   Parque Norte   (P2): 3 liquidaciones, total 45.000.
--   Total global:        7 liquidaciones, total 115.000.

-- 1. Usuarios registrados ---------------------------------------------------
SELECT id, nombre_completo, tipo_documento, numero_documento, rol, activo
FROM usuarios
ORDER BY id;

-- 2. Parques donde se parquea -----------------------------------------------
SELECT id, codigo, nombre, direccion, activo
FROM parques
ORDER BY id;

-- 3. Tarifas vigentes por parque y tipo de vehiculo --------------------------
--    Esperado: 8 filas (4 tipos en cada uno de los 2 parques).
SELECT parque_codigo, parque_nombre, tipo_vehiculo, tipo_nombre,
       tarifa_id, valor_hora, vigente_desde
FROM v_tarifas_vigentes
ORDER BY parque_id, orden;

-- 4. Historial de tarifas por parque (incluye vigencias cerradas) ------------
--    Esperado: 9 filas (5 de P1 con la historica de carro, 4 de P2).
SELECT t.id, p.codigo AS parque_codigo, t.tipo_vehiculo, t.valor_hora,
       t.vigente_desde, COALESCE(t.vigente_hasta, 'vigente') AS vigente_hasta,
       u.nombre_completo AS creado_por
FROM tarifas t
JOIN parques p ON p.id = t.parque_id
LEFT JOIN usuarios u ON u.id = t.creado_por
ORDER BY p.id, t.tipo_vehiculo, t.vigente_desde;

-- 5. Vehiculos en patio ahora por parque (estimado con la tarifa vigente) ----
--    Nota: minutos y total cambian con la hora real de ejecucion.
SELECT parque_codigo, placa, tipo_nombre, entrada_en, minutos_transcurridos,
       valor_hora, horas_fraccion_estimadas, total_estimado, usuario_entrada
FROM v_estancias_activas
ORDER BY parque_codigo, entrada_en;

-- 6. Historial completo de entradas por parque (abiertas y finalizadas) ------
SELECT parque_codigo, estancia_id, placa, tipo_nombre, entrada_en,
       usuario_entrada, estado, salida_en, fecha_salida, usuario_salida
FROM v_historial_entradas
ORDER BY parque_codigo, entrada_en, estancia_id;

-- 7. Liquidaciones: parque, tipo de tarifa, hora o fraccion y pagos ----------
--    Esperado: 7 liquidaciones, total 115.000.
SELECT parque_codigo, liquidacion_id, fecha_salida, placa, tipo_nombre,
       tarifa_hora, entrada_en, salida_en, minutos_estadia, horas_fraccion,
       total, metodo_pago, monto_efectivo, monto_transferencia,
       monto_validacion, entidad_valida, usuario_entrada, usuario_salida
FROM v_liquidaciones_detalle
ORDER BY fecha_salida, parque_codigo, salida_en, liquidacion_id;

-- 8. Liquidacion agregada por dia, parque y tipo de tarifa -------------------
--    Esperado 2026-12-30:
--      P1 camion     10.000/h  1 liq  3 h  30.000
--      P1 carro       5.000/h  3 liq  8 h  40.000
--      P2 camioneta   6.000/h  1 liq  5 h  30.000
--      P2 carro       5.000/h  1 liq  2 h  10.000
--      P2 moto        2.500/h  1 liq  2 h   5.000
SELECT fecha_salida, parque_codigo, parque_nombre, tipo_vehiculo,
       tipo_nombre, tarifa_hora, liquidaciones, minutos_estadia,
       horas_fraccion, total, efectivo, transferencia, validacion
FROM v_liquidacion_por_tipo
ORDER BY fecha_salida, parque_codigo, tipo_vehiculo, tarifa_hora;

-- 9. Recaudo diario por parque ------------------------------------------------
--    Esperado 2026-12-30:
--      P1: 4 liq, 11 h, efectivo 35.000, transferencia 20.000,
--          validacion 15.000, total 70.000, promedio 17.500.
--      P2: 3 liq,  9 h, efectivo  9.000, transferencia      0,
--          validacion 36.000, total 45.000, promedio 15.000.
SELECT fecha_salida, parque_codigo, parque_nombre, liquidaciones,
       horas_fraccion, efectivo, transferencia, validacion,
       total_recaudado, validaciones, validaciones_parciales,
       validaciones_totales, promedio_por_vehiculo
FROM v_recaudo_por_parque
ORDER BY fecha_salida, parque_codigo;

-- 10. Recaudo diario global (suma de todos los parques) ----------------------
--     Esperado 2026-12-30: 7 liq, 20 h, efectivo 44.000, transferencia 20.000,
--     validacion 51.000, total 115.000, promedio 16.429.
SELECT fecha_salida, liquidaciones, horas_fraccion, efectivo, transferencia,
       validacion, total_recaudado, validaciones, validaciones_parciales,
       validaciones_totales, promedio_por_vehiculo
FROM v_recaudo_diario
ORDER BY fecha_salida;

-- 11. Total recaudado en una fecha especifica --------------------------------
--     Esperado para 2026-12-30: una fila con total 115.000.
SELECT fecha_salida, liquidaciones, horas_fraccion, efectivo, transferencia,
       validacion, total_recaudado, validaciones, promedio_por_vehiculo
FROM v_recaudo_diario
WHERE fecha_salida = '2026-12-30';

-- 12. Cierre del dia calendario actual por parque (America/Bogota) -----------
--     Hoy (2026-12-30): P1 total 70.000 y P2 total 45.000.
--     Si se ejecuta otro dia, devuelve los parques activos en ceros.
SELECT parque_codigo, parque_nombre, fecha, liquidaciones, horas_fraccion,
       efectivo, transferencia, validacion, total_recaudado, validaciones
FROM v_cierre_por_parque_actual
ORDER BY parque_codigo;

-- 13. Cierre del dia calendario actual global (America/Bogota) ----------------
--     Hoy (2026-12-30) debe dar total_recaudado = 115.000.
--     Si se ejecuta otro dia, devuelve una fila en ceros.
SELECT fecha, liquidaciones, horas_fraccion, efectivo, transferencia,
       validacion, total_recaudado, validaciones
FROM v_cierre_dia_actual;

-- 14. Entradas de dias anteriores que siguen en patio (operacion 24/7) ------
SELECT parque_codigo, placa, tipo_nombre, entrada_en, minutos_transcurridos,
       horas_fraccion_estimadas, total_estimado
FROM v_estancias_activas
WHERE date(entrada_en) < date('now', '-5 hours')
ORDER BY parque_codigo, entrada_en;
