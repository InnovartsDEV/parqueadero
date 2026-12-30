# Garita · diagrama entidad-relación (dos parques)

Modelo de la base SQLite de `db/schema.sql`, ahora con el catálogo `parques`. Cada vehículo entra a un parque y cada parque maneja sus propias tarifas por tipo de vehículo. Las vistas no son entidades: se derivan de estas seis tablas.

```mermaid
erDiagram
    parques {
        INTEGER id PK
        TEXT codigo "UNIQUE: P1, P2"
        TEXT nombre "Parque Central, Parque Norte"
        TEXT direccion "opcional"
        INTEGER activo "1 activo, 0 inactivo"
        TEXT creado_en "hora local Colombia"
    }

    usuarios {
        INTEGER id PK
        TEXT nombre_completo "minimo 5 caracteres"
        TEXT tipo_documento "CC, CE, TI, PAS o NIT"
        TEXT numero_documento "UNIQUE junto con tipo_documento"
        TEXT rol "operador o administrador"
        INTEGER activo "1 activo, 0 inactivo"
        TEXT creado_en "hora local Colombia"
    }

    tipos_vehiculo {
        TEXT codigo PK "carro, moto, camioneta o camion"
        TEXT nombre "nombre visible"
        INTEGER orden "orden de presentacion"
        INTEGER activo "1 activo, 0 inactivo"
    }

    tarifas {
        INTEGER id PK
        INTEGER parque_id FK "parque que define la tarifa"
        TEXT tipo_vehiculo FK "tipo de vehiculo tarifado"
        INTEGER valor_hora "COP por hora o fraccion"
        TEXT vigente_desde "inicio de vigencia inclusive"
        TEXT vigente_hasta "NULL = tarifa abierta"
        INTEGER creado_por FK "usuario que crea la tarifa, opcional"
        TEXT creado_en "hora local Colombia"
    }

    estancias {
        INTEGER id PK
        INTEGER parque_id FK "parque donde se parquea"
        TEXT placa "mayusculas, 5 a 8 alfanumericos"
        TEXT tipo_vehiculo FK "tipo de vehiculo"
        TEXT entrada_en "fecha y hora local de entrada"
        INTEGER usuario_entrada_id FK "usuario que registra la entrada"
        TEXT creado_en "hora local Colombia"
        TEXT observaciones "opcional"
    }

    liquidaciones {
        INTEGER id PK
        INTEGER estancia_id FK "UNIQUE: una liquidacion por estancia"
        INTEGER usuario_salida_id FK "usuario que cobra la salida"
        INTEGER tarifa_id FK "tarifa aplicada del parque de la estancia"
        TEXT entrada_en "snapshot de la entrada"
        TEXT salida_en "fecha y hora local de salida"
        INTEGER valor_hora "snapshot de la tarifa"
        TEXT metodo_pago "efectivo, transferencia o validacion"
        INTEGER monto_validacion "0 si no es validacion"
        TEXT entidad_valida "opcional, solo validacion"
        TEXT creado_en "hora local Colombia"
        INTEGER minutos_estadia "GENERADA: segundos / 60"
        INTEGER horas_fraccion "GENERADA: max(1, techo(minutos / 60))"
        INTEGER total "GENERADA: horas_fraccion * valor_hora"
        INTEGER monto_efectivo "GENERADA: efectivo o saldo de validacion"
        INTEGER monto_transferencia "GENERADA: total si es transferencia"
        TEXT fecha_salida "GENERADA: date(salida_en), fecha de caja"
    }

    parques ||--o{ tarifas : "define tarifas"
    parques ||--o{ estancias : "recibe entradas"
    usuarios ||--o{ estancias : "registra entrada"
    usuarios ||--o{ liquidaciones : "cobra salida"
    usuarios |o--o{ tarifas : "crea"
    tipos_vehiculo ||--o{ tarifas : "tiene tarifas"
    tipos_vehiculo ||--o{ estancias : "clasifica"
    tarifas ||--o{ liquidaciones : "se aplica en"
    estancias ||--o| liquidaciones : "se liquida una vez"
```

## Cómo se lee

