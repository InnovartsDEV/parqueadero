# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Operadores de garita y administradores de un parqueadero pequeño o mediano en Colombia. Trabajan de pie o en un mostrador, muchas veces con una sola mano en el celular, y necesitan registrar movimientos rápido sin perder de vista cuánto dinero entra.

## Product Purpose

Reemplazar la libreta de garita por una mesa de trabajo diaria: registrar quién autoriza cada movimiento, qué vehículo entra y a qué hora, calcular cuánto cuesta su estadía al salir y cerrar la caja del día con el detalle de efectivo, transferencias y validaciones.

## Positioning

Una sola pantalla operativa que une el patio en vivo con el cobro. El operador ve los vehículos que siguen adentro, selecciona uno y obtiene al instante tiempo, tarifa por tipo de vehículo, total y forma de pago. El cierre del día separa cuánto dinero entró por validaciones del resto del recaudo.

## Operating Context

- Moneda: peso colombiano (COP). Hora local del dispositivo, formato de 24 horas.
- Jornada diaria. El historial y el cierre muestran solo los cobros cuya salida ocurrió hoy.
- Cobro por hora o fracción: un vehículo que permanece 61 minutos paga 2 horas.
- Los datos viven en el navegador (localStorage). No hay backend ni multiusuario.

## Capabilities and Constraints

Confirmado por el brief:

- Registrar quién realiza la acción: nombre completo, tipo de documento y número de cédula.
- Registrar tipo de vehículo, placa y hora de entrada.
- Calcular al salir: tiempo total, tiempo facturable, tarifa por tipo de vehículo y valor a pagar.
- Historial del día con placa, tipo de vehículo, hora de entrada, hora de salida y valor.
- Cierre del día con el total y el monto ingresado por validaciones.

Supuestos de esta primera versión, marcados para validar:

- Un solo parqueadero. Cuatro tipos fijos: carro, moto, camioneta y camión.
- Tarifas iniciales de ejemplo, editables desde la interfaz: carro $5.000/h, moto $2.500/h, camioneta $6.000/h, camión $10.000/h.
- Una validación es una forma de pago: una entidad cubre total o parcialmente el cobro. Lo que cubre cuenta como ingreso por validación; si cubre solo una parte, el saldo se registra como efectivo.
- Los datos de ejemplo son sintéticos y se regeneran al abrir en un día distinto.

## Brand Commitments

Ninguno confirmado. Nombre de trabajo: Garita. Sin logotipo ni manual de marca existentes.

## Evidence on Hand

No hay datos, tarifas ni identidad visual reales. Todo el contenido de ejemplo es sintético y debe reemplazarse antes de usar en producción.

## Product Principles

- La acción primero: registrar una entrada o cerrar una salida debe tomar pocos campos y pocos clics.
- La cuenta a la vista: tiempo, tarifa y total se actualizan mientras el operador decide.
- La caja cuadra: cada peso tiene un origen visible (efectivo, transferencia o validación).
- Nada de letra menuda: las reglas de cobro se explican donde se usan.

## Accessibility & Inclusion

- Formularios con etiquetas visibles, errores junto al campo y foco visible.
- Contraste AA en texto, campos y botones.
- Objetivos táctiles de al menos 44 px en pantallas de toque.
- La información no depende solo del color: estados y formas de pago llevan texto o icono.
- Respeto por `prefers-reduced-motion`.
