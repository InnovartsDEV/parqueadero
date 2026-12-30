---
name: Garita
description: Mesa de garita para parqueadero, con lengua visual de senaletica urbana y tiquete de cobro.
colors:
  ink: "#111A1F"
  ink-soft: "#1C2A31"
  ink-70: "#3F4E55"
  paper: "#ECEFEA"
  surface: "#FFFFFF"
  surface-soft: "#F6F7F4"
  accent: "#F3C433"
  accent-strong: "#E0AE17"
  accent-soft: "#FBF2CF"
  accent-deep: "#5B522F"
  line: "#D8DDD7"
  line-soft: "#E6E9E4"
  line-strong: "#BCC4BC"
  line-hover: "#8E9B93"
  placeholder: "#64747B"
  muted: "#56656C"
  muted-strong: "#3F4E55"
  on-ink: "#FFFFFF"
  on-ink-soft: "#C7D1CD"
  on-ink-muted: "#B9C5C1"
  on-ink-faint: "#C2CEC9"
  on-ink-sep: "#7E8F8A"
  nav-idle: "#C9D1CD"
  transfer-mark: "#8B9994"
  transfer-soft: "#EEF1F0"
  badge-line: "#D4DAD4"
  validation-line: "#E4D18C"
  validation-line-strong: "#E1CD88"
  validation-line-soft: "#E5D28E"
  validation-line-pale: "#E7D594"
  accent-track: "#E1E5DF"
  neutral-track: "#E3E7E1"
  danger: "#A8251B"
  danger-soft: "#FBEDEA"
  success: "#17603A"
  success-soft: "#E8F3EC"
  backdrop: "rgba(10, 18, 22, 0.64)"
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
  scale:
    micro: "9.5px"
    micro-lg: "10px"
    caption: "10.5px"
    label-xs: "11px"
    label-sm: "11.5px"
    label: "12px"
    label-md: "12.5px"
    body-xs: "13px"
    body-sm: "13.5px"
    body-md: "14px"
    body-compact: "14.5px"
    body: "15px"
    body-lg: "15.5px"
    title-xs: "16px"
    title-sm: "17px"
    title: "18px"
    title-md: "19px"
    title-lg: "20px"
    subtitle-sm: "22px"
    subtitle: "23px"
    headline-xs: "24px"
    headline-sm: "25px"
    headline: "26px"
    headline-md: "27px"
    headline-lg: "28px"
    headline-xl: "29px"
    display-xs: "30px"
    display-sm: "31px"
    display-md: "34px"
    display-lg: "36px"
    display-xl: "37px"
    display-2xl: "38px"
    display-3xl: "40px"
    display-4xl: "42px"
    display-mobile-max: "46px"
    display-max: "54px"
    metric-min: "60px"
    metric-mobile-max: "76px"
    metric-max: "90px"
rounded:
  xs: "2px"
  step: "4px"
  tag: "6px"
  control: "10px"
  brand: "11px"
  subcontrol: "12px"
  ticket: "14px"
  panel: "16px"
  stripe: "44px"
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
- **Asfalto** (`ink`): texto principal, botones primarios, tiquete seleccionado y bloque de recaudo total.
- **Amarillo de senal** (`accent`): seleccion de tipo de vehiculo, foco, cifras destacadas y acentos de marca. Nunca se usa como texto sobre blanco.
- **Amarillo tenue** (`accent-soft`): fondo de la pestana activa, insignia de validacion y resaltados suaves. Su borde es `validation-line-strong` y sus variantes de borde son `validation-line`, `validation-line-soft` y `validation-line-pale`.
- **Amarillo profundo** (`accent-deep`): texto de ayuda dentro de la caja de validacion, donde el fondo amarillo tenue exige mas contraste.

### Neutral
- **Concreto** (`paper`): fondo de pagina y de las muescas del tiquete.
- **Papel** (`surface`): paneles, campos y tiquetes.
- **Papel suave** (`surface-soft`): estados hover, campos deshabilitados y notas.
- **Tinta suave** (`ink-soft`): hover de botones primarios. **Tinta 70** (`ink-70`) y **gris pizarra** (`muted-strong`) cubren texto secundario fuerte.
- **Linea** (`line`), **linea suave** (`line-soft`) y **linea fuerte** (`line-strong`): bordes de paneles, separadores y lineas punteadas. **Linea hover** (`line-hover`) es el borde de campos al pasar el cursor.
- **Gris pizarra** (`muted`): texto secundario, ayudas y etiquetas. **Placeholder** (`placeholder`) es el gris de los textos de ejemplo, con contraste AA sobre papel.
- **Tinta invertida**: sobre fondo `ink` se usan `on-ink`, `on-ink-soft`, `on-ink-muted`, `on-ink-faint`, `on-ink-sep` y `nav-idle`; ninguna es gris neutro, todas estan tintadas hacia el verde frio de la tinta.
- **Rieles y marcas**: `neutral-track` y `accent-track` son los fondos de contadores y esqueletos; `transfer-mark` y `transfer-soft` distinguen transferencias; `badge-line` es el borde de insignias neutras.

