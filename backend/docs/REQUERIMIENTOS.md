# Requerimientos · Backend aplicativo de parqueadero

**Fecha:** 2026-12-30  
**Fuente:** documento de requerimientos del aplicativo de parqueadero entregado por el negocio.  
**Ajuste solicitado:** se excluye el inicio de sesión (RF-01 y eventos de sesión del log).  
**Cambios adicionales solicitados:** IDs UUID (no autoincrementales) y tiquetes con código único que muestren ingreso y salida.

## 1. Alcance

| Módulo | Incluido | RF |
| --- | --- | --- |
| Inicio de sesión | **Excluido** | RF-01 |
| Log de auditoría | Sí | RF-02 |
| Registro de ingreso | Sí | RF-03 |
| Registro de salida | Sí | RF-04 |
| Cálculo automático | Sí | RF-05 |
| Confirmación de pago y tiquete de salida | Sí | RF-06 |
| Parámetros (tarifas) | Sí | RF-07 |
| Administración de usuarios | Sí | RF-08 |
| Tiquete de ingreso | Sí | RF-09 |
| Consulta del log | Sí | RF-10 |
| Reportes y exportación | Sí | RF-11 |

### Actores sin inicio de sesión

| Actor | Cómo se representa |
| --- | --- |
| Operador | Usuario activo con perfil `OPERADOR` seleccionado en el frontend; su UUID viaja como `actor_id`. |
| Administrador | Usuario activo con perfil `ADMINISTRADOR`; único que puede gestionar usuarios, parámetros y consultar el log. También registra ingresos/salidas. |
| Sistema | Backend: toma la hora local del equipo, valida, calcula, registra el log y aplica los triggers. |

**Decisión:** al no existir login, el frontend selecciona un actor activo (`listar_actores_disponibles`). El backend exige `actor_id`, valida que el usuario exista y esté activo, y verifica el perfil en las operaciones administrativas. Se siembra un administrador inicial con UUID `01900000-0000-7000-8000-000000000001`.

**Eventos de sesión excluidos:** inicio de sesión exitoso, inicio de sesión fallido y cierre de sesión.

## 2. Requerimientos funcionales

| RF | Requerimiento | Implementación backend | Estado |
| --- | --- | --- | --- |
| RF-01 | Inicio de sesión con correo y cédula | Excluido por instrucción del negocio. | Excluido |
| RF-02 | Log de auditoría | Tabla `log_auditoria` inmutable; `audit::registrar_log`; acciones mínimas registradas. | Implementado |
| RF-03 | Registro de ingreso | `services::ingresos::registrar_ingreso`; hora del backend; placa normalizada; alerta no bloqueante; tiquete `ING-...`. | Implementado |
| RF-04 | Registro de salida con doble placa | `services::salidas::calcular_salida`; validación de coincidencia, ingreso abierto y selección entre varios. | Implementado |
| RF-05 | Cálculo automático | `pricing::calcular`; regla de 2 minutos, hora/fracción y tarifa única; foto de tarifa en `salidas`. | Implementado |
| RF-06 | Confirmación de pago y tiquete de salida | `confirmar_pago_y_salida`; Sí registra salida y tiquete `SAL-...`; No responde “No se realizó el cobro”. Impresión única con `marcar_tiquete_impreso`. | Implementado |
| RF-07 | Parámetros por parqueadero y tipo | `listar_parametros`, `actualizar_parametro`; solo administrador; log con valor anterior y nuevo. | Implementado |
| RF-08 | Administración de usuarios | `listar_usuarios`, `crear_usuario`, `actualizar_usuario`, `cambiar_estado_usuario`; solo administrador. | Implementado |
| RF-09 | Tiquete de ingreso | Se crea al registrar el ingreso con código `ING-...`; impresión única. | Implementado |
| RF-10 | Consulta del log | `consultar_log`; solo administrador; registra la consulta; listado completo. | Implementado |
| RF-11 | Reportes | `generar/exportar_reporte_recaudo` y `generar/exportar_reporte_vehiculos`; CSV; log de generación y exportación. | Implementado |

