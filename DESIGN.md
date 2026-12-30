---
name: Garita
description: Mesa de garita para parqueadero, con lengua visual de senaletica urbana y tiquete de cobro.
colors:
  ink: "#111A1F"
  ink-soft: "#1C2A31"
  paper: "#ECEFEA"
  surface: "#FFFFFF"
  surface-soft: "#F6F7F4"
  accent: "#F3C433"
  accent-soft: "#FBF2CF"
  line: "#D8DDD7"
  line-strong: "#BCC4BC"
  muted: "#56656C"
  danger: "#A8251B"
  success: "#17603A"
typography:
  display:
    fontFamily: "Archivo Narrow, Arial Narrow, sans-serif"
    fontWeight: 700
    letterSpacing: "-0.015em"
  headline:
    fontFamily: "Archivo Narrow, Arial Narrow, sans-serif"
    fontSize: "28px"
    fontWeight: 700
    lineHeight: 1.05
  body:
    fontFamily: "Archivo, Segoe UI, sans-serif"
    fontSize: "15px"
    fontWeight: 400
    lineHeight: 1.45
  label:
    fontFamily: "Archivo, Segoe UI, sans-serif"
    fontSize: "12px"
    fontWeight: 600
    letterSpacing: "0.02em"
  plate:
    fontFamily: "Archivo Narrow, Arial Narrow, sans-serif"
    fontWeight: 700
    letterSpacing: "0.03em"
rounded:
  panel: "16px"
  control: "10px"
  tag: "6px"
  pill: "999px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "14px"
  lg: "22px"
  xl: "32px"
components:
  button-primary:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.surface}"
    rounded: "{rounded.control}"
    padding: "14px 18px"
    height: "52px"
  button-primary-hover:
    backgroundColor: "{colors.ink-soft}"
    textColor: "{colors.surface}"
    rounded: "{rounded.control}"
  button-outline:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    padding: "12px 16px"
    height: "46px"
  input:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    padding: "12px 13px"
    height: "48px"
  panel:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.panel}"
    padding: "22px"
  badge:
    backgroundColor: "{colors.accent-soft}"
    textColor: "{colors.ink}"
    rounded: "{rounded.pill}"
    padding: "4px 10px"
---

# Design System: Garita

## Overview

**Creative North Star: "El parte de garita"**

Garita se ve como el cruce entre una senal de parqueadero y un tiquete de caja: tipografia condensada de rotulo para placas, cifras y titulos; papel blanco sobre concreto claro; tinta casi negra; y un amarillo de senal que solo aparece donde hay una accion o un dato importante. La interfaz es una mesa de trabajo, no un tablero decorativo.

El patio no vive dentro de una tarjeta: es una lista de tiquetes sobre el fondo. La entrada y el cobro si son paneles blancos con borde fino, y el cobro se corta con una linea perforada como recibo. El cierre del dia usa un bloque de tinta con el total en grande y un cuadre tipo tiquete al lado.

**Key Characteristics:**
- Densidad media, jerarquia por escala y peso, no por sombras fuertes.
- Acento amarillo de senal reservado para seleccion, totales y confirmaciones.
- Datos en cifras tabulares; placas y montos en Archivo Narrow.
- Un solo tema claro, pensado para luz de garita y pantallas brillantes.

## Colors

Paleta restringida: concreto claro, tinta y un amarillo de senal. Los colores semanticos aparecen solo en errores y confirmaciones.

### Primary
- **Asfalto** (`#111A1F`): texto principal, botones primarios, tiquete seleccionado y bloque de recaudo total.
- **Amarillo de senal** (`#F3C433`): seleccion de tipo de vehiculo, foco, cifras destacadas y acentos de marca. Nunca se usa como texto sobre blanco.
- **Amarillo tenue** (`#FBF2CF`): fondo de la pestana activa, insignia de validacion y resaltados suaves.

