# Garita · base de datos SQLite (parqueadero 24/7 con dos parques)

> **Prototipo inicial reemplazado.** El backend Tauri vigente usa `backend/migrations/0001_init.sql` (UUID, códigos de tiquete `ING-`/`SAL-`, tipos VEHICULO/MOTO, parqueaderos A/B, regla de 2 minutos y tarifa única MOTO B). Esta carpeta conserva el ejercicio exploratorio anterior (P1/P2, cuatro tipos de vehículo, IDs enteros); no usar `db/parqueadero.db` para la aplicación.

Esquema pequeño y autocontenido para guardar parques, usuarios, tarifas por parque y tipo de vehículo, entradas, liquidaciones con hora o fracción y el recaudo diario por parque y global. La base demo `parqueadero.db` se genera con `schema.sql` + `seed.sql` y se consulta con `queries.sql`.

> Esta carpeta es un entregable de base de datos independiente. La app web (`app.js`) sigue usando `localStorage`; todavía no hay backend que conecte la interfaz con SQLite.

## Archivos

| Archivo | Contenido |
| --- | --- |
| `schema.sql` | 6 tablas, restricciones, índices, 6 triggers y 9 vistas. |
| `seed.sql` | Datos demo del 2026-12-30: 2 parques, 4 usuarios, 4 tipos, 9 tarifas, 11 estancias y 7 liquidaciones. |
| `queries.sql` | 14 consultas: parques, tarifas, patio, historial, liquidaciones y cierres. |
| `parqueadero.db` | Base SQLite ya creada y poblada. |
| `diagrama-er.md` | Diagrama entidad-relación completo con atributos y cardinalidades. |

## Modelo

```mermaid
erDiagram
    parques ||--o{ estancias : "recibe entradas"
    parques ||--o{ tarifas : "define tarifas"
    usuarios ||--o{ estancias : "registra entrada"
    usuarios ||--o{ liquidaciones : "registra salida"
    usuarios ||--o{ tarifas : "crea"
    tipos_vehiculo ||--o{ tarifas : "tiene tarifas"
    tipos_vehiculo ||--o{ estancias : "clasifica"
    tarifas ||--o{ liquidaciones : "tarifa aplicada"
    estancias ||--o| liquidaciones : "se liquida una vez"
```

| Tabla | Qué guarda | Datos clave |
| --- | --- | --- |
| `parques` | Los parques o sedes donde se parquea. | `codigo` y `nombre` únicos, dirección opcional, activo. |
| `usuarios` | Operadores y administradores. | Nombre completo, tipo y número de documento, rol, activo. Documento único por tipo. |
| `tipos_vehiculo` | Catálogo fijo: carro, moto, camioneta, camión. | `codigo`, nombre, orden. |
| `tarifas` | Precio por hora de cada tipo de vehículo en cada parque, con historial de vigencias. | `parque_id`, `tipo_vehiculo`, `valor_hora`, `vigente_desde`, `vigente_hasta` (NULL = abierta). |
| `estancias` | Historial de entradas; cada vehículo pertenece a un parque. No tiene fecha de negocio ni estado redundante. | `parque_id`, placa normalizada, tipo, `entrada_en`, usuario que registró, observaciones. |
| `liquidaciones` | Salida cobrada, una por estancia. Guarda foto de tarifa y pago. | Tarifa aplicada, `valor_hora`, tiempos, total y desglose de pago. El parque se deriva de la estancia. |

Una estancia está **en patio** mientras no tenga fila en `liquidaciones`. Al liquidarla se inserta una sola fila (restricción `UNIQUE (estancia_id)`).

### Columnas calculadas por SQLite

En `liquidaciones` estos campos son `GENERATED ALWAYS AS ... STORED`; no se escriben a mano:

