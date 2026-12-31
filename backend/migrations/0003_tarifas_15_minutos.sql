-- Tarifas vigentes y regla de 15 minutos.
--   Parqueadero A: VEHICULO $9.400/h, MOTO $4.700/h.
--   Parqueadero B: VEHICULO $9.400/h, MOTO $6.000 (1 a 12 h) / $12.000 (mas de 12 h).
--   Permanencia menor a 15 minutos no se cobra.
--   MOTO-B con mas de 12 horas cobra el doble de la tarifa unica configurada.

BEGIN;

UPDATE tarifas
SET valor = 6000,
    actualizado_en = '2026-12-30 00:00:00'
WHERE parqueadero = 'B'
  AND tipo_vehiculo = 'MOTO'
  AND modalidad = 'TARIFA_UNICA';

DROP TRIGGER trg_salidas_validar_insert;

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