### Neutral
- **Concreto** (`#ECEFEA`): fondo de pagina y de las muescas del tiquete.
- **Papel** (`#FFFFFF`): paneles, campos y tiquetes.
- **Papel suave** (`#F6F7F4`): estados hover, campos deshabilitados y notas.
- **Tinta suave** (`#1C2A31`): hover de botones primarios.
- **Linea** (`#D8DDD7`) y **Linea fuerte** (`#BCC4BC`): bordes de paneles, separadores y lineas punteadas.
- **Gris pizarra** (`#56656C`): texto secundario, ayudas y etiquetas.

### Semantic
- **Rojo ladrillo** (`#A8251B`): errores de validacion.
- **Verde retiro** (`#17603A`): confirmacion de salida y estados positivos.

### Named Rules
**The One Signal Rule.** El amarillo solo marca lo que el operador debe mirar o tocar: seleccion, foco, total y confirmacion. Si todo es amarillo, nada es amarillo.

## Typography

**Display Font:** Archivo Narrow (respaldo Arial Narrow, sans-serif)
**Body Font:** Archivo (respaldo Segoe UI, sans-serif)

**Character:** Archivo Narrow da voz de rotulo y tiquete a placas, titulos y montos; Archivo mantiene los formularios y tablas legibles sin competir con las cifras.

### Hierarchy
- **Display** (Archivo Narrow 700, 44 px, 1.0): titulo de la vista de garita; 72 px para el recaudo total del dia.
- **Headline** (Archivo Narrow 700, 26 a 30 px, 1.05): titulos de panel y de seccion.
- **Title** (Archivo 700, 16 a 18 px, 1.25): nombres de vehiculo, subtotales y encabezados de dialogo.
- **Body** (Archivo 400, 15 px, 1.45): texto de apoyo, campos y celdas. Parrafos de ayuda maximo 60 caracteres por linea.
- **Label** (Archivo 600, 12 a 13 px, 0.02 a 0.1 em): etiquetas de campo, metadatos y encabezados de tabla en mayusculas.
- **Plate** (Archivo Narrow 700, 22 a 40 px, 0.03 em): placas de vehiculos, siempre en mayusculas y con cifras tabulares.

### Named Rules
**The Plate Rule.** La placa es el dato mas reconocible del patio: siempre en Archivo Narrow, mayusculas y sin reducir por debajo de 20 px en listas.

## Layout

- App shell con sidebar fijo de 264 px a la izquierda desde 1280 px: fondo papel, franja amarilla superior de 4 px, marca arriba, seis vistas numeradas y estado del turno al pie con reloj local en vivo y fecha actual.
- El sidebar es la unica navegacion principal. Cada bloque vive en su propia vista: 00 Registro, 01 Entrada, 02 En patio, 03 Salida, 04 Historial del dia y 05 Tarifas. Las rutas son `#/registro`, `#/entrada`, `#/patio`, `#/salida`, `#/historial` y `#/tarifas`. La vista inicial es Registro.
- Por debajo de 1280 px el sidebar se convierte en un panel deslizante que se abre con un boton de menu; una barra superior de 64 px muestra menu, marca y reloj. No hay barra inferior.
- El contenido se alinea a la izquierda con 32 px de margen lateral y un ancho maximo por vista: Registro 960 px, Entrada 860 px, En patio 940 px, Salida 920 px, Historial 1220 px y Tarifas 1080 px.
- Registro usa dos columnas (formulario del operador y credencial de turno en tinta) y se apila por debajo de 780 px. La credencial muestra el nombre y el documento como vista previa del registro.
- Salida usa dos columnas (tiquete de cobro de 440 px y referencia de tarifas de 260 a 320 px) y se apila por debajo de 780 px. El espaciado del tiquete se compacta para que el boton de confirmar quepa en una ventana de 900 px de alto.
- Tarifas usa dos columnas (formulario y tarjeta de tinta con la regla de cobro) y se apila por debajo de 900 px.
- Historial: grilla de cierre en dos columnas (recaudo total y cuadre) que se apila en pantallas angostas; tabla en escritorio y tarjetas equivalentes por debajo de 980 px.
- Ritmo vertical en multiplos de 4 px; separacion generosa arriba de titulos (28 a 32 px) y compacta dentro de grupos (8 a 14 px).