### Detalle de reglas por RF

- **RF-02:** acciones registradas: `INGRESO_REGISTRADO`, `ALERTA_INGRESO_ABIERTO`, `TIQUETE_INGRESO_IMPRESO`, `SELECCION_INGRESO_A_CERRAR`, `CONFIRMACION_PAGO`, `PAGO_NO_RECIBIDO`, `SALIDA_REGISTRADA`, `TIQUETE_SALIDA_IMPRESO`, `USUARIO_CREADO`, `USUARIO_EDITADO`, `USUARIO_INACTIVADO`, `USUARIO_REACTIVADO`, `PARAMETRO_MODIFICADO`, `CONSULTA_LOG`, `REPORTE_GENERADO`, `REPORTE_EXPORTADO`. Cada fila guarda UUID, usuario, correo, cédula, fecha/hora, acción y detalle. Triggers impiden `UPDATE` y `DELETE`.
- **RF-03:** placa obligatoria, mayúsculas, sin espacios, 5–8 alfanuméricos; tipo `VEHICULO`/`MOTO`; parqueadero `A`/`B`; hora no editable; si la placa ya tiene ingreso abierto se guarda igual y se devuelve `alerta_ingreso_abierto = "La placa ya tiene un ingreso abierto"`.
- **RF-04:** si las placas no coinciden: `"Las placas no coinciden"`; si no hay ingreso abierto: `"La placa no tiene un ingreso registrado"`; si hay varios abiertos sin selección, devuelve `requiere_seleccion` con `opciones`; con `ingreso_id` selecciona uno y los demás siguen abiertos.
- **RF-05:** ver sección 4.
- **RF-06:** si responde No: `"No se realizó el cobro"`, no hay salida, no hay tiquete, el ingreso sigue abierto. Si responde Sí: se registra la salida, se crea el tiquete de salida y el ingreso queda cerrado. El tiquete se marca impreso una sola vez; no hay reimpresión ni anulación.
- **RF-07:** solo administrador; valor obligatorio, numérico y > 0; modalidad `HORA_FRACCION` o `TARIFA_UNICA`; cambio aplica a salidas confirmadas después de guardar; log con modalidad/valor anterior y nuevo.
- **RF-08:** solo administrador; correo, cédula, perfil y estado obligatorios; correo único sin distinguir mayúsculas; cédula única solo numérica; perfil `ADMINISTRADOR`/`OPERADOR`; estado `ACTIVO`/`INACTIVO`; usuario inactivo no puede operar; se conservan sus registros.
- **RF-09:** el tiquete de ingreso muestra placa, tipo, parqueadero, fecha/hora de ingreso, usuario y código único `ING-AAAAMMDD-XXXXXXXX`.
- **RF-10:** solo administrador; devuelve todo el log, más reciente primero; la propia consulta se registra como `CONSULTA_LOG`.
- **RF-11:** recaudo = suma de salidas con pago confirmado (todas las filas de `salidas`); vehículos incluye abiertos sin hora de salida ni valor. Filtros: `desde`, `hasta`, `parqueadero`, `tipo_vehiculo`. Exportación CSV.

## 3. Reglas de negocio

