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

- Barra superior fija de 72 px con marca, navegacion principal, reloj en vivo y boton de tarifas. En pantallas menores a 1160 px la navegacion principal pasa a una barra inferior fija.
- Ancho maximo de 1440 px con 32 px de margen lateral en escritorio.
- Vista de garita en tres columnas desde 1160 px: entrada (330 a 360 px), patio (flexible) y cobro (340 a 380 px), con 18 a 20 px de separacion.
- Por debajo de 1160 px: pestanas "Registrar entrada" y "Salida y cobro" con una sola columna de maximo 680 px.
- Historial: grilla de cierre en dos columnas (recaudo total y cuadre) que se apila en pantallas angostas; tabla en escritorio y tarjetas equivalentes en movil.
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
- **Disabled:** fondo papel suave y texto gris pizarra.

### Navigation
- **Topbar:** 72 px, fondo papel, linea inferior y franja amarilla de 4 px en el borde superior. Marca a la izquierda; pestanas tipo pastilla con icono; activa en amarillo tenue con borde tinta.
- **Mobile bar:** 64 px mas area segura, fondo tinta, iconos y etiquetas en papel; activo en amarillo de senal.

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