## Elevation & Depth

La profundidad es tactil y discreta: los paneles se separan del concreto con un borde de 1 px y una sombra amplia y baja (`0 24px 40px -32px rgba(17, 26, 31, 0.32)`). Los tiquetes del patio usan una sombra de 1 px y al seleccionarse pasan a tinta plana. Los botones primarios tienen un desplazamiento de 1 px al pasar el cursor y vuelven al presionarse. No hay vidrio, desenfoques decorativos ni halos de color.

## Shapes

- Paneles: radio de 16 px.
- Campos, botones y tiquetes: radio de 10 px.
- Etiquetas pequenas e insignias de icono: radio de 6 px.
- Pestanas, chips e insignias de estado: radio completo (999 px).
- El panel de cobro tiene muescas circulares a los lados sobre una linea punteada, como un tiquete perforado. Es el unico motivo decorativo del sistema.

## Components

### Buttons
- **Shape:** radio de 10 px, altura minima de 46 px; el primario mide 52 px.
- **Primary:** fondo tinta, texto papel, icono opcional a la izquierda y flecha a la derecha; peso 600.
- **Hover / Focus:** hover con tinta suave y desplazamiento de -1 px; foco con contorno de tinta de 2 px y anillo amarillo de 4 px; activo con escala 0.99.
- **Outline:** fondo papel, borde de linea fuerte, texto tinta; hover en papel suave.
- **Quiet / Link:** solo texto con subrayado en hover; usado para "Cambiar" y acciones secundarias.
- **Disabled:** opacidad 0.45, sin desplazamiento y cursor no permitido.

### Chips (filtros)
- **Style:** pastilla de 36 px de alto con borde linea; activa en tinta con texto papel; inactiva en papel con texto gris pizarra.
- **State:** hover con borde tinta; foco visible igual que en botones.

### Panels / Containers
- **Corner Style:** 16 px.
- **Background:** papel; el bloque de recaudo total invierte a tinta.
- **Border:** 1 px de linea.
- **Shadow Strategy:** sombra baja descrita en Elevacion.
- **Internal Padding:** 22 px en escritorio, 18 px en movil.

### Inputs / Fields
- **Style:** fondo papel, borde de 1 px linea fuerte, radio 10 px, altura 48 px, texto tinta de 15 px; etiqueta arriba en 13 px peso 600.
- **Focus:** borde tinta y anillo amarillo de 3 px; el campo no cambia de tamano.
- **Error:** borde rojo ladrillo, mensaje debajo del campo en 12.5 px, `aria-invalid="true"`.
- **Validacion en vivo:** los mensajes de ayuda cambian a verde retiro cuando la comprobacion es correcta y a rojo ladrillo cuando falla; el boton primario se deshabilita mientras el dato no sea valido.
- **Disabled:** fondo papel suave y texto gris pizarra.

### Navigation
- **Sidebar:** 264 px, fondo papel, borde derecho linea y franja amarilla de 4 px en el borde superior. Marca arriba; luego titulo "Mesa de garita" y seis enlaces con numero, icono y etiqueta (00 Registro, 01 Entrada, 02 En patio, 03 Salida, 04 Historial del dia, 05 Tarifas).
- **Item inactivo:** texto gris pizarra, numero en Archivo Narrow y contador en pastilla gris. Hover en papel suave con borde linea.
- **Item activo:** fondo amarillo de senal, borde tinta, sombra interior de 1 px y desplazamiento de 2 px en tinta; numero e icono en tinta y contador invertido a tinta con texto papel. Replica el estado seleccionado de los tipos de vehiculo.
- **Contadores:** solo en En patio y Historial del dia; indican vehiculos activos y salidas cobradas.
- **Estado del turno:** al pie del sidebar, con punto pulsante, hora local actual en formato de 24 horas (Archivo Narrow de 42 px) y fecha larga actual en gris pizarra. Se actualiza cada segundo con la hora del equipo; al cambiar el dia se actualizan el sidebar, la barra de ventana angosta y las fechas de los encabezados.
- **Barra de ventana angosta:** 64 px, fondo papel, borde inferior linea, boton de menu de 44 px, marca compacta y reloj a la derecha. Por debajo de 1280 px reemplaza al sidebar fijo.

