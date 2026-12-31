-- Datos de solicitud de facturación electrónica en la salida.

ALTER TABLE salidas
ADD COLUMN factura_electronica INTEGER NOT NULL DEFAULT 0
CHECK (factura_electronica IN (0, 1));

ALTER TABLE salidas ADD COLUMN factura_identificacion TEXT;
ALTER TABLE salidas ADD COLUMN factura_correo TEXT;
