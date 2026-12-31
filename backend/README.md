# Garita · backend Tauri

Backend del parqueadero (parqueaderos A/B, tipos VEHICULO/MOTO) para Tauri 2. Incluye esquema SQLite, servicios, validaciones, auditoría, reportes, tiquetes y comandos Tauri.

**Sin inicio de sesión:** el frontend elige un usuario activo y envía su `actor_id`; el backend valida que esté activo y aplica los permisos de administrador. No hay contraseñas ni tokens.

## Estado

- 8 tablas, 10 triggers, 17 comandos Tauri.
- IDs: **UUID v7** en texto canónico (36 caracteres, minúsculas), ordenables por tiempo. No hay IDs autoincrementales.
- Tiquetes con **código único legible**:
  - Ingreso: `ING-AAAAMMDD-XXXXXXXX` (código de ingreso y del tiquete de ingreso).
  - Salida: `SAL-AAAAMMDD-XXXXXXXX` (código de salida y del tiquete de salida).
  - El tiquete de salida muestra el código de ingreso, el código de salida y las fechas/horas de ambos.
- 20 pruebas pasando (8 unitarias + 12 de aceptación).
- `cargo check --features tauri` compila con Tauri 2.13.1.

## Archivos

| Archivo | Contenido |
| --- | --- |
| `Cargo.toml` | Crate `garita_backend`; feature `tauri` opcional. |
| `migrations/0001_init.sql` | Esquema SQLite, triggers y datos iniciales. |
| `src/models.rs` | Enums, entradas y DTOs serializables. |
| `src/validation.rs` | Placa, correo, cédula, enums y campos obligatorios. |
| `src/pricing.rs` | Cálculo por hora/fracción, tarifa única y regla de 2 minutos. |
| `src/services/` | Lógica de usuarios, parámetros, ingresos, salidas, tiquetes, log, reportes y catálogo. |
| `src/audit.rs` | Inserción y consulta del log de auditoría. |
| `src/tauri_commands.rs` | Adaptador Tauri 2 (feature `tauri`). |
| `src/ids.rs` | Generación de UUID v7 y códigos únicos. |
| `tests/aceptacion.rs` | Pruebas de aceptación y de triggers. |
| `docs/REQUERIMIENTOS.md` | Requerimientos consolidados, decisiones y trazabilidad. |

## Modelo de datos

| Tabla | Clave | Notas |
| --- | --- | --- |
| `parques` | `codigo` (`A`, `B`) | Clave natural; no autoincremental. |
| `tipos_vehiculo` | `codigo` (`VEHICULO`, `MOTO`) | Clave natural. |
| `usuarios` | `id` UUID | `email` y `cedula` únicos; perfil `ADMINISTRADOR`/`OPERADOR`; estado `ACTIVO`/`INACTIVO`. |
| `tarifas` | `(parqueadero, tipo_vehiculo)` | `modalidad` (`HORA_FRACCION`/`TARIFA_UNICA`), `valor` > 0. |
| `ingresos` | `id` UUID | `codigo` único `ING-...`; una placa puede tener varios abiertos. |
| `salidas` | `id` UUID | `codigo` único `SAL-...`; `ingreso_id` único; inmutable. |
| `tiquetes` | `id` UUID | `codigo` único; `tipo` INGRESO/SALIDA; estado PENDIENTE/IMPRESO. |
| `log_auditoria` | `id` UUID | Inmutable; foto de correo y cédula del actor. |

### Datos iniciales

- Administrador de arranque (sin login): `id = 01900000-0000-7000-8000-000000000001`, correo `admin@garita.local`, cédula `1000000000`.
- Tarifas:

| Parqueadero | Tipo | Modalidad | Valor |
| --- | --- | --- | ---: |
| A | VEHICULO | HORA_FRACCION | 9.400 |
| A | MOTO | HORA_FRACCION | 4.700 |
| B | VEHICULO | HORA_FRACCION | 9.400 |
| B | MOTO | TARIFA_UNICA | 5.000 |