| Código | Regla | Tratamiento |
| --- | --- | --- |
| RN-01 | Login con correo y cédula | **Excluida** por instrucción. |
| RN-02 | Tipos `VEHICULO` y `MOTO` | Catálogo `tipos_vehiculo`. |
| RN-03 | Parqueaderos `A` y `B` | Catálogo `parques`. |
| RN-04 | Hora automática del equipo | `RelojSistema` (hora local); el usuario no envía horas. |
| RN-05 | Placa de salida digitada dos veces | `calcular_salida` exige `placa` y `confirmar_placa`. |
| RN-06 | Toda salida debe tener ingreso | `calcular_salida` y `confirmar_pago_y_salida` lo validan. |
| RN-07 | Hora/fracción; < 2 min no cobra; aplica a MOTO B | `pricing::calcular` + trigger en `salidas`. |
| RN-08 | Tarifas iniciales | Semilla de `tarifas`; A-VEHICULO 9.400, A-MOTO 4.700, B-VEHICULO 9.400, B-MOTO 5.000 única. |
| RN-09 | Todas las acciones al log | Servicios registran acciones mínimas; el log es inmutable. |
| RN-10 | Solo admin gestiona usuarios; inactivo no opera | `requerir_admin` + `cargar_actor`. |
| RN-11 | Solo admin modifica parámetros y consulta log | `requerir_admin` en ambos servicios. |
| RN-12 | Ingreso de placa con ingreso abierto: alerta no bloqueante | Se guarda y se devuelve alerta + log `ALERTA_INGRESO_ABIERTO`. |
| RN-13 | Salida solo con pago confirmado | `confirmar_pago_y_salida` con `pago_recibido = true`. |
| RN-14 | No reimprimir ni anular | Trigger de tiquete impreso; `salidas` sin update/delete. |
| RN-15 | Sin límite de cupos | No hay validación de cupo. |
| RN-16 | Tiquete de ingreso y de salida | Tabla `tiquetes`: uno de cada tipo por ingreso. |
| RN-17 | Administrador también opera | Cualquier actor activo registra ingresos/salidas. |
| RN-18 | Varios abiertos: usuario elige | `calcular_salida` devuelve opciones y exige `ingreso_id`. |
| RN-19 | No al pago: mensaje y no registra | `PAGO_NO_RECIBIDO`, mensaje exacto, ingreso sigue abierto. |
| RN-20 | Reportes exportables | Exportación CSV. |

## 4. Cálculo (RF-05 / RN-07 / RN-08)

Con `s = segundos de permanencia` (hora de salida − hora de ingreso, tomadas del equipo):

- Si `s < 120`: `horas_cobradas = 0`, `total = 0`, `cobra = false`.
- Si `s >= 120` y modalidad `HORA_FRACCION`: `horas_cobradas = ceil(s / 3600)`, `total = horas_cobradas × valor_tarifa`.
- Si `s >= 120` y modalidad `TARIFA_UNICA`: `horas_cobradas = 0` (se muestra “Tarifa única”), `total = valor_tarifa`.

| Tipo | Parqueadero | Ingreso | Salida | Permanencia | Horas cobradas | Valor |
| --- | --- | --- | --- | --- | ---: | ---: |
| VEHICULO | A | 08:00 | 08:01 | 1 min | 0 | $0 |
| VEHICULO | A | 08:00 | 08:02 | 2 min | 1 | $9.400 |
| VEHICULO | A | 08:00 | 09:01 | 61 min | 2 | $18.800 |
| MOTO | A | 08:00 | 10:15 | 135 min | 3 | $14.100 |
| VEHICULO | B | 08:00 | 10:15 | 135 min | 3 | $28.200 |
| MOTO | B | 08:00 | 11:30 | 210 min | Tarifa única (0 h) | $5.000 |
| MOTO | B | 08:00 | 08:01 | 1 min | 0 | $0 |
| MOTO | A | 08:00 | 09:01 | 61 min | 2 | $9.400 |

La tarifa se lee de `tarifas` dentro de la transacción de confirmación y se guarda como foto (`modalidad`, `valor_tarifa`) en `salidas`. Un cambio de parámetro no altera salidas ya registradas.

## 5. Identificadores y tiquetes (cambio solicitado)

