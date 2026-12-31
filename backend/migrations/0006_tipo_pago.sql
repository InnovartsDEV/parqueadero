-- Tipo de pago registrado en cada salida.
-- Los registros existentes quedan como EFECTIVO por defecto.

ALTER TABLE salidas
ADD COLUMN tipo_pago TEXT NOT NULL DEFAULT 'EFECTIVO'
CHECK (tipo_pago IN ('EFECTIVO', 'TRANSFERENCIA', 'DATAFONO'));
