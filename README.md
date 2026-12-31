# Garita · Control de parqueadero

> **Backend Tauri (vigente):** servicios, validaciones, UUID, tiquetes con código único e integración Tauri en [`backend/README.md`](backend/README.md). Requerimientos consolidados en [`backend/docs/REQUERIMIENTOS.md`](backend/docs/REQUERIMIENTOS.md). La carpeta `db/` es el prototipo inicial reemplazado.

Aplicación de escritorio Tauri 2 (Rust + SQLite embebido) con interfaz HTML, CSS y JavaScript sin dependencias de compilación para el frontend. Sirve para registrar entradas y salidas de vehículos, calcular el cobro por tiempo según el tipo de vehículo y cerrar el día.

## Cómo abrirla

**Aplicación de escritorio (recomendado, usa SQLite):** abre la app Tauri desde `src-tauri/` (ver «Compilar la app de escritorio» más abajo). La base `garita.db` se crea automáticamente junto al ejecutable (modo portable); si esa carpeta es de solo lectura, se usa el directorio de datos de la aplicación. El backend y SQLite solo funcionan dentro de la app Tauri.

**Solo interfaz:** abrir `frontend/index.html` en un navegador muestra la interfaz, pero las operaciones avisan que requieren el backend de escritorio.

## Compilar la app de escritorio y generar el `.exe` portable

Requisitos en el equipo de compilación: Rust con toolchain MSVC, Visual Studio Build Tools (C++), WebView2 Runtime (incluido en Windows 10/11 actualizados) y Tauri CLI 2:

```powershell
cargo install tauri-cli --version "^2"
```

Compilar:

```powershell
cd src-tauri
cargo tauri build
```

Resultado:

- Ejecutable portable: `src-tauri/target/release/garita.exe`. Incluye el frontend y SQLite (rusqlite `bundled`); para distribuirlo basta copiar ese `.exe` a una carpeta o USB. La base `garita.db` se crea al lado del `.exe`.
- Instalador NSIS: `src-tauri/target/release/bundle/nsis/`.

Para desarrollo con recarga: `cd src-tauri; cargo tauri dev`.

La integración registra los 17 comandos Tauri del backend en `src-tauri/src/lib.rs` y expone `guardar_archivo` para la exportación CSV. El frontend (`frontend/ui.js`) usa `invoke` para actores, ingresos, patio, cálculo/confirmación de salida, tiquetes, historial y parámetros.

Las fuentes (Archivo y Archivo Narrow) se cargan desde Google Fonts. Sin conexión, la interfaz usa las fuentes de respaldo del sistema. Los íconos van incrustados en el HTML.

## Qué resuelve

| Requisito | Dónde está |
| --- | --- |
| Quién hace la acción: nombre completo, tipo de documento y cédula | Panel **Registrar entrada** y resumen **Registra la salida** en el cobro. El comprobante muestra ambos responsables. |
| Tipo de vehículo, placa y hora de entrada | Panel **Registrar entrada**. La placa se normaliza a mayúsculas y sin espacios. |
| Tarifa por tipo de vehículo, tiempo transcurrido, tiempo facturable y valor | Panel **Cobro y salida**. Se actualiza al cambiar la hora de salida o la forma de pago. |
| Historial del día con placa, tipo, entrada, salida y valor | Vista **Historial del día**: tabla en escritorio, tarjetas en móvil y comprobante por movimiento. |
| Cálculo del día con lo ingresado por validación | Bloque **Cuadre del día**: efectivo, transferencias, validaciones (cantidad y monto) y total recaudado. |

## Reglas de negocio

- **Cobro por hora o fracción.** Un vehículo que permanece 61 minutos paga 2 horas. La fracción mínima es 1 hora, incluso si entra y sale en el mismo minuto.
- **Tarifas editables.** Se abren desde el botón **Tarifas** de la barra superior o de la navegación móvil. Los cambios aplican a los cobros que se hagan desde ese momento.
- **Validación.** Se modela como forma de pago: una entidad cubre total o parcialmente el cobro.
  - Lo que cubre la validación suma a **Validaciones**.
  - Si cubre solo una parte, el saldo se registra como **Efectivo** y se ve en el comprobante.
  - El campo de entidad que valida es opcional.
- **Cierre del día.** `Total recaudado = efectivo + transferencias + validaciones`. Solo entran los cobros cuya salida ocurrió hoy.
- **En patio ahora** cuenta los vehículos activos. **Por cobrar (aprox.)** es una estimación con la hora actual y las tarifas vigentes; no es dinero recaudado.
- **Hora de salida.** Si el operador no la modifica, al confirmar se usa la hora actual. Si la modifica, se valida que no sea anterior a la entrada ni futura.

## Datos y persistencia

- Todo se guarda en `localStorage` bajo la clave `garita.state.v1`.
- Al abrir en un día distinto, la demo se regenera con datos de ejemplo de ese día.
- Los datos de ejemplo son sintéticos: 4 vehículos en patio y 6 salidas cobradas.
- Para reiniciar la demo desde cero, abre la consola del navegador y ejecuta:

```js
localStorage.removeItem('garita.state.v1');
location.reload();
```

## Cómo probarla en un minuto

1. Al abrir, el primer vehículo del patio ya está seleccionado y el cobro está calculado.
2. Cambia la hora de salida o la forma de pago a **Validación** y ajusta el monto. Observa cómo cambia **Paga el cliente**.
3. Confirma la salida y luego abre **Historial del día** para ver el movimiento, el cuadre y el comprobante.
4. Prueba **Exportar CSV** y **Tarifas**.
5. En móvil, usa las pestañas **Registrar entrada** y **Salida y cobro**.

## Archivos

- `index.html`: estructura, íconos SVG y diálogos.
- `styles.css`: sistema visual, componentes y adaptación a móvil.
- `app.js`: estado, cálculos, persistencia y eventos.
- `PRODUCT.md`: contexto de producto y supuestos.
- `DESIGN.md`: sistema de diseño.

## Supuestos y límites de esta versión

- Backend vigente: dos parqueaderos (`A`/`B`), dos tipos (`VEHICULO`/`MOTO`), perfiles `ADMINISTRADOR`/`OPERADOR`, sin contraseñas (selector de actor local). La interfaz conserva las vistas de `Registro`, `Entrada`, `En patio`, `Salida`, `Historial del día` y `Tarifas`; la administración de usuarios, consulta del log y reporte de vehículos por filtros siguen disponibles como comandos Tauri pero aún no tienen pantalla propia.
- Moneda COP. Hora local del dispositivo tomada por el backend.
- Impresión del tiquete mediante el diálogo del sistema (`window.print`) y marcado de impresión única en el backend; no hay impresión térmica ni pasarela de pago.
- La app está pensada para una jornada diaria; si se deja abierta pasada la medianoche, los cobros nuevos se acumulan en el día calendario siguiente, pero la demo solo se regenera al recargar.
- La interpretación de «validación» como forma de pago con saldo en efectivo es un supuesto documentado en `PRODUCT.md`. Si el negocio usa otro modelo (por ejemplo, convenios que pagan un valor fijo por vehículo), conviene ajustar esa regla.