### Reglas de cobro

- Permanencia menor a **120 segundos**: no se cobra (`total = 0`, `horas_cobradas = 0`). Aplica también a MOTO B.
- `HORA_FRACCION` desde 120 s: `horas_cobradas = ceil(segundos / 3600)`; `total = horas_cobradas × valor_tarifa`.
- `TARIFA_UNICA` desde 120 s: `horas_cobradas = 0`; `total = valor_tarifa`.
- La tarifa se toma de Parámetros al confirmar la salida y se guarda como foto en `salidas`; las salidas anteriores no cambian.
- La hora la toma el backend del equipo (`RelojSistema`); en pruebas se inyecta un reloj fijo.

### Inmutabilidad y trazabilidad

- `salidas`: no se actualizan ni eliminan. Triggers validan cálculo, tarifa vigente y que la salida no sea anterior al ingreso.
- `tiquetes`: no se eliminan ni cambia su contenido; un tiquete `IMPRESO` no vuelve a imprimirse.
- `log_auditoria`: no se actualiza ni elimina; solo lo consulta el administrador.
- `ingresos` con salida: no se cambian placa, tipo, parqueadero, horario, usuario ni código.
- El código del tiquete debe coincidir con el del ingreso o la salida (trigger).

## Integración con Tauri 2

En el `src-tauri/Cargo.toml` del proyecto Tauri (ajusta la ruta relativa):

```toml
[dependencies]
garita_backend = { path = "../../backend", features = ["tauri"] }
```

En `src-tauri/src/lib.rs` (o `main.rs`):

```rust
use garita_backend::tauri_commands::{self, BackendState};
use tauri::Manager;

tauri::Builder::default()
    .setup(|app| {
        let ruta = app.path().app_data_dir()?.join("garita.db");
        let estado = BackendState::desde_archivo(&ruta)?;
        app.manage(estado);
        Ok(())
    })
    .invoke_handler(tauri::generate_handler![
        tauri_commands::listar_actores_disponibles,
        tauri_commands::obtener_catalogo,
        tauri_commands::listar_usuarios,
        tauri_commands::crear_usuario,
        tauri_commands::actualizar_usuario,
        tauri_commands::cambiar_estado_usuario,
        tauri_commands::listar_parametros,
        tauri_commands::actualizar_parametro,
        tauri_commands::registrar_ingreso,
        tauri_commands::calcular_salida,
        tauri_commands::confirmar_pago_y_salida,
        tauri_commands::marcar_tiquete_impreso,
        tauri_commands::consultar_log,
        tauri_commands::generar_reporte_recaudo,
        tauri_commands::generar_reporte_vehiculos,
        tauri_commands::exportar_reporte_recaudo,
        tauri_commands::exportar_reporte_vehiculos,
    ])
    .run(tauri::generate_context!())
    .expect("error al ejecutar Tauri");
```

- La base se crea y migra automáticamente en la ruta indicada. No reutilizar `db/parqueadero.db` (prototipo anterior).
- El frontend debe guardar el `actor_id` seleccionado y enviarlo en cada comando que lo pida.
- Los argumentos se llaman en `snake_case` (`actor_id`, `usuario_id`, `tiquete_id`, `input`, `filtros`).

## Comandos Tauri