- **UUID v7** para `usuarios.id`, `ingresos.id`, `salidas.id`, `tiquetes.id` y `log_auditoria.id`; también para las claves foráneas que los referencian. Sin `AUTOINCREMENT` ni enteros autoincrementales.
- `parques.codigo` (`A`/`B`) y `tipos_vehiculo.codigo` (`VEHICULO`/`MOTO`) son claves naturales.
- **Código único de ingreso:** `ING-AAAAMMDD-XXXXXXXX` (8 hexadecimales en mayúscula), único en `ingresos.codigo`.
- **Código único de salida:** `SAL-AAAAMMDD-XXXXXXXX`, único en `salidas.codigo`.
- **Tiquete:** `tiquetes.codigo` único; para el tiquete de ingreso es el código `ING-...`; para el de salida es el código `SAL-...`. Un trigger valida la correspondencia.
- El tiquete de ingreso muestra `Código de ingreso / tiquete: ING-...`.
- El tiquete de salida muestra `Código de ingreso: ING-...`, `Código de salida / tiquete: SAL-...`, y las fechas/horas de ingreso y salida.
- Los reportes incluyen `ingreso_id`/`salida_id` (UUID) y `codigo_ingreso`/`codigo_salida`.

## 6. Criterios de aceptación

| CA | Escenario | Resultado esperado | Prueba / evidencia |
| --- | --- | --- | --- |
| CA-01 | Login válido | — | **Excluido** (sin login). |
| CA-02 | Login con cédula incorrecta | — | **Excluido** (sin login). |
| CA-03 | Ingreso VEHICULO en A | Guardado con hora del equipo, UUID y código `ING-...`. | `registro_ingreso_tiquete_y_alerta_no_bloqueante`, `identificadores_uuid_y_codigos_unicos` |
| CA-04 | Guardar ingreso sin parqueadero | No guarda; indica campo obligatorio. | `registro_ingreso_tiquete_y_alerta_no_bloqueante` |
| CA-05 | Salida con placas diferentes | “Las placas no coinciden”. | `salida_placas_pago_no_pago_si_tiquete_e_inmutabilidad` |
| CA-06 | Salida sin ingreso registrado | “La placa no tiene un ingreso registrado”. | `salida_placas_pago_no_pago_si_tiquete_e_inmutabilidad` |
| CA-07 | Salida con ingreso | Muestra ingreso, salida y valor calculado. | `salida_placas_pago_no_pago_si_tiquete_e_inmutabilidad` |
| CA-08 | Permanencia 1 h 1 min | Cobra 2 horas. | `matriz_calculos_punta_a_punta`, `pricing::tests` |
| CA-09 | Imprimir y responder Sí | Registra salida, tiquete completo y cierra ingreso. | `salida_placas_pago_no_pago_si_tiquete_e_inmutabilidad` |
| CA-10 | Cambiar valor de MOTO | Nuevo valor aplica a salidas siguientes; queda en log. | `parametros_validaciones_log_y_vigencia` |
| CA-11 | Administrador consulta log | Aparecen usuario, fecha/hora, acción y detalle. | `log_auditoria_consulta_completa_e_inmutabilidad` |
| CA-12 | Permanencia 1 minuto | $0. | `matriz_calculos_punta_a_punta`, `pricing::tests` |
| CA-13 | Permanencia 2 minutos | Cobra 1 hora / tarifa única. | `matriz_calculos_punta_a_punta`, `pricing::tests` |
| CA-14 | Imprimir y responder No | “No se realizó el cobro”; no registra; ingreso abierto. | `salida_placas_pago_no_pago_si_tiquete_e_inmutabilidad` |
| CA-15 | Ingreso de placa con ingreso abierto | Alerta no bloqueante y permite continuar. | `registro_ingreso_tiquete_y_alerta_no_bloqueante` |
| CA-16 | Operador intenta Parámetros o Log | No permitido. | `usuarios_validaciones_roles_y_estado` |
| CA-17 | Administrador crea usuario | Puede operar con su actor. | `usuarios_validaciones_roles_y_estado` |
| CA-18 | Registrar ingreso | Tiquete de ingreso con todos los datos y código único. | `registro_ingreso_tiquete_y_alerta_no_bloqueante`, `identificadores_uuid_y_codigos_unicos` |
| CA-19 | Reporte de recaudo | Total solo de salidas con pago confirmado. | `reportes_recaudo_y_vehiculos_con_filtros` |
| CA-20 | Reporte de vehículos | Placa, horas, valores; abiertos sin salida ni valor. | `reportes_recaudo_y_vehiculos_con_filtros` |
| CA-21 | MOTO B 3 h 30 min | Tarifa única $5.000. | `matriz_calculos_punta_a_punta`, `pricing::tests` |
| CA-22 | MOTO A 61 min | 2 h × $4.700 = $9.400. | `matriz_calculos_punta_a_punta`, `pricing::tests` |
| CA-23 | MOTO B 1 min | $0. | `matriz_calculos_punta_a_punta`, `pricing::tests` |
| CA-24 | Salida con dos ingresos abiertos | Muestra opciones, usa la seleccionada; la otra sigue abierta. | `multiples_ingresos_abiertos_seleccion_y_cierre_parcial` |
| CA-25 | Editar usuario | Cambios guardados y en log. | `usuarios_validaciones_roles_y_estado` |
| CA-26 | Usuario inactivo intenta operar | “Usuario inactivo”; no permite; queda en log si se intenta acción. | `usuarios_validaciones_roles_y_estado` |
| CA-27 | Administrador registra ingreso/salida | Igual que operador. | `matriz_calculos_punta_a_punta`, `parametros_validaciones_log_y_vigencia` |
| CA-28 | Exportar reporte | Archivo con la información; exportación en log. | `exportacion_reportes_csv_y_log` |

