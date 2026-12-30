# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Operadores de garita y administradores de un parqueadero pequeno o mediano en Colombia. Trabajan de pie o en un mostrador, muchas veces con una sola mano en el celular, y necesitan registrar movimientos rapido sin perder de vista cuanto dinero entra.

## Product Purpose

Reemplazar la libreta de garita por una mesa de trabajo diaria: registrar quien autoriza cada movimiento, que vehiculo entra y a que hora, calcular cuanto cuesta su estadia al salir y cerrar la caja del dia con el detalle de efectivo, transferencias y validaciones.

## Positioning

Una sola pantalla operativa que une el patio en vivo con el cobro. El operador ve los vehiculos que siguen adentro, selecciona uno y obtiene al instante tiempo, tarifa por tipo de vehiculo, total y forma de pago. El cierre del dia separa cuanto dinero entro por validaciones del resto del recaudo.

## Operating Context

- Moneda: peso colombiano (COP). Hora local del dispositivo, formato de 24 horas.
- Jornada diaria. El historial y el cierre muestran solo los cobros cuya salida ocurrio hoy.
- Cobro por hora o fraccion: un vehiculo que permanece 61 minutos paga 2 horas.
- Los datos viven en el navegador (localStorage). No hay backend ni multiusuario.

## Capabilities and Constraints

Confirmado por el brief:

- Registrar quien realiza la accion: nombre completo, tipo de documento y numero de documento. El tipo de documento usa un catalogo ampliado y agrupado (documentos colombianos, para extranjeros, tributarios y otros).
- Registrar tipo de vehiculo (carro o moto) y placa, con un campo de confirmacion de placa que debe coincidir.
- Calcular al salir: tiempo total, tiempo facturable, tarifa por tipo de vehiculo y valor a pagar.
- Historial del dia con placa, tipo de vehiculo, hora de entrada, hora de salida y valor.
- Cierre del dia con el total y el monto ingresado por validaciones.

Supuestos de esta primera version, marcados para validar:

- Un solo parqueadero. Dos tipos fijos: carro y moto.
- Tarifas iniciales de ejemplo, editables desde la interfaz: carro $5.000/h y moto $2.500/h.
- Una validacion es una forma de pago: una entidad cubre total o parcialmente el cobro. Lo que cubre cuenta como ingreso por validacion; si cubre solo una parte, el saldo se registra como efectivo.
- Los datos de ejemplo son sinteticos y se regeneran al abrir en un dia distinto.

## Brand Commitments

Ninguno confirmado. Nombre de trabajo: Garita. Sin logotipo ni manual de marca existentes.

## Evidence on Hand

No hay datos, tarifas ni identidad visual reales. Todo el contenido de ejemplo es sintetico y debe reemplazarse antes de usar en produccion.

## Product Principles

- La accion primero: registrar una entrada o cerrar una salida debe tomar pocos campos y pocos clics.
- La cuenta a la vista: tiempo, tarifa y total se actualizan mientras el operador decide.
- La caja cuadra: cada peso tiene un origen visible (efectivo, transferencia o validacion).
- Nada de letra menuda: las reglas de cobro se explican donde se usan.

## Accessibility & Inclusion

- Formularios con etiquetas visibles, errores junto al campo y foco visible.
- Contraste AA en texto, campos y botones.
- Objetivos tactiles de al menos 44 px en movil.
- La informacion no depende solo del color: estados y formas de pago llevan texto o icono.
- Respeto por prefers-reduced-motion.