### Semantic
- **Rojo ladrillo** (`danger`) y **rojo tenue** (`danger-soft`): errores de validacion.
- **Verde retiro** (`success`) y **verde tenue** (`success-soft`): confirmacion de salida y estados positivos.
- **Fondo de dialogo** (`backdrop`): tinta al 64% con desenfoque leve solo para separar el dialogo del resto de la pagina.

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

**Escala observada:** micro etiquetas 9.5 a 11 px; etiquetas y metadatos 11.5 a 13.5 px; cuerpo 14 a 15.5 px; titulos de componente 16 a 22 px; titulares de panel 23 a 34 px; titulares de vista 36 a 42 px; cifra de recaudo 54 a 90 px. Los pasos intermedios existen para mantener jerarquia densa sin cambiar de familia.

### Named Rules
**The Plate Rule.** La placa es el dato mas reconocible del patio: siempre en Archivo Narrow, mayusculas y sin reducir por debajo de 20 px en listas.

## Layout

- Barra superior fija de 72 px con marca, navegacion principal, reloj en vivo y boton de tarifas. En pantallas menores a 1160 px la navegacion principal pasa a una barra inferior fija.
- Ancho maximo de 1440 px con 32 px de margen lateral en escritorio.
- Vista de garita en tres columnas desde 1160 px: entrada (330 a 360 px), patio (flexible) y cobro (340 a 380 px), con 18 a 20 px de separacion.
- Por debajo de 1160 px: pestanas "Registrar entrada" y "Salida y cobro" con una sola columna de maximo 680 px.
- Historial: grilla de cierre en dos columnas (recaudo total y cuadre) que se apila en pantallas angostas; tabla en escritorio y tarjetas equivalentes en movil.
- Ritmo vertical en multiplos de 4 px; separacion generosa arriba de titulos (28 a 32 px) y compacta dentro de grupos (8 a 14 px).

## Elevation & Depth

La profundidad es tactil y discreta: los paneles se separan del concreto con un borde de 1 px y una sombra amplia y baja (`0 24px 40px -32px rgba(17, 26, 31, 0.32)`). Los tiquetes del patio usan una sombra de 1 px y al seleccionarse pasan a tinta plana. Los botones primarios tienen un desplazamiento de 1 px al pasar el cursor y vuelven al presionarse. No hay vidrio ni halos de color; el unico desenfoque es el fondo del dialogo, que separa la tarea modal sin decorar la pagina.

## Shapes

- Paneles y dialogos: radio de 16 px.
- Tiquetes del patio y estado vacio del patio: radio de 14 px.
- Subcontroles (opciones de tipo de vehiculo, caja de validacion, campos del operador de salida, tarjetas de tarifa, bloques de exito y comprobante): radio de 12 px.
- Campos, botones, pestanas moviles, botones de icono y tarjetas de metodo de pago: radio de 10 px.
- Marca de la barra superior: radio de 11 px.
- Etiquetas pequenas e insignias de icono de 46 px: radio de 6 px.
- Numeros de paso: radio de 4 px. Marcas del cuadre: radio de 2 px.
- Pastillas, chips, insignias de estado y campos de busqueda: radio completo (999 px).
- El bloque de rayas diagonales del recaudo total usa un radio de 44 px.
- El panel de cobro tiene muescas circulares a los lados sobre una linea punteada, como un tiquete perforado. Es el unico motivo decorativo del sistema, junto con la trama de rayas del bloque de recaudo.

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
- **Disabled:** fondo papel suave y texto gris pizarra.

### Navigation
- **Topbar:** 72 px (62 px en movil), fondo papel, linea inferior y franja amarilla de 4 px en el borde superior. Marca a la izquierda; pestanas tipo pastilla con icono; activa en amarillo tenue con borde tinta.
- **Mobile bar:** 64 px mas area segura, fondo tinta, iconos y etiquetas en papel; activo en amarillo de senal.
- **Pestanas moviles:** control segmentado de dos opciones, sticky debajo de la topbar entre 0 y 1159 px; la opcion activa se invierte a tinta.
- **Comprobante:** dialogo modal con encabezado, placa invertida en tinta con placa amarilla, grilla de datos, secciones de pago y responsables, y pie con fecha.

### Signature Components
- **Tiquete de patio:** fila seleccionable con icono de vehiculo, placa grande, tipo, hora de entrada, tiempo transcurrido en vivo, tarifa y llamada "Cobrar". Seleccionado se invierte a tinta con placa amarilla.
- **Tiquete de cobro:** panel con vehiculo, horas de entrada y salida, lineas de calculo, total grande, forma de pago y confirmacion tipo sello.
- **Cuadre del dia:** lineas con puntos guia que suman efectivo, transferencias y validaciones, con nota explicita de cuanto entro por validaciones.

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