| Columna | Fórmula |
| --- | --- |
| `minutos_estadia` | `(epoch(salida_en) - epoch(entrada_en)) / 60`, división entera: descarta segundos, igual que la app. |
| `horas_fraccion` | `MAX(1, (minutos_estadia + 59) / 60)` = mínimo 1 hora, luego techo de `minutos / 60`. |
| `total` | `horas_fraccion * valor_hora`. |
| `monto_efectivo` | Efectivo: `total`. Validación: `total - monto_validacion`. Transferencia: `0`. |
| `monto_transferencia` | `total` si es transferencia; si no, `0`. |
| `fecha_salida` | `date(salida_en)`: fecha local de la salida; es la fecha de caja. |

Ejemplos de la regla de fracción: `00:00:00` → 1 h; `60:59` → 60 min → 1 h; `61:00` → 2 h; `61:59` → 61 min → 2 h.

## Reglas de negocio implementadas

### 1. Hora o fracción según el parque y el tipo de vehículo

Cada parque tiene su propio historial de tarifas por tipo de vehículo (`tarifas.parque_id` + `tarifas.tipo_vehiculo`). Al liquidar una estancia, un trigger comprueba que:

- la tarifa pertenezca al **mismo parque** de la estancia (`estancias.parque_id`);
- la tarifa sea del **mismo tipo de vehículo** de la estancia;
- `salida_en` esté dentro de `[vigente_desde, vigente_hasta)` de esa tarifa;
- `valor_hora` sea exactamente el de la tarifa.

El precio se toma al **momento de la salida**. Si la tarifa sube después, las liquidaciones ya registradas conservan su `valor_hora` y su `total`. Cada parque cierra la tarifa anterior con `vigente_hasta` y abre una nueva; las vigencias del mismo parque y tipo no pueden traslaparse (trigger + índice único parcial para la tarifa abierta). Dos parques distintos pueden tener precios y vigencias diferentes.

### 2. Parqueadero 24/7 y día de caja

- Cada entrada pertenece a un parque (`estancias.parque_id`); una placa no se comparte entre parques.
- Las entradas no tienen “día”: una estancia puede empezar un día y terminar otro.
- Un cobro pertenece al día calendario local de la **salida** (`fecha_salida = date(salida_en)`) y al parque de la estancia, sin importar cuándo entró el vehículo.
- Los vehículos que siguen en patio no son ingresos. `v_estancias_activas` muestra una estimación por parque con la tarifa vigente de ese parque y la hora actual; no suma al recaudo.
- No hay cierre forzado por medianoche ni límite de horario. `v_recaudo_por_parque` agrupa por fecha de salida y parque; `v_recaudo_diario` suma todos los parques por fecha; `v_cierre_por_parque_actual` y `v_cierre_dia_actual` devuelven el cierre de hoy (o filas en ceros si hoy no hubo salidas).
- Los totales diarios no se guardan duplicados en una tabla: se derivan de las liquidaciones, así no se desincronizan cuando entra dinero a cualquier hora.

### 3. Liquidación y formas de pago

- `efectivo`: todo el total entra como efectivo.
- `transferencia`: todo el total entra como transferencia.
- `validacion`: `monto_validacion` debe estar entre `1` y `total`; el saldo (`total - monto_validacion`) entra como efectivo. La entidad que valida es opcional.
- `monto_efectivo + monto_transferencia + monto_validacion = total` siempre.
- El cierre diario separa efectivo, transferencias y validaciones (con conteo de validaciones parciales y totales).

### 4. Integridad e inmutabilidad

- Todas las tablas son `STRICT`; los montos son enteros en COP (sin flotantes).
- Fechas en hora local de Colombia (`America/Bogota`, UTC-5, sin horario de verano), formato canónico `YYYY-MM-DD HH:MM:SS`.
- Las placas se guardan en mayúsculas, sin espacios, de 5 a 8 caracteres alfanuméricos.
- Una liquidación registrada no se actualiza ni se elimina (triggers). Los datos de entrada de una estancia ya liquidada tampoco cambian, incluido su parque.
- Un parque con estancias o tarifas no se puede borrar (claves foráneas); se desactiva con `activo = 0`.
- Los usuarios referenciados por movimientos no se pueden borrar; se desactivan con `activo = 0`.