| Comando | Argumentos | Retorno | Quién |
| --- | --- | --- | --- |
| `listar_actores_disponibles` | — | `ActorOpcion[]` | Público (selector local) |
| `obtener_catalogo` | `actor_id` | `CatalogoDto` | Actor activo |
| `listar_usuarios` | `actor_id` | `UsuarioDto[]` | Administrador |
| `crear_usuario` | `actor_id`, `input` | `UsuarioDto` | Administrador |
| `actualizar_usuario` | `actor_id`, `usuario_id`, `input` | `UsuarioDto` | Administrador |
| `cambiar_estado_usuario` | `actor_id`, `usuario_id`, `input` | `UsuarioDto` | Administrador |
| `listar_parametros` | `actor_id` | `ParametroDto[]` | Administrador |
| `actualizar_parametro` | `actor_id`, `input` | `ParametroDto` | Administrador |
| `registrar_ingreso` | `actor_id`, `input` | `IngresoRespuesta` | Actor activo |
| `calcular_salida` | `actor_id`, `input` | `SalidaPreviewRespuesta` | Actor activo |
| `confirmar_pago_y_salida` | `actor_id`, `input` | `SalidaConfirmacionRespuesta` | Actor activo |
| `marcar_tiquete_impreso` | `actor_id`, `tiquete_id` | `TiqueteDto` | Actor activo |
| `consultar_log` | `actor_id` | `LogDto[]` | Administrador |
| `generar_reporte_recaudo` | `actor_id`, `filtros` | `ReporteRecaudoDto` | Actor activo |
| `generar_reporte_vehiculos` | `actor_id`, `filtros` | `ReporteVehiculosDto` | Actor activo |
| `exportar_reporte_recaudo` | `actor_id`, `filtros` | `ArchivoExportadoDto` | Actor activo |
| `exportar_reporte_vehiculos` | `actor_id`, `filtros` | `ArchivoExportadoDto` | Actor activo |

### Forma de los errores

Los comandos rechazan con:

```json
{ "codigo": "PLACAS_NO_COINCIDEN", "mensaje": "Las placas no coinciden" }
```

Si el error es de un campo: `{ "codigo": "PLACA_INVALIDA", "mensaje": "...", "campo": "placa" }`.

Códigos frecuentes: `CAMPO_OBLIGATORIO`, `PLACA_INVALIDA`, `PLACAS_NO_COINCIDEN`, `SIN_INGRESO_ABIERTO`, `INGRESO_NO_ABIERTO`, `INGRESO_YA_CERRADO`, `TIQUETE_YA_IMPRESO`, `USUARIO_INACTIVO`, `NO_AUTORIZADO`, `EMAIL_DUPLICADO`, `CEDULA_DUPLICADA`, `VALOR_INVALIDO`, `FECHA_INVALIDA`, `RANGO_FECHAS_INVALIDO`.

## Flujo de uso desde el frontend

### 0. Elegir actor (reemplaza el inicio de sesión)

```js
const actores = await invoke("listar_actores_disponibles");
// [ { id: "01900000-0000-7000-8000-000000000001", email: "admin@garita.local",
//     cedula: "1000000000", perfil: "ADMINISTRADOR" }, ... ]
const actorId = actores[0].id;
```

El administrador crea los demás usuarios con `crear_usuario` (todos los campos incluyendo `estado` son obligatorios). Un usuario inactivo no aparece en la lista y el backend rechaza sus operaciones con `USUARIO_INACTIVO`.

### 1. Registrar ingreso

```js
const r = await invoke("registrar_ingreso", {
  actor_id: actorId,
  input: { placa: "abc 123", tipo_vehiculo: "VEHICULO", parqueadero: "A" }
});
// r.ingreso: { id: UUID, codigo: "ING-20261230-A1B2C3D4", placa: "ABC123", ... }
// r.tiquete: { id: UUID, codigo: "ING-20261230-A1B2C3D4", estado: "PENDIENTE", contenido: "..." }
// r.alerta_ingreso_abierto?: "La placa ya tiene un ingreso abierto"
```

1. Si `alerta_ingreso_abierto` viene, mostrar la alerta (no bloqueante). El ingreso ya quedó guardado.
2. Imprimir `r.tiquete.contenido` con el plugin de impresión de Tauri.
3. Tras impresión exitosa:

```js
await invoke("marcar_tiquete_impreso", { actor_id: actorId, tiquete_id: r.tiquete.id });
```