- **`parques` 1:N `estancias`**: cada vehículo entra a un solo parque; cada parque recibe muchas entradas. `estancias.parque_id` es obligatorio.
- **`parques` 1:N `tarifas`**: cada parque define su propio historial de precios. Un mismo tipo de vehículo puede costar distinto en cada parque.
- **`tipos_vehiculo` 1:N `tarifas`**: dentro de cada parque, cada tipo tiene varias vigencias, pero solo una abierta (`vigente_hasta IS NULL`).
- **`usuarios` 1:N `estancias`**: un usuario registra muchas entradas; cada entrada tiene un responsable.
- **`usuarios` 1:N `liquidaciones`**: un usuario cobra muchas salidas; cada liquidación tiene un responsable.
- **`usuarios` 0..1:N `tarifas`**: un usuario puede crear tarifas; `creado_por` es opcional.
- **`tipos_vehiculo` 1:N `estancias`**: cada vehículo pertenece a uno de los cuatro tipos.
- **`tarifas` 1:N `liquidaciones`**: cada cobro usa una tarifa del mismo parque y tipo de la estancia; la liquidación guarda `valor_hora` como foto para que un cambio posterior no altere el cobro.
- **`estancias` 1:0..1 `liquidaciones`**: una entrada puede estar en patio (sin liquidación) o tener exactamente una liquidación. Nunca dos. El parque del cobro se obtiene por `liquidaciones.estancia_id -> estancias.parque_id`.

## Claves y reglas del diagrama

| Entidad | Clave / restricción | Efecto |
| --- | --- | --- |
| `parques` | `UNIQUE (codigo)`, `UNIQUE (nombre)` | No repite código ni nombre de parque. |
| `usuarios` | `UNIQUE (tipo_documento, numero_documento)` | No repite documento del mismo tipo. |
| `tarifas` | Índice único parcial en `(parque_id, tipo_vehiculo)` donde `vigente_hasta IS NULL` | Máximo una tarifa abierta por parque y tipo. |
| `tarifas` | Trigger de traslape por `parque_id` y `tipo_vehiculo` | Las vigencias de un mismo parque y tipo no se pisan; parques distintos sí pueden tener vigencias independientes. |
| `estancias` | `parque_id` FK obligatoria | Todo vehículo debe estar ubicado en un parque. |
| `estancias` | `id` como FK en `liquidaciones`, con `UNIQUE` | Una sola liquidación por entrada. |
| `liquidaciones` | Trigger de tarifa | La tarifa debe ser del mismo parque y tipo de la estancia, y estar vigente a la salida. |
| `liquidaciones` | Triggers de inmutabilidad | No se edita ni se borra una liquidación; tampoco los datos de entrada ya liquidados, incluido el parque. |
| `parques` | FK restrictiva desde `estancias` y `tarifas` | Un parque con movimientos o tarifas no se puede borrar; se desactiva con `activo = 0`. |

## Tablas frente a vistas

```mermaid
flowchart LR
    P[parques] --> E[estancias]
    P --> T[tarifas]
    U[usuarios] --> E
    U --> L[liquidaciones]
    U --> T
    TV[tipos_vehiculo] --> T
    TV --> E
    T --> L
    E --> L

    P --> VTV[v_tarifas_vigentes]
    T --> VTV
    E --> VH[v_historial_entradas]
    P --> VA[v_estancias_activas]
    T --> VA
    L --> VL[v_liquidaciones_detalle]
    P --> VL
    VL --> VLT[v_liquidacion_por_tipo]
    VL --> VPP[v_recaudo_por_parque]
    VL --> VR[v_recaudo_diario]
    VPP --> VCP[v_cierre_por_parque_actual]
    VR --> VC[v_cierre_dia_actual]
```

| Vista | Se deriva de | Devuelve |
| --- | --- | --- |
| `v_tarifas_vigentes` | `parques`, `tipos_vehiculo`, `tarifas` | Precio actual por parque y tipo de vehículo. |
| `v_historial_entradas` | `estancias`, `parques`, `liquidaciones`, `usuarios`, `tipos_vehiculo` | Todas las entradas con su parque, estado y salida si existe. |
| `v_estancias_activas` | `estancias`, `parques`, `tarifas` | Vehículos en patio por parque, con estimado a la hora actual. |
| `v_liquidaciones_detalle` | `liquidaciones`, `estancias`, `parques`, `usuarios`, `tipos_vehiculo` | Comprobante de cada cobro con su parque. |
| `v_liquidacion_por_tipo` | `v_liquidaciones_detalle` | Totales por día, parque, tipo de vehículo y tarifa. |
| `v_recaudo_por_parque` | `v_liquidaciones_detalle` | Cierre por fecha de salida y parque: efectivo, transferencia, validación y total. |
| `v_recaudo_diario` | `v_liquidaciones_detalle` | Cierre global por fecha de salida: suma de todos los parques. |
| `v_cierre_por_parque_actual` | `parques`, `v_liquidaciones_detalle` | Cierre de hoy por parque activo, con ceros si no hubo salidas. |
| `v_cierre_dia_actual` | `v_liquidaciones_detalle` | Cierre global de hoy (America/Bogota), con ceros si no hubo salidas. |