## Vistas

| Vista | Para qué sirve |
| --- | --- |
| `v_tarifas_vigentes` | Tarifa actual de cada tipo de vehículo en cada parque activo. |
| `v_historial_entradas` | Todas las entradas con parque, estado (`en_patio` / `finalizada`) y datos de salida. |
| `v_estancias_activas` | Vehículos en patio por parque, minutos transcurridos, horas fracción estimadas y total estimado. |
| `v_liquidaciones_detalle` | Comprobante de cada liquidación: parque, tipo, tarifa, tiempos, total, pagos y usuarios. |
| `v_liquidacion_por_tipo` | Agregado por día, parque y tipo de tarifa: liquidaciones, minutos, horas fracción y montos. |
| `v_recaudo_por_parque` | Cierre por fecha de salida y parque: efectivo, transferencia, validación, total y promedio. |
| `v_recaudo_diario` | Cierre global por fecha de salida: suma de todos los parques. |
| `v_cierre_por_parque_actual` | Cierre del día calendario actual por parque activo, con ceros si no hay salidas. |
| `v_cierre_dia_actual` | Cierre global del día calendario actual (America/Bogota), con ceros si no hay salidas. |

## Demo incluida (2026-12-30)

- **2 parques** (nombres demo editables): `P1` Parque Central y `P2` Parque Norte.
- 4 usuarios operadores: Laura Gómez, Andrés Salazar, Valentina Ríos y Camilo Restrepo.
- Tarifas vigentes iguales en ambos parques: carro $5.000/h, moto $2.500/h, camioneta $6.000/h, camión $10.000/h. Parque Central tiene además una tarifa histórica de carro a $4.500/h (vigente en noviembre de 2026) para mostrar el historial. En total: 8 tarifas vigentes y 9 filas en `tarifas`.
- 11 estancias: 7 liquidadas y 4 en patio.
  - Parque Central: 4 liquidadas y 2 en patio (`NRT905` y `KLM482`).
  - Parque Norte: 3 liquidadas y 2 en patio (`PXT318` y `JHG27D`).
- Caso 24/7 cerrado: `DKP418` (Parque Central) entró el **2026-12-29 23:10** y salió el **2026-12-30 01:20**; 130 min → 3 h × $5.000 = **$15.000**, contados en el recaudo del 30.
- Caso 24/7 abierto: `NRT905` (Parque Central) entró el **2026-12-29 22:40** y sigue en patio.
- Caso de fracción: `CJZ552` (Parque Norte) duró 61 min → 2 h.

### Cierre del 2026-12-30

| Fecha | Parque | Liquidaciones | Horas fracción | Efectivo | Transferencia | Validación | Total recaudado |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2026-12-30 | P1 Parque Central | 4 | 11 | $35.000 | $20.000 | $15.000 | **$70.000** |
| 2026-12-30 | P2 Parque Norte | 3 | 9 | $9.000 | $0 | $36.000 | **$45.000** |
| | **Total global** | **7** | **20** | **$44.000** | **$20.000** | **$51.000** | **$115.000** |

| Parque | Tipo | Tarifa/h | Liquidaciones | Minutos | Horas fracción | Total |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Parque Central | Camión | $10.000 | 1 | 125 | 3 | $30.000 |
| Parque Central | Carro | $5.000 | 3 | 403 | 8 | $40.000 |
| Parque Norte | Camioneta | $6.000 | 1 | 260 | 5 | $30.000 |
| Parque Norte | Carro | $5.000 | 1 | 61 | 2 | $10.000 |
| Parque Norte | Moto | $2.500 | 1 | 72 | 2 | $5.000 |
| **Total** | | | **7** | **921** | **20** | **$115.000** |