Si la impresión falla, no llamar `marcar_tiquete_impreso`; el tiquete queda `PENDIENTE` y se puede reintentar. Una vez `IMPRESO`, un segundo intento devuelve `TIQUETE_YA_IMPRESO`.

### 2. Cobrar salida

```js
// El usuario digita la placa dos veces
let preview = await invoke("calcular_salida", {
  actor_id: actorId,
  input: { placa: "ABC123", confirmar_placa: "ABC123", ingreso_id: null }
});
```

- Si `preview.requiere_seleccion` es `true`: mostrar `preview.opciones` (ingresos abiertos) y repetir la llamada con `ingreso_id: opcion.id`.
- Si hay una sola coincidencia, se selecciona automáticamente.
- `preview.calculo` trae `ingreso`, `salida_en`, `permanencia_texto`, `modalidad`, `valor_tarifa`, `horas_cobradas`, `total`, `cobra`.

Luego preguntar **“¿Recibió el pago?”**:

```js
// Sí
const ok = await invoke("confirmar_pago_y_salida", {
  actor_id: actorId,
  input: { ingreso_id: preview.calculo.ingreso.id, pago_recibido: true }
});
// ok.registrada = true; ok.salida { id, codigo: "SAL-...", total, ... }
// ok.tiquete { id, codigo: "SAL-...", contenido, ... }

// No
const no = await invoke("confirmar_pago_y_salida", {
  actor_id: actorId,
  input: { ingreso_id: preview.calculo.ingreso.id, pago_recibido: false }
});
// no.registrada = false; no.mensaje = "No se realizó el cobro"; el ingreso sigue abierto
```

Si fue Sí: imprimir `ok.tiquete.contenido` y luego llamar `marcar_tiquete_impreso` con `ok.tiquete.id`.

> La confirmación recalcula con la hora y la tarifa vigentes en ese instante. Si el administrador cambió la tarifa entre el preview y la confirmación, el valor final es el del tiquete de salida.

### 3. Usuarios, parámetros, log y reportes

```js
// Crear usuario (administrador)
await invoke("crear_usuario", {
  actor_id: actorId,
  input: { email: "operador@garita.local", cedula: "1010101010",
           perfil: "OPERADOR", estado: "ACTIVO" }
});

// Editar usuario (correo, cédula, perfil)
await invoke("actualizar_usuario", {
  actor_id: actorId, usuario_id: "UUID",
  input: { email: "nuevo@garita.local", cedula: "1010101011", perfil: "OPERADOR" }
});

// Inactivar / reactivar
await invoke("cambiar_estado_usuario", {
  actor_id: actorId, usuario_id: "UUID", input: { estado: "INACTIVO" }
});

// Parámetros
await invoke("listar_parametros", { actor_id: actorId });
await invoke("actualizar_parametro", {
  actor_id: actorId,
  input: { parqueadero: "A", tipo_vehiculo: "MOTO",
           modalidad: "HORA_FRACCION", valor: 5000 }
});

// Log (solo administrador)
const logs = await invoke("consultar_log", { actor_id: actorId });

// Reportes (filtros opcionales; "" equivale a ausente)
const filtros = { desde: "2026-12-30", hasta: "2026-12-30",
                  parqueadero: "A", tipo_vehiculo: "VEHICULO" };
const recaudo = await invoke("generar_reporte_recaudo", { actor_id: actorId, filtros });
const vehiculos = await invoke("generar_reporte_vehiculos", { actor_id: actorId, filtros });
const archivo = await invoke("exportar_reporte_recaudo", { actor_id: actorId, filtros });
// archivo = { nombre_archivo, contenido, mime, total_registros }; guardar con diálogo Tauri
```

- `desde`/`hasta` usan `AAAA-MM-DD`. En recaudo filtran por fecha de **salida**; en vehículos, por fecha de **ingreso**.
- `parqueadero`: `A`/`B`; `tipo_vehiculo`: `VEHICULO`/`MOTO`.
- Exportación: CSV UTF-8 devuelto como texto; el frontend lo guarda con el diálogo de archivo. Exportar registra `REPORTE_GENERADO` y `REPORTE_EXPORTADO`.