### Signature Components
- **Formulario de entrada:** panel papel con "¿Quien registra?" (nombre, tipo de documento del catalogo ampliado y numero de documento) y "Vehiculo". Los tipos de vehiculo son solo Carro y Moto, en una grilla de dos columnas. Placa y Confirmar placa van en la misma fila, siempre en dos columnas, con normalizacion a mayusculas sin espacios; el boton "Registrar entrada" solo se habilita cuando ambas placas coinciden y la placa tiene entre 5 y 8 caracteres. No incluye campo de hora de entrada.
- **Tiquete de patio:** fila seleccionable con icono de vehiculo, placa grande, tipo, hora de entrada, tiempo transcurrido en vivo, tarifa y llamada "Cobrar". Seleccionado se invierte a tinta con placa amarilla.
- **Tiquete de cobro:** panel con vehiculo, horas de entrada y salida, lineas de calculo, total grande, forma de pago y confirmacion tipo sello. En la vista Salida lo acompanan, como referencia, las tarifas vigentes y el acceso a editarlas.
- **Cuadre del dia:** lineas con puntos guia que suman efectivo, transferencias y validaciones, con nota explicita de cuanto entro por validaciones.
- **Formulario de registro:** panel papel con leyenda "¿Quien opera la garita?", campos de nombre completo, tipo de documento y numero de documento, y boton primario "Guardar registro". El selector de tipo de documento agrupa el catalogo ampliado: documentos colombianos (RC, TI, CC, NUIP), para extranjeros (TE, CE, PA, DIE, PEP, PPT, PTP, SC, CD, PONU), tributarios (NIT, NIT-EX) y otros (CNV, OTRO). Los documentos numericos aceptan solo digitos; los alfanumericos se convierten a mayusculas.
- **Credencial de turno:** tarjeta de tinta junto al formulario con etiqueta "00 Operador del turno", icono de usuario, nombre en Archivo Narrow grande, documento en amarillo con formato `TIPO · numero`, nota de asociacion al turno y estado "Turno abierto" al pie. Se actualiza en vivo con cada cambio del formulario; si un campo queda vacio muestra un texto de reemplazo en color apagado. Usa el mismo patron diagonal amarillo de las tarjetas de tinta.
- **Regla de cobro:** tarjeta de tinta en la vista Tarifas con el patron diagonal amarillo, tres ejemplos de redondeo (48 min = 1 h, 61 min = 2 h, 3 h 42 min = 4 h) y la nota de cuando aplican los cambios.
- **Campo de tarifa:** tarjeta papel suave con icono del tipo de vehiculo, entrada de dinero con prefijo y sufijo `/h`, y la unidad "COP por hora o fraccion" debajo. Solo existen dos campos: Carro y Moto.

## Do's and Don'ts

### Do:
- **Do** usar el amarillo de senal solo en seleccion, foco, totales y confirmaciones.
- **Do** mostrar tiempo, tarifa y total actualizados en el mismo lugar donde se confirma la salida.
- **Do** mantener las placas en mayusculas y con cifras tabulares.
- **Do** explicar la regla de cobro por hora o fraccion junto al calculo y en el dialogo de tarifas.
- **Do** separar visualmente el dinero que entra por validacion del efectivo y las transferencias.

### Don't:
- **Don't** usar amarillo como color de texto sobre blanco ni como fondo de texto largo.
- **Don't** meter el patio en tarjetas con sombra fuerte: la lista de tiquetes va sobre el concreto.
- **Don't** usar vidrio, degradados de texto, halos de color ni sombras negras duras.
- **Don't** mostrar montos sin desglose de pago cuando haya validacion.
- **Don't** usar mas de una familia tipografica ademas de Archivo y Archivo Narrow.