**Nota CA-26:** como no hay login, el escenario equivalente es un usuario inactivo que intenta registrar una operación; el backend responde `USUARIO_INACTIVO` / “Usuario inactivo”. El intento de operación no se registra en el log porque el actor no pasa la validación de usuario activo; su inactivación sí queda registrada.

## 7. Decisiones tomadas y puntos por confirmar

### Tomadas para esta entrega

1. **Sin login:** selección local de actor activo + `actor_id`; permisos por perfil. Administrador semilla con UUID fijo.
2. **UUID v7** para todos los IDs antes autoincrementales. Los códigos de parqueadero/tipo siguen siendo claves naturales.
3. **Códigos de tiquete:** `ING-...` para ingreso, `SAL-...` para salida; el tiquete de salida muestra ambos códigos.
4. **Parámetros:** el administrador puede cambiar valor y modalidad; cada cambio queda en el log.
5. **Ingreso repetido:** una sola llamada registra y devuelve la alerta; no requiere segundo paso.
6. **Reportes:** filtros `desde`, `hasta`, `parqueadero`, `tipo_vehiculo`; exportación CSV UTF-8. El recaudo filtra por fecha de salida; vehículos, por fecha de ingreso.
7. **Impresión:** el backend entrega el texto del tiquete y controla impresión única; la impresión física la ejecuta el frontend Tauri y luego confirma con `marcar_tiquete_impreso`.
8. **Hora:** hora local del equipo, inyectable en pruebas.
9. **Sin límite de cupos** (RN-15).
10. **Datos del negocio para el encabezado del tiquete:** pendientes; por ahora “PARQUEADERO GARITA”.

### Por confirmar con el negocio / frontend

- ¿La modalidad de cada combinación es fija (B-MOTO siempre `TARIFA_UNICA`) o editable como se implementó?
- ¿El selector de actor será visible al abrir la app o se usará un administrador por defecto?
- ¿Se requieren filtros adicionales (placa, usuario, rango de horas) o exportación PDF/Excel?
- ¿Se requiere integración directa con impresora térmica (ESC/POS) o basta el texto que imprime el frontend?
- ¿Se requiere anulación/corrección de salidas? Hoy son inmutables por RN-14.

## 8. Fuera de alcance

- Inicio de sesión, contraseñas, tokens y recuperación de credenciales.
- Eventos de log de sesión (éxito, fallo, cierre).
- Facturación electrónica, impuestos, integración con pasarelas de pago.
- Control de cupos o celdas.
- Backend HTTP: la comunicación es por comandos Tauri.