Las 3 validaciones suman $51.000: dos parciales (`CJZ552` en P2 y `HBD720` en P1, con saldo en efectivo) y una total (`GTR604` en P2). Los valores de `v_estancias_activas` dependen de la hora real de consulta; al corte de ejemplo de las 14:00 del 2026-12-30 sumaban $133.500 ($111.000 en P1 y $22.500 en P2), pero no hacen parte del recaudo.

## Cómo regenerar y consultar

Requiere SQLite 3.37 o superior (probado con 3.50.6). Desde la carpeta `db`:

```powershell
Remove-Item .\parqueadero.db -ErrorAction SilentlyContinue
sqlite3 .\parqueadero.db ".read schema.sql" ".read seed.sql"
sqlite3 -header -column .\parqueadero.db ".read queries.sql"
```

`schema.sql` y `seed.sql` están en UTF-8. En una consola Windows antigua puede verse mal un acento; en PowerShell conviene ejecutar antes `[Console]::OutputEncoding = [Text.Encoding]::UTF8`.

## Operaciones frecuentes

Las siguientes sentencias son ejemplos: ajusta IDs, parques, horas y montos. En SQLite CLI activa `PRAGMA foreign_keys = ON;` en cada conexión.

### Registrar una entrada

`parque_id` es obligatorio. El ejemplo registra en Parque Central (id 1):

```sql
INSERT INTO estancias (parque_id, placa, tipo_vehiculo, entrada_en, usuario_entrada_id)
VALUES (1, 'ABC123', 'carro', datetime('now', '-5 hours'), 1);
```

### Cobrar una salida (ejemplo: estancia 8, Parque Central, efectivo, ahora)

```sql
INSERT INTO liquidaciones (
  estancia_id, usuario_salida_id, tarifa_id,
  entrada_en, salida_en, valor_hora,
  metodo_pago, monto_validacion, entidad_valida
)
SELECT e.id, 1, t.id, e.entrada_en, datetime('now', '-5 hours'), t.valor_hora,
       'efectivo', 0, NULL
FROM estancias e
JOIN tarifas t
  ON t.parque_id = e.parque_id
 AND t.tipo_vehiculo = e.tipo_vehiculo
 AND t.vigente_desde <= datetime('now', '-5 hours')
 AND (t.vigente_hasta IS NULL OR t.vigente_hasta > datetime('now', '-5 hours'))
WHERE e.id = 8;
```

Para transferencia usa `'transferencia'`. Para validación usa `'validacion'` y un `monto_validacion` entre 1 y el total; el resto queda como efectivo. El trigger rechaza la operación si la estancia ya fue liquidada, si la tarifa no es del mismo parque y tipo de vehículo, o si no estaba vigente a la salida.

### Cambiar una tarifa de un parque

Cierra la vigencia anterior y abre la nueva en la misma transacción, con el mismo instante de corte. El ejemplo cambia solo el carro de Parque Central (id 1); Parque Norte conserva su tarifa:

```sql
BEGIN IMMEDIATE;
UPDATE tarifas
   SET vigente_hasta = '2026-12-31 00:00:00'
 WHERE parque_id = 1
   AND tipo_vehiculo = 'carro'
   AND vigente_hasta IS NULL;
INSERT INTO tarifas (parque_id, tipo_vehiculo, valor_hora, vigente_desde, creado_por)
VALUES (1, 'carro', 5500, '2026-12-31 00:00:00', 1);
COMMIT;
```

La tarifa nueva aplica a las salidas de ese parque desde ese instante; las liquidaciones anteriores conservan la tarifa vieja.

## Límites

- No incluye facturación electrónica, impuestos, anulaciones ni ajustes contables; las liquidaciones son inmutables.
- No incluye control de cupos, celdas, turnos de caja ni asignación fija de usuarios a un parque.
- El catálogo admite más parques, pero la demo trae dos. No hay conexión con la app web ni servidor HTTP; este entregable es el modelo de datos y la base demo.