## Tiquetes

El backend guarda el texto listo para imprimir en `tiquetes.contenido` (ancho 40 columnas). Ejemplo de salida:

```text
========================================
         PARQUEADERO GARITA
         TIQUETE DE SALIDA
========================================
Código de ingreso: ING-20261230-A1B2C3D4
Código de salida / tiquete: SAL-20261230-77AA55CC
Placa: ABC123
Tipo de vehículo: VEHICULO
Parqueadero: A
Fecha y hora de ingreso: 30/12/2026 08:00:00
Fecha y hora de salida: 30/12/2026 09:01:00
Tiempo de permanencia: 1 h 01 min
Horas cobradas: 2
Valor por hora: $ 9.400
Total a pagar: $ 18.800
Registrado por: operador@garita.local - Cédula 1010101010
========================================
Pago confirmado. No se permite reimprimir.
```

Para MOTO B con tarifa única se imprime `Horas cobradas: Tarifa única` y `Valor tarifa única: $ 5.000`.

## Log de auditoría

Acciones registradas (no hay eventos de inicio/cierre de sesión):

`INGRESO_REGISTRADO`, `ALERTA_INGRESO_ABIERTO`, `TIQUETE_INGRESO_IMPRESO`, `SELECCION_INGRESO_A_CERRAR`, `CONFIRMACION_PAGO`, `PAGO_NO_RECIBIDO`, `SALIDA_REGISTRADA`, `TIQUETE_SALIDA_IMPRESO`, `USUARIO_CREADO`, `USUARIO_EDITADO`, `USUARIO_INACTIVADO`, `USUARIO_REACTIVADO`, `PARAMETRO_MODIFICADO`, `CONSULTA_LOG`, `REPORTE_GENERADO`, `REPORTE_EXPORTADO`.

Cada fila guarda UUID, `usuario_id`, correo y cédula del actor, fecha/hora del equipo, acción y detalle. `consultar_log` registra `CONSULTA_LOG` y devuelve el listado completo (más reciente primero).

## Compilar y probar

```powershell
cd backend
cargo test
cargo check --features tauri
```

- Probado con Rust 1.100.1, SQLite embebido (rusqlite 0.32.1) y Tauri 2.13.1.
- **Nota de esta máquina:** el toolchain GNU de Rust falla al enlazar porque WinLibs está instalado en una ruta con espacios. Para verificar aquí se usó una copia temporal de WinLibs en una ruta sin espacios (`C:\Users\Public\garita-mingw64`, ya eliminada) con `RUSTFLAGS`, `CC_x86_64_pc_windows_gnu` y `AR_x86_64_pc_windows_gnu`. En el proyecto Tauri del compañero se recomienda el toolchain **MSVC** de Rust (estándar para Tauri en Windows) o instalar WinLibs en una ruta sin espacios.

## Decisiones y pendientes

- **Sin login:** actor seleccionado localmente + `actor_id`. El administrador inicial tiene UUID fijo. Confirmar si el frontend mostrará un selector de usuario o si se usará otro mecanismo local.
- **Parámetros:** se puede actualizar `modalidad` y `valor`. Si MOTO B debe permanecer siempre en `TARIFA_UNICA`, se puede bloquear la modalidad por combinación.
- **Ingreso repetido:** se guarda en una sola llamada y se devuelve la alerta. Si se quiere confirmar antes de guardar, se agrega un paso previo.
- **Reportes:** filtros propuestos (rango de fechas, parqueadero, tipo) y exportación CSV. Confirmar filtros definitivos y si se requiere PDF/Excel.
- **Impresión:** el backend genera el texto y controla la impresión única; la impresión física la hace el frontend con el plugin de Tauri.
