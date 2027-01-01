/* ==========================================================================
   Garita · Frontend conectado al backend Tauri + SQLite
   Navegación, reloj y flujos de ingreso, patio, salida, historial y tarifas.
   ========================================================================== */
(() => {
  'use strict';

  const tauri = window.__TAURI__;
  const hasBackend = Boolean(tauri && tauri.core && typeof tauri.core.invoke === 'function');
  const VIEWS = ['registro', 'entrada', 'patio', 'salida', 'historial', 'tarifas', 'logs'];
  const TITLES = {
    registro: 'Registro · La Marina',
    entrada: 'Entrada · La Marina',
    patio: 'En patio · La Marina',
    salida: 'Cobro y salida · La Marina',
    historial: 'Historial del día · La Marina',
    tarifas: 'Tarifas · La Marina',
    logs: 'Logs · La Marina'
  };

  const LOG_ACTION_LABELS = {
    INGRESO_REGISTRADO: 'Ingreso registrado',
    ALERTA_INGRESO_ABIERTO: 'Alerta de ingreso abierto',
    TIQUETE_INGRESO_IMPRESO: 'Tiquete de ingreso impreso',
    SELECCION_INGRESO_A_CERRAR: 'Ingreso seleccionado para salida',
    CONFIRMACION_PAGO: 'Pago confirmado',
    PAGO_NO_RECIBIDO: 'Pago no recibido',
    SALIDA_REGISTRADA: 'Salida registrada',
    TIQUETE_SALIDA_IMPRESO: 'Tiquete de salida impreso',
    USUARIO_CREADO: 'Operador / usuario creado',
    USUARIO_EDITADO: 'Usuario editado',
    USUARIO_INACTIVADO: 'Usuario inactivado',
    USUARIO_REACTIVADO: 'Usuario reactivado',
    PARAMETRO_MODIFICADO: 'Tarifa modificada',
    CONSULTA_LOG: 'Consulta de logs',
    REPORTE_GENERADO: 'Reporte generado',
    REPORTE_EXPORTADO: 'Reporte exportado',
    INGRESO_MARCADO_EQUIVOCADO: 'Entrada marcada como equivocada',
    SALIDA_MARCADA_EQUIVOCADA: 'Salida marcada como equivocada',
    INGRESO_CORREGIDO: 'Entrada corregida',
    TIQUETE_INGRESO_REIMPRESO: 'Tiquete de ingreso reimpreso',
    TIQUETE_SALIDA_REIMPRESO: 'Tiquete de salida reimpreso',
    QR_TEXTO_MODIFICADO: 'Texto QR modificado'
  };

  const RECEIPT_BUSINESS = {
    name: 'Parqueadero Parque de la Marina',
    address: 'Cl. 30, Cartagena de Indias, Bolívar',
    nit: '9021396024',
    schedule: '24 HORAS'
  };

  const QR_TEXTO_POR_DEFECTO = '00020101021126320014CO.COM.RBM.LLA0510009417684549250014CO.COM.RBM.RED0103RBM50310013CO.COM.RBM.CU0110009417684551250013CO.COM.RBM.CA0104999952049999530317055020256040.005802CO5914LAMARINA01202760051300161051300162200703000080200110363180270016CO.COM.RBM.CANAL0103APP81250015CO.COM.RBM.CIVA01020182260014CO.COM.RBM.IVA01040.0083270015CO.COM.RBM.BASE01040.0084250015CO.COM.RBM.CINC01020185260014CO.COM.RBM.INC01040.0090430016CO.COM.RBM.TRXID0119000000fqWOpZuvAjCYq91460014CO.COM.RBM.SEC0124HxxuKkxYRjJuiDqAB+DMEng063042EE8';

  const RECEIPT_RATES = {
    A: {
      VEHICULO: '$9.400 (hora o fracción, IVA incluido)',
      MOTO: '$4.700 (hora o fracción, IVA incluido)'
    },
    B: {
      VEHICULO: '$9.400 (hora o fracción, IVA incluido)',
      MOTO: '$6.000 (1 a 12 h) / $12.000 (más de 12 h)'
    }
  };

  const TIPOS_DOCUMENTO_FALLBACK = [
    { valor: 'CC', etiqueta: 'Cédula de ciudadanía' },
    { valor: 'CE', etiqueta: 'Cédula de extranjería' },
    { valor: 'TI', etiqueta: 'Tarjeta de identidad' },
    { valor: 'PAS', etiqueta: 'Pasaporte' },
    { valor: 'PEP', etiqueta: 'Permiso Especial de Permanencia' },
    { valor: 'PPT', etiqueta: 'Permiso por Protección Temporal' },
    { valor: 'DNI', etiqueta: 'Documento Nacional de Identidad' },
    { valor: 'NIT', etiqueta: 'Número de Identificación Tributaria' },
    { valor: 'OTRO', etiqueta: 'Otro documento' }
  ];

  const state = {
    actores: [],
    tiposDocumento: [],
    actor: null,
    catalogo: null,
    parametros: [],
    entryTipo: 'VEHICULO',
    entryParqueadero: 'A',
    preview: null,
    pendingExit: null,
    report: null,
    vehicles: null,
    historyTipo: '',
    historyQuery: '',
    historyDate: '',
    patioVehiculos: [],
    patioQuery: '',
    patioSort: 'reciente',
    logs: [],
    logsQuery: '',
    qrTexto: '',
    ticket: null,
    receiptMistake: null,
    mistakeTarget: null,
    exitTipoPago: '',
    booting: true
  };

  const $ = (selector, root = document) => root.querySelector(selector);
  const $$ = (selector, root = document) => Array.from(root.querySelectorAll(selector));

  /* ========================================================================
     Utilidades
     ======================================================================== */

  function escapeHtml(value) {
    return String(value == null ? '' : value)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function fmtPesos(value) {
    const number = Number(value) || 0;
    const negative = number < 0;
    const digits = String(Math.abs(Math.trunc(number))).replace(/\B(?=(\d{3})+(?!\d))/g, '.');
    return `${negative ? '-$ ' : '$ '}${digits}`;
  }

  function fmtMiles(value) {
    return String(Math.abs(Math.trunc(Number(value) || 0))).replace(/\B(?=(\d{3})+(?!\d))/g, '.');
  }

  function fmtDoc(value) {
    const text = String(value || '');
    return /^\d+$/.test(text) ? text.replace(/\B(?=(\d{3})+(?!\d))/g, '.') : text;
  }

  function pad2(value) {
    return String(value).padStart(2, '0');
  }

  function parseBd(text) {
    const match = /^(\d{4})-(\d{2})-(\d{2})[ T](\d{2}):(\d{2}):(\d{2})/.exec(String(text || ''));
    if (!match) return null;
    return new Date(
      Number(match[1]), Number(match[2]) - 1, Number(match[3]),
      Number(match[4]), Number(match[5]), Number(match[6])
    );
  }

  function formatClock(date, { seconds = false } = {}) {
    const suffix = date.getHours() >= 12 ? 'PM' : 'AM';
    const hours12 = date.getHours() % 12 || 12;
    const base = `${hours12}:${pad2(date.getMinutes())}`;
    return `${base}${seconds ? `:${pad2(date.getSeconds())}` : ''} ${suffix}`;
  }

  function fmtTime(text) {
    const date = parseBd(text);
    return date ? formatClock(date, { seconds: true }) : '—';
  }

  function fmtTicketDate(text) {
    const date = parseBd(text);
    if (!date) return String(text || '—');
    return `${pad2(date.getDate())}/${pad2(date.getMonth() + 1)}/${date.getFullYear()} ${formatClock(date, { seconds: true })}`;
  }

  function fmtReceiptDate(text) {
    const date = parseBd(text);
    if (!date) return '—';
    return `${pad2(date.getDate())}-${pad2(date.getMonth() + 1)}-${String(date.getFullYear()).slice(-2)}`;
  }

  function fmtReceiptTime(text) {
    const date = parseBd(text);
    if (!date) return '—';
    const hours24 = date.getHours();
    const suffix = hours24 >= 12 ? 'p. m.' : 'a. m.';
    const hours12 = hours24 % 12 || 12;
    return `${pad2(hours12)}:${pad2(date.getMinutes())}:${pad2(date.getSeconds())} ${suffix}`;
  }

  function receiptQrSvg(payload, label) {
    const qrFactory = window.qrcode;
    if (typeof qrFactory !== 'function' || !payload) return '';
    if (qrFactory.stringToBytesFuncs && qrFactory.stringToBytesFuncs['UTF-8']) {
      qrFactory.stringToBytes = qrFactory.stringToBytesFuncs['UTF-8'];
    }
    let qr;
    try {
      qr = qrFactory(0, 'L');
      qr.addData(String(payload), 'Byte');
      qr.make();
    } catch (error) {
      return '';
    }
    const count = qr.getModuleCount();
    const margin = 4;
    const size = count + margin * 2;
    const cells = [];
    for (let row = 0; row < count; row += 1) {
      for (let col = 0; col < count; col += 1) {
        if (qr.isDark(row, col)) cells.push(`M${col + margin} ${row + margin}h1v1h-1z`);
      }
    }
    const aria = label ? `Código QR del tiquete ${label}` : 'Código QR del tiquete';
    return `<svg class="rs-qr" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size} ${size}" shape-rendering="crispEdges" role="img" aria-label="${escapeHtml(aria)}">
      <rect width="${size}" height="${size}" fill="#fff"/>
      <path d="${cells.join('')}" fill="#000"/>
    </svg>`;
  }

  function buildReceiptQrPayload() {
    return String(state.qrTexto || QR_TEXTO_POR_DEFECTO).trim();
  }

  function base64ToBytes(base64) {
    const binary = window.atob(base64);
    const bytes = new Uint8Array(binary.length);
    for (let index = 0; index < binary.length; index += 1) {
      bytes[index] = binary.charCodeAt(index);
    }
    return bytes;
  }

  function bytesToBase64(bytes) {
    let binary = '';
    const chunk = 0x8000;
    for (let index = 0; index < bytes.length; index += chunk) {
      binary += String.fromCharCode.apply(null, bytes.subarray(index, index + chunk));
    }
    return window.btoa(binary);
  }

  function buildReceiptPdf(width, height, jpegBase64) {
    // Página de 80 mm con margen de seguridad de 5 mm por lado para que la
    // impresora térmica no recorte el contenido en los bordes.
    const mmToPt = 72 / 25.4;
    const pageWidth = 80 * mmToPt;
    const margin = 5 * mmToPt;
    const contentWidth = pageWidth - margin * 2;
    const contentHeight = contentWidth * (height / width);
    const pageHeight = contentHeight + margin * 2;
    const jpegBytes = base64ToBytes(jpegBase64);
    const encoder = new TextEncoder();
    const parts = [];
    let length = 0;

    function push(value) {
      const bytes = typeof value === 'string' ? encoder.encode(value) : value;
      parts.push(bytes);
      length += bytes.length;
    }

    const offsets = [0, 0, 0, 0, 0, 0];
    push('%PDF-1.4\n');

    offsets[1] = length;
    push('1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n');
    offsets[2] = length;
    push('2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n');
    offsets[3] = length;
    push(`3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${pageWidth.toFixed(2)} ${pageHeight.toFixed(2)}] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>\nendobj\n`);

    offsets[4] = length;
    push(`4 0 obj\n<< /Type /XObject /Subtype /Image /Width ${width} /Height ${height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length ${jpegBytes.length} >>\nstream\n`);
    push(jpegBytes);
    push('\nendstream\nendobj\n');

    const content = `q\n${contentWidth.toFixed(2)} 0 0 ${contentHeight.toFixed(2)} ${margin.toFixed(2)} ${margin.toFixed(2)} cm\n/Im0 Do\nQ\n`;
    const contentBytes = encoder.encode(content);
    offsets[5] = length;
    push(`5 0 obj\n<< /Length ${contentBytes.length} >>\nstream\n`);
    push(contentBytes);
    push('\nendstream\nendobj\n');

    const xrefOffset = length;
    let xref = 'xref\n0 6\n0000000000 65535 f \n';
    for (let index = 1; index <= 5; index += 1) {
      xref += `${String(offsets[index]).padStart(10, '0')} 00000 n \n`;
    }
    push(xref);
    push(`trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n${xrefOffset}\n%%EOF\n`);

    const pdf = new Uint8Array(length);
    let position = 0;
    for (const part of parts) {
      pdf.set(part, position);
      position += part.length;
    }
    return pdf;
  }

  async function printTicketToDefaultPrinter(ticket) {
    const sheet = $('#ticketText .receipt-sheet');
    if (!sheet) throw new Error('No hay un tiquete listo para imprimir.');
    if (typeof window.html2canvas !== 'function') {
      throw new Error('No se pudo preparar el tiquete para imprimir.');
    }
    const canvas = await window.html2canvas(sheet, {
      backgroundColor: '#ffffff',
      scale: 3,
      useCORS: true,
      logging: false
    });
    const jpegUrl = canvas.toDataURL('image/jpeg', 0.95);
    const jpegBase64 = jpegUrl.slice(jpegUrl.indexOf(',') + 1);
    const pdfBytes = buildReceiptPdf(canvas.width, canvas.height, jpegBase64);
    const codigo = (ticket.tiquete && ticket.tiquete.codigo) || '';
    const title = encodeURIComponent(`Tiquete ${codigo}`.trim());
    const result = await call('plugin:printer|print_pdf_data', {
      payload: {
        printerName: null,
        data: bytesToBase64(pdfBytes),
        settings: `paper=auto,simplex,noscale,portrait,monochrome,center,1x,title=${title}`
      }
    });
    if (result && result.success === false) {
      throw new Error(result.message || 'No se pudo enviar el tiquete a la impresora.');
    }
    return result;
  }

  function buildReceiptHtml({ tipo, datos, tiquete }) {
    if (!datos) return '';
    const esSalida = tipo === 'SALIDA';
    const fechaHora = esSalida ? datos.salida_en : datos.ingreso_en;
    const codigo = (tiquete && tiquete.codigo) || datos.codigo || '';
    const placa = String(datos.placa || '').toUpperCase();
    const codigoIngreso = esSalida
      ? String(datos.codigo_ingreso || '')
      : String(datos.codigo || codigo || '');
    const identificacion = placa || codigoIngreso;
    const identificacionLabel = placa ? 'IDENTIFICACION: PLACA' : 'IDENTIFICACION: ID';
    const parque = datos.parqueadero || 'A';
    const tipoVehiculo = datos.tipo_vehiculo === 'MOTO' ? 'Motocicleta' : 'Automóvil';
    const tarifas = RECEIPT_RATES[parque] || RECEIPT_RATES.A;
    const operador = datos.registrado_por && datos.registrado_por.nombre_completo
      ? datos.registrado_por.nombre_completo
      : '—';
    const qrLabel = fmtReceiptDate(fechaHora).slice(0, 5);
    const qrPayload = buildReceiptQrPayload({ tipo, datos, tiquete });
    const salidaExtra = esSalida
      ? `<div class="rs-rule"></div>
        <div class="rs-row"><span class="rs-strong">SALIDA DE VEHICULO</span></div>
        ${codigoIngreso ? `<div class="rs-row"><span>ID INGRESO:</span><span>${escapeHtml(codigoIngreso)}</span></div>` : ''}
        <div class="rs-row"><span>FECHA INGRESO:</span><span>${escapeHtml(fmtReceiptDate(datos.ingreso_en))}</span><span>HORA:</span><span>${escapeHtml(fmtReceiptTime(datos.ingreso_en))}</span></div>
        <div class="rs-row"><span>FECHA SALIDA:</span><span>${escapeHtml(fmtReceiptDate(datos.salida_en))}</span><span>HORA:</span><span>${escapeHtml(fmtReceiptTime(datos.salida_en))}</span></div>
        <div class="rs-row"><span>PERMANENCIA:</span><span>${escapeHtml(datos.permanencia_texto || '')}</span></div>
        <div class="rs-row"><span>HORAS COBRADAS:</span><span>${escapeHtml(datos.modalidad === 'TARIFA_UNICA' ? 'Tarifa única' : String(datos.horas_cobradas ?? 0))}</span></div>
        <div class="rs-row"><span>TIPO DE PAGO:</span><span>${escapeHtml(tipoPagoLabel(datos.tipo_pago))}</span></div>
        ${datos.factura_electronica ? `<div class="rs-row"><span>FACTURA ELECTRÓNICA:</span><span>SI</span></div>
        <div class="rs-row"><span>IDENTIFICACIÓN:</span><span>${escapeHtml(datos.factura_identificacion || '—')}</span></div>
        <div class="rs-row"><span>CORREO:</span><span>${escapeHtml(datos.factura_correo || '—')}</span></div>` : ''}
        <div class="rs-total"><span>YA PAGÓ:</span><span>${escapeHtml(fmtPesos(datos.total || 0))}</span></div>`
      : '';
    return `<article class="receipt-sheet">
      <header class="rs-head">
        <div class="rs-brand">${escapeHtml(RECEIPT_BUSINESS.name)}</div>
        <div>${escapeHtml(RECEIPT_BUSINESS.address)}</div>
        <div class="rs-nit">NIT: ${escapeHtml(RECEIPT_BUSINESS.nit)}</div>
        <div class="rs-consorcio">
          <span>Consorcio Desarrollo urbano</span>
          <strong>La marina</strong>
        </div>
      </header>
      <div class="rs-rule"></div>
      <div class="rs-title">${esSalida ? 'SALIDA DE VEHICULO' : 'ENTRADA DE VEHICULO'}</div>
      <div class="rs-row rs-row--fecha"><span>FECHA:</span><span>${escapeHtml(fmtReceiptDate(fechaHora))}</span><span>HORA:</span><span>${escapeHtml(fmtReceiptTime(fechaHora))}</span></div>
      <div class="rs-row rs-row--plate"><span>${identificacionLabel}</span><strong>${escapeHtml(identificacion)}</strong></div>
      <div class="rs-row"><span>ESTADO: ${esSalida ? 'SALIDA' : 'INGRESO'}</span></div>
      <div class="rs-row"><span>TIPO: ${escapeHtml(tipoVehiculo)}</span></div>
      <div class="rs-rule rs-rule--double"></div>
      <div class="rs-row rs-row--split"><span>TURNO: Sistema</span><span>PARQUEADERO: ${escapeHtml(parque)}</span></div>
      <div class="rs-rule rs-rule--double"></div>
      <div class="rs-rates-grid">
        <div>
          <div class="rs-strong">VLR SERVICIO HORA O FRACCION:</div>
          <div>AUTOMOVIL: ${escapeHtml(tarifas.VEHICULO)}</div>
          <div>MOTOCICLETA: ${escapeHtml(tarifas.MOTO)}</div>
          <div class="rs-schedule">Horarios:<br>${escapeHtml(RECEIPT_BUSINESS.schedule)}</div>
        </div>
      </div>
      ${salidaExtra}
      <div class="rs-rule rs-rule--text">============ INFORMACION AL USUARIO ============</div>
      <div class="rs-legal">
        <div>El Parqueadero NO SE HACE RESPONSABLE POR:</div>
        <div>-Vehículos de cuya entrada no exista constancia.</div>
        <div>-Objetos que no son componentes integrales del vehículo dejados dentro del mismo.</div>
        <div>-Reclamos efectuados después del retiro del vehículo.</div>
        <div>-Accidentes causados por usuarios dentro del parqueadero y daños a terceros.</div>
        <div>-Daños por casos fortuitos o accidentes provocados por fenómenos naturales o causas de fuerza mayor ajenas al parqueadero.</div>
      </div>
      <footer class="rs-footer">
        <div>${esSalida ? 'Registró salida' : 'Registró entrada'}: ${escapeHtml(operador)}${codigo ? ` · ${escapeHtml(codigo)}` : ''}</div>
      </footer>
      ${esSalida ? '' : `<div class="rs-footer-qr">${receiptQrSvg(qrPayload, qrLabel)}</div>`}
    </article>`;
  }

  function fmtDuration(seconds) {
    const total = Math.max(0, Math.trunc(Number(seconds) || 0));
    const hours = Math.floor(total / 3600);
    const minutes = Math.floor((total % 3600) / 60);
    const secs = total % 60;
    if (hours > 0) return `${hours} h ${pad2(minutes)} min ${pad2(secs)} s`;
    if (minutes > 0) return `${minutes} min ${pad2(secs)} s`;
    return `${secs} s`;
  }

  function todayISO() {
    const now = new Date();
    return `${now.getFullYear()}-${pad2(now.getMonth() + 1)}-${pad2(now.getDate())}`;
  }

  function normalizePlate(value) {
    return String(value || '').toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 8);
  }

  function displayPlate(plate) {
    const clean = String(plate || '');
    return clean.length === 6 ? `${clean.slice(0, 3)} ${clean.slice(3)}` : (clean || '—');
  }

  function displayVehicleIdentity(placa, codigo) {
    const clean = String(placa || '').trim();
    if (clean) return displayPlate(clean);
    const code = String(codigo || '').trim();
    return code || '—';
  }

  function vehicleIdentityLabel(placa, codigo) {
    const identity = displayVehicleIdentity(placa, codigo);
    const code = String(codigo || '').trim();
    if (String(placa || '').trim() && code && code !== identity) {
      return `${identity} · ${code}`;
    }
    return identity;
  }

  function tipoLabel(tipo) {
    return tipo === 'MOTO' ? 'Moto' : 'Vehículo';
  }

  function tipoPagoLabel(tipo) {
    switch (String(tipo || '').toUpperCase()) {
      case 'EFECTIVO': return 'Efectivo';
      case 'TRANSFERENCIA': return 'Transferencia';
      case 'DATAFONO': return 'Datafono';
      default: return '—';
    }
  }

  function tipoIcon(tipo) {
    return tipo === 'MOTO' ? '#i-motorcycle' : '#i-car';
  }

  function modalidadLabel(modalidad) {
    return modalidad === 'TARIFA_UNICA' ? 'Tarifa única' : 'Hora o fracción';
  }

  function perfilLabel(perfil) {
    return perfil === 'ADMINISTRADOR' ? 'Administrador' : 'Operador';
  }

  function isAdminActor() {
    return Boolean(state.actor && state.actor.perfil === 'ADMINISTRADOR');
  }

  function tipoDocumentoLabel(code) {
    const found = state.tiposDocumento.find((item) => item.valor === code)
      || TIPOS_DOCUMENTO_FALLBACK.find((item) => item.valor === code);
    return found ? found.etiqueta : (code || 'Documento');
  }

  function actorName(actor) {
    if (!actor) return '—';
    return actor.nombre_completo || actor.email || 'Operador';
  }

  function actorDocLabel(actor) {
    if (!actor) return '—';
    return `${tipoDocumentoLabel(actor.tipo_documento)} ${fmtDoc(actor.cedula)}`;
  }

  function errorMessage(error) {
    if (!error) return 'Ocurrió un error desconocido.';
    if (typeof error === 'string') return error;
    return error.mensaje || error.message || JSON.stringify(error);
  }

  async function call(command, args = {}) {
    if (!hasBackend) {
      throw {
        codigo: 'SIN_BACKEND',
        mensaje: 'Abre la aplicación de escritorio (Tauri) para conectarse al backend SQLite.'
      };
    }
    return tauri.core.invoke(command, args);
  }

  let toastTimer = null;
  function showToast(message, kind = 'info') {
    const node = $('#toast');
    if (!node) return;
    node.textContent = message;
    node.hidden = false;
    node.className = `toast is-visible toast--${kind}`;
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => {
      node.classList.remove('is-visible');
      node.hidden = true;
    }, 4200);
  }

  /* ========================================================================
     Navegación, reloj y diálogo de tiquete
     ======================================================================== */

  const body = document.body;
  const main = $('#main');
  const sidebar = $('#appSidebar');
  const openSidebarButton = $('#openSidebar');
  const views = $$('[data-view]');
  const viewLinks = $$('.side-link[data-view-link]');
  const drawerQuery = window.matchMedia('(max-width: 1279px)');
  let currentView = 'registro';

  function viewFromHash() {
    const raw = window.location.hash.replace(/^#\/?/, '').split('?')[0];
    return VIEWS.includes(raw) ? raw : null;
  }

  function closeSidebar({ restoreFocus = false } = {}) {
    if (!body.classList.contains('sidebar-open')) return;
    body.classList.remove('sidebar-open');
    openSidebarButton.setAttribute('aria-expanded', 'false');
    if (restoreFocus) openSidebarButton.focus();
  }

  function openSidebar() {
    body.classList.add('sidebar-open');
    openSidebarButton.setAttribute('aria-expanded', 'true');
    window.requestAnimationFrame(() => {
      const target = sidebar.querySelector('.side-link.is-active') || sidebar.querySelector('a');
      if (target) target.focus();
    });
  }

  function showView(name, { focus = false, writeHash = false } = {}) {
    if (!name) name = 'registro';
    if (!state.actor && name !== 'registro') {
      name = 'registro';
      writeHash = true;
    }
    if ((name === 'tarifas' || name === 'logs') && !isAdminActor()) {
      name = state.actor ? 'entrada' : 'registro';
      writeHash = true;
    }
    currentView = name;

    views.forEach((view) => {
      view.hidden = view.dataset.view !== name;
    });

    viewLinks.forEach((link) => {
      const isActive = link.dataset.viewLink === name;
      link.classList.toggle('is-active', isActive);
      if (isActive) link.setAttribute('aria-current', 'page');
      else link.removeAttribute('aria-current');
    });

    document.title = TITLES[name];
    closeSidebar();

    if (writeHash) {
      try {
        window.history.replaceState(null, '', `#/${name}`);
      } catch (error) {
        /* file:// puede bloquear replaceState; la vista ya cambió. */
      }
    }

    if (focus) {
      window.scrollTo(0, 0);
      main.focus({ preventScroll: true });
    }

    if (!state.booting) {
      loadViewData(name);
    }
  }

  function initNavigation() {
    window.addEventListener('hashchange', () => {
      const next = viewFromHash();
      if (!next) return;
      const changed = next !== currentView;
      showView(next, { focus: changed });
    });

    document.addEventListener('click', (event) => {
      const link = event.target.closest('a[data-view-link]');
      if (!link) return;
      if (!state.actor && link.dataset.viewLink !== 'registro') {
        event.preventDefault();
        showToast('Registra el operador del turno para continuar.', 'warning');
      }
    });

    openSidebarButton.addEventListener('click', () => {
      if (body.classList.contains('sidebar-open')) closeSidebar({ restoreFocus: true });
      else openSidebar();
    });

    $('[data-sidebar-close]').addEventListener('click', () => closeSidebar({ restoreFocus: true }));

    document.addEventListener('keydown', (event) => {
      if (event.key === 'Escape' && body.classList.contains('sidebar-open')) {
        closeSidebar({ restoreFocus: true });
      }
    });

    const onViewportChange = (event) => { if (!event.matches) closeSidebar(); };
    if (typeof drawerQuery.addEventListener === 'function') drawerQuery.addEventListener('change', onViewportChange);
    else drawerQuery.addListener(onViewportChange);

    $$('.skip-link').forEach((link) => {
      link.addEventListener('click', (event) => {
        event.preventDefault();
        closeSidebar();
        main.focus();
      });
    });
  }

  function initLiveClock() {
    const timeNodes = $$('[data-current-time]');
    const longDateNodes = $$('[data-current-date]');
    const shortDateNodes = $$('[data-current-date-short]');
    if (!timeNodes.length && !longDateNodes.length && !shortDateNodes.length) return;

    const longDateFormatter = new Intl.DateTimeFormat('es-CO', { weekday: 'long', day: 'numeric', month: 'long' });
    const shortDateFormatter = new Intl.DateTimeFormat('es-CO', { weekday: 'short', day: 'numeric', month: 'short' });

    let lastTime = '';
    let lastLongDate = '';
    let lastShortDate = '';

    function prepareClockNode(node) {
      if (node.dataset.clockReady === '1') return;
      node.innerHTML = '<span data-clock="h"></span><span class="clock-sep" aria-hidden="true">:</span><span data-clock="m"></span><span data-clock="s"></span><span class="clock-ampm" data-clock="ampm"></span>';
      node.dataset.clockReady = '1';
    }

    function paintClockNode(node, date) {
      prepareClockNode(node);
      const suffix = date.getHours() >= 12 ? 'PM' : 'AM';
      const hours12 = date.getHours() % 12 || 12;
      const minutes = pad2(date.getMinutes());
      const seconds = pad2(date.getSeconds());
      const hourNode = node.querySelector('[data-clock="h"]');
      const minuteNode = node.querySelector('[data-clock="m"]');
      const secondNode = node.querySelector('[data-clock="s"]');
      const suffixNode = node.querySelector('[data-clock="ampm"]');
      if (hourNode) hourNode.textContent = String(hours12);
      if (minuteNode) minuteNode.textContent = minutes;
      if (secondNode) secondNode.textContent = seconds;
      if (suffixNode) suffixNode.textContent = suffix;
      node.setAttribute('aria-label', `${hours12}:${minutes}:${seconds} ${suffix}`);
    }

    timeNodes.forEach(prepareClockNode);

    function titleCase(value) {
      const text = String(value || '').replace(/\s+/g, ' ').trim();
      return text.charAt(0).toUpperCase() + text.slice(1);
    }

    function formatLongDate(date) {
      return titleCase(longDateFormatter.format(date).replace(/\./g, '').replace(/,/g, ''));
    }

    function formatShortDate(date) {
      return titleCase(
        shortDateFormatter.format(date)
          .replace(/\./g, '')
          .replace(/,/g, ' ')
          .replace(/\bde\b/g, '')
          .replace(/\s+/g, ' ')
          .trim()
      );
    }

    function tick() {
      const now = new Date();
      const time = formatClock(now, { seconds: true });
      const longDate = formatLongDate(now);
      const shortDate = formatShortDate(now);

      if (time !== lastTime) {
        lastTime = time;
        timeNodes.forEach((node) => paintClockNode(node, now));
      }
      if (longDate !== lastLongDate) {
        lastLongDate = longDate;
        longDateNodes.forEach((node) => { node.textContent = longDate; });
      }
      if (shortDate !== lastShortDate) {
        lastShortDate = shortDate;
        shortDateNodes.forEach((node) => { node.textContent = shortDate; });
      }
    }

    tick();
    window.setInterval(tick, 250);
  }

  function initTicketDialog() {
    const dialog = $('#receiptDialog');
    if (!dialog) return;

    document.addEventListener('click', (event) => {
      if (event.target.closest('[data-close-receipt]') || event.target === dialog) {
        if (dialog.open) dialog.close();
      }
    });

    $('#receiptPrint').addEventListener('click', async () => {
      const ticket = state.ticket;
      if (!ticket) return;
      if (!hasBackend) {
        try {
          window.print();
        } catch (error) {
          showToast('No se pudo abrir la impresión.', 'error');
        }
        return;
      }
      const button = $('#receiptPrint');
      const yaImpreso = Boolean(ticket.tiquete && ticket.tiquete.estado === 'IMPRESO');
      button.disabled = true;
      try {
        await printTicketToDefaultPrinter(ticket);
        if (ticket.tiquete && ticket.tiquete.estado === 'PENDIENTE' && state.actor) {
          const updated = await call('marcar_tiquete_impreso', {
            actor_id: state.actor.id,
            tiquete_id: ticket.tiquete.id
          });
          ticket.tiquete = updated;
          ticket.allowMark = false;
          $('#receiptMeta').textContent = `${ticket.meta} · Impreso`;
        } else if (yaImpreso && ticket.tiquete && state.actor) {
          await call('registrar_reimpresion_tiquete', {
            actor_id: state.actor.id,
            tiquete_id: ticket.tiquete.id
          });
        }
        showToast(yaImpreso ? 'Tiquete reenviado a la impresora.' : 'Tiquete enviado a la impresora y marcado como impreso.', 'ok');
      } catch (error) {
        showToast(errorMessage(error), 'error');
      } finally {
        button.disabled = false;
      }
    });

    const mistakeButton = $('#receiptMistake');
    if (mistakeButton) {
      mistakeButton.addEventListener('click', () => {
        const target = state.receiptMistake;
        if (!target) return;
        if (dialog.open) dialog.close();
        openMistakeDialog(target);
      });
    }
  }

  async function reimprimirTiqueteIngreso(ingresoId) {
    if (!state.actor) {
      showToast('Registra un operador en Registro.', 'error');
      return;
    }
    if (!ingresoId) return;
    try {
      const response = await call('obtener_tiquete_ingreso', {
        actor_id: state.actor.id,
        ingreso_id: ingresoId
      });
      openTicket(response.tiquete, {
        title: 'Tiquete de entrada',
        meta: `${displayVehicleIdentity(response.ingreso.placa, response.ingreso.codigo)} · Parqueadero ${response.ingreso.parqueadero} · ${response.ingreso.codigo}`,
        allowMark: true,
        tipo: 'INGRESO',
        datos: response.ingreso,
        mistakeTarget: null
      });
    } catch (error) {
      showToast(errorMessage(error), 'error');
    }
  }

  async function reimprimirTiqueteSalida(salidaId) {
    if (!state.actor) {
      showToast('Registra un operador en Registro.', 'error');
      return;
    }
    if (!salidaId) return;
    try {
      const response = await call('obtener_tiquete_salida', {
        actor_id: state.actor.id,
        salida_id: salidaId
      });
      if (response && response.tiquete && response.salida) {
        openTicket(response.tiquete, {
          title: 'Tiquete de salida',
          meta: `${displayVehicleIdentity(response.salida.placa, response.salida.codigo_ingreso)} · ${response.salida.codigo}`,
          allowMark: true,
          tipo: 'SALIDA',
          datos: response.salida,
          mistakeTarget: null
        });
      }
    } catch (error) {
      showToast(errorMessage(error), 'error');
    }
  }

  function openTicket(tiquete, { title, meta, allowMark = true, tipo = 'INGRESO', datos = null, mistakeTarget = null } = {}) {
    const dialog = $('#receiptDialog');
    if (!dialog) return;
    state.ticket = { tiquete, meta: meta || '', allowMark: allowMark && tiquete.estado === 'PENDIENTE' };
    state.receiptMistake = mistakeTarget;
    $('#receiptTitle').textContent = title || 'Tiquete';
    $('#receiptMeta').textContent = `${meta || ''}${tiquete.estado === 'IMPRESO' ? ' · Impreso' : ' · Pendiente de impresión'}`;
    const preview = $('#ticketText');
    const printArea = $('#printArea');
    const html = buildReceiptHtml({ tipo, datos, tiquete });
    if (html) {
      preview.classList.add('ticket-text--sheet');
      preview.innerHTML = html;
      printArea.innerHTML = html;
    } else {
      preview.classList.remove('ticket-text--sheet');
      preview.textContent = tiquete.contenido || '';
      printArea.textContent = tiquete.contenido || '';
    }
    $('#receiptPrint').hidden = !allowMark;
    const mistakeButton = $('#receiptMistake');
    if (mistakeButton) mistakeButton.hidden = !state.receiptMistake;
    if (!dialog.open) dialog.showModal();
  }

  function openReadOnlyReceipt(title, meta, text, mistakeTarget = null) {
    const dialog = $('#receiptDialog');
    if (!dialog) return;
    state.ticket = null;
    state.receiptMistake = mistakeTarget;
    $('#receiptTitle').textContent = title;
    $('#receiptMeta').textContent = meta;
    const preview = $('#ticketText');
    preview.classList.remove('ticket-text--sheet');
    preview.textContent = text;
    $('#printArea').textContent = text;
    $('#receiptPrint').hidden = true;
    const mistakeButton = $('#receiptMistake');
    if (mistakeButton) mistakeButton.hidden = !state.receiptMistake;
    if (!dialog.open) dialog.showModal();
  }

  function normalizeReasonText(value) {
    return String(value || '')
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .toLowerCase()
      .replace(/\s+/g, ' ')
      .trim();
  }

  function correctionKindFor(target, motivo) {
    if (!target || target.kind !== 'INGRESO') return null;
    const texto = normalizeReasonText(motivo);
    if (texto === 'placa equivocada') return 'PLACA';
    if (texto === 'tipo de vehiculo equivocado') return 'TIPO';
    if (texto === 'parqueadero equivocado') return 'PARQUEADERO';
    return null;
  }

  function updateMistakeMode() {
    const target = state.mistakeTarget;
    if (!target) return;
    const input = $('#mistakeReason');
    const motivo = input ? input.value : '';
    const kind = correctionKindFor(target, motivo);
    state.mistakeCorrection = kind;

    const plateBox = $('#mistakeCorrectionPlate');
    const typeBox = $('#mistakeCorrectionType');
    const parkingBox = $('#mistakeCorrectionParking');
    if (plateBox) plateBox.hidden = kind !== 'PLACA';
    if (typeBox) typeBox.hidden = kind !== 'TIPO';
    if (parkingBox) parkingBox.hidden = kind !== 'PARQUEADERO';

    const title = $('#mistakeTitle');
    const hint = $('#mistakeHint');
    const submitLabel = $('#mistakeSubmitLabel');
    const text = $('#mistakeText');
    const kindLabel = target.kind === 'INGRESO' ? 'entrada' : 'salida';

    if (kind) {
      const fieldLabel = kind === 'PLACA'
        ? 'la placa'
        : (kind === 'TIPO' ? 'el tipo de vehículo' : 'el parqueadero');
      if (title) title.textContent = 'Corregir entrada';
      if (hint) hint.textContent = 'Se corregirá el dato del ingreso y continuará en patio como estaba, sin marcarlo como equivocado.';
      if (submitLabel) submitLabel.textContent = 'Guardar corrección';
      if (text) text.textContent = `Corrige ${fieldLabel} de la entrada ${target.label || ''}. El ingreso conserva su código y hora de entrada.`;
    } else {
      if (title) title.textContent = 'Marcar como equivocado';
      if (hint) hint.textContent = 'No se borra el movimiento: queda marcado como equivocado, excluido de patio, historial y recaudo, y registrado en Logs.';
      if (submitLabel) submitLabel.textContent = 'Marcar como equivocado';
      if (text) text.textContent = `Vas a marcar como equivocada la ${kindLabel} ${target.label || ''}. No se borra: queda auditada y excluida de patio, historial y recaudo.`;
    }
  }

  function openMistakeDialog(target) {
    const dialog = $('#mistakeDialog');
    if (!dialog) return;
    if (!state.actor) {
      showToast('Registra un operador en Registro.', 'error');
      return;
    }
    state.mistakeTarget = target;
    state.mistakeCorrection = null;
    const input = $('#mistakeReason');
    if (input) {
      input.value = '';
      input.removeAttribute('aria-invalid');
    }
    const plateInput = $('#mistakeNewPlate');
    const typeSelect = $('#mistakeNewType');
    const parkingSelect = $('#mistakeNewParking');
    if (plateInput) {
      plateInput.value = target.placa || '';
      plateInput.removeAttribute('aria-invalid');
    }
    if (typeSelect) typeSelect.value = target.tipo_vehiculo || 'VEHICULO';
    if (parkingSelect) parkingSelect.value = target.parqueadero || 'A';
    const currentPlate = $('#mistakeCurrentPlate');
    const currentType = $('#mistakeCurrentType');
    const currentParking = $('#mistakeCurrentParking');
    if (currentPlate) currentPlate.textContent = target.placa
      ? displayPlate(target.placa)
      : (target.codigo || displayVehicleIdentity(null, target.codigo));
    if (currentType) currentType.textContent = tipoLabel(target.tipo_vehiculo);
    if (currentParking) currentParking.textContent = target.parqueadero ? `Parqueadero ${target.parqueadero}` : '—';
    updateMistakeMode();
    if (!dialog.open) dialog.showModal();
    if (input) input.focus();
  }

  function initMistakeDialog() {
    const dialog = $('#mistakeDialog');
    const form = $('#mistakeForm');
    if (!dialog || !form) return;

    document.addEventListener('click', (event) => {
      if (event.target.closest('[data-close-mistake]') || event.target === dialog) {
        if (dialog.open) dialog.close();
      }
    });

    const reasonInput = $('#mistakeReason');
    if (reasonInput) {
      reasonInput.addEventListener('input', updateMistakeMode);
      reasonInput.addEventListener('change', updateMistakeMode);
    }

    const plateInput = $('#mistakeNewPlate');
    if (plateInput) {
      plateInput.addEventListener('input', () => {
        const clean = normalizePlate(plateInput.value);
        if (plateInput.value !== clean) plateInput.value = clean;
        plateInput.removeAttribute('aria-invalid');
      });
    }

    form.addEventListener('submit', async (event) => {
      event.preventDefault();
      const target = state.mistakeTarget;
      if (!target) return;
      const input = $('#mistakeReason');
      const motivo = String(input ? input.value : '').trim();
      if (motivo.length < 3 || motivo.length > 200) {
        if (input) {
          input.setAttribute('aria-invalid', 'true');
          input.focus();
        }
        showToast('Indica el motivo del error (entre 3 y 200 caracteres).', 'error');
        return;
      }

      const correction = correctionKindFor(target, motivo);
      const correctionInput = {};
      if (correction === 'PLACA') {
        const nuevo = normalizePlate($('#mistakeNewPlate') ? $('#mistakeNewPlate').value : '');
        if (nuevo && nuevo.length < 5) {
          if (plateInput) {
            plateInput.setAttribute('aria-invalid', 'true');
            plateInput.focus();
          }
          showToast('Ingresa una placa válida de 5 a 8 caracteres o déjala vacía.', 'error');
          return;
        }
        if (!nuevo && !String(target.placa || '').trim()) {
          showToast('La entrada no tiene placa para quitar.', 'warning');
          if (plateInput) plateInput.focus();
          return;
        }
        if (nuevo === String(target.placa || '').toUpperCase()) {
          showToast('La placa no cambió.', 'warning');
          if (plateInput) plateInput.focus();
          return;
        }
        correctionInput.placa = nuevo;
      } else if (correction === 'TIPO') {
        const nuevo = $('#mistakeNewType') ? $('#mistakeNewType').value : '';
        if (nuevo === target.tipo_vehiculo) {
          showToast('Selecciona un tipo de vehículo diferente.', 'warning');
          return;
        }
        correctionInput.tipo_vehiculo = nuevo;
      } else if (correction === 'PARQUEADERO') {
        const nuevo = $('#mistakeNewParking') ? $('#mistakeNewParking').value : '';
        if (nuevo === target.parqueadero) {
          showToast('Selecciona un parqueadero diferente.', 'warning');
          return;
        }
        correctionInput.parqueadero = nuevo;
      }
      if (correction) correctionInput.motivo = motivo;

      const submit = $('#mistakeSubmit');
      if (submit) submit.disabled = true;
      try {
        if (correction) {
          await call('corregir_ingreso', {
            actor_id: state.actor.id,
            ingreso_id: target.id,
            input: correctionInput
          });
          dialog.close();
          state.mistakeTarget = null;
          state.mistakeCorrection = null;
          if (state.preview && state.preview.ingreso.id === target.id) clearPreview();
          showToast('Entrada corregida.', 'ok');
          if (currentView === 'patio') await loadPatio();
          if (currentView === 'salida') loadViewData('salida');
          await refreshCounts();
          if (currentView === 'logs') await loadLogs();
        } else {
          if (target.kind === 'INGRESO') {
            await call('marcar_ingreso_equivocado', {
              actor_id: state.actor.id,
              ingreso_id: target.id,
              input: { motivo }
            });
          } else {
            await call('marcar_salida_equivocada', {
              actor_id: state.actor.id,
              salida_id: target.id,
              input: { motivo }
            });
          }
          dialog.close();
          state.mistakeTarget = null;
          if (target.kind === 'INGRESO' && state.preview && state.preview.ingreso.id === target.id) {
            clearPreview();
          }
          showToast(`${target.kind === 'INGRESO' ? 'Entrada' : 'Salida'} marcada como equivocada.`, 'ok');
          if (target.kind === 'INGRESO' && currentView === 'patio') await loadPatio();
          if (target.kind === 'SALIDA' && currentView === 'historial') await loadHistory();
          await refreshCounts();
          if (currentView === 'logs') await loadLogs();
        }
      } catch (error) {
        showToast(errorMessage(error), 'error');
      } finally {
        if (submit) submit.disabled = false;
      }
    });
  }

  /* ========================================================================
     Actores (registro de operador)
     ======================================================================== */

  function updateActorInfo() {
    const hint = $('#actorHint');
    const infoText = state.actor
      ? `${actorName(state.actor)} · ${perfilLabel(state.actor.perfil)} · ${actorDocLabel(state.actor)}`
      : '';

    if (hint) {
      hint.textContent = state.actor
        ? `Operador activo en la sesión: ${actorName(state.actor)}.`
        : 'El operador queda activo en esta sesión y asociado a las entradas y salidas que registres.';
    }

    const entryInfo = $('#entryActorInfo');
    if (entryInfo) {
      entryInfo.textContent = infoText;
      entryInfo.hidden = !state.actor;
    }
    const exitInfo = $('#exitActorInfo');
    if (exitInfo) {
      exitInfo.textContent = infoText;
      exitInfo.hidden = !state.actor;
    }
  }

  function updateAdminNav() {
    const admin = isAdminActor();
    const locked = !state.actor;
    $$('a[href="#/tarifas"], a[href="#/logs"]').forEach((link) => {
      link.hidden = !admin;
    });
    $$('.side-link[data-view-link]').forEach((link) => {
      if (link.dataset.viewLink === 'registro') return;
      link.classList.toggle('is-locked', locked);
      if (locked) link.setAttribute('aria-disabled', 'true');
      else link.removeAttribute('aria-disabled');
    });
  }

  function renderOperatorCard() {
    const cardName = $('#operatorCardName');
    const cardDoc = $('#operatorCardDoc');
    if (!cardName || !cardDoc) return;

    const nameInput = $('#operatorFullName');
    const docTypeSelect = $('#operatorDocType');
    const docNumberInput = $('#operatorDocNumber');

    const draftName = nameInput ? nameInput.value.replace(/\s+/g, ' ').trim() : '';
    const draftType = docTypeSelect ? docTypeSelect.value : '';
    const draftNumber = docNumberInput ? docNumberInput.value.trim().replace(/\s+/g, '').toUpperCase() : '';
    const hasDraft = Boolean(draftName || draftNumber);

    if (hasDraft) {
      cardName.textContent = draftName || 'Nombre del operador';
      cardName.classList.toggle('is-placeholder', !draftName);
      const tipoTexto = draftType ? tipoDocumentoLabel(draftType) : 'Tipo de documento';
      cardDoc.textContent = `${tipoTexto} · ${draftNumber ? fmtDoc(draftNumber) : 'Número de documento'}`;
      cardDoc.classList.toggle('is-placeholder', !draftNumber);
      return;
    }

    if (state.actor) {
      cardName.textContent = actorName(state.actor);
      cardName.classList.remove('is-placeholder');
      cardDoc.textContent = actorDocLabel(state.actor);
      cardDoc.classList.remove('is-placeholder');
      return;
    }

    cardName.textContent = 'Pendiente de registro';
    cardName.classList.add('is-placeholder');
    cardDoc.textContent = '—';
    cardDoc.classList.add('is-placeholder');
  }

  function initRegistroPreview() {
    const nameInput = $('#operatorFullName');
    const docTypeSelect = $('#operatorDocType');
    const docNumberInput = $('#operatorDocNumber');

    [nameInput, docTypeSelect, docNumberInput].forEach((input) => {
      if (!input) return;
      input.addEventListener('input', renderOperatorCard);
      input.addEventListener('change', renderOperatorCard);
    });
    renderOperatorCard();
  }

  function initAdminShortcut() {
    const dates = $$('[data-current-date]');
    const dialog = $('#adminDialog');
    const form = $('#adminForm');
    const passwordInput = $('#adminPassword');
    const errorNode = $('#adminPasswordError');
    const ADMIN_PASSWORD = 'yair12345';
    let clicks = 0;
    let timer = null;

    async function activateAdmin() {
      if (!state.actor) {
        showToast('Registra el operador del turno primero.', 'error');
        return;
      }
      const admin = state.actores.find((item) => item.perfil === 'ADMINISTRADOR');
      if (!admin) {
        showToast('No hay un administrador activo.', 'error');
        return;
      }
      await setActor(admin);
      if (currentView === 'historial') loadHistory();
      if (currentView === 'tarifas') loadRates();
      if (currentView === 'logs') loadLogs();
      showToast('Modo administrador activado.', 'ok');
    }

    function closeAdminDialog() {
      if (dialog && dialog.open) dialog.close();
    }

    function openAdminDialog() {
      if (!dialog) return;
      if (errorNode) errorNode.textContent = '';
      if (passwordInput) {
        passwordInput.value = '';
        passwordInput.removeAttribute('aria-invalid');
      }
      if (!dialog.open) dialog.showModal();
      window.setTimeout(() => { if (passwordInput) passwordInput.focus(); }, 0);
    }

    if (dialog) {
      document.addEventListener('click', (event) => {
        if (event.target.closest('[data-close-admin]') || event.target === dialog) {
          closeAdminDialog();
        }
      });
      dialog.addEventListener('close', () => {
        if (passwordInput) passwordInput.value = '';
        if (errorNode) errorNode.textContent = '';
      });
    }

    if (passwordInput) {
      passwordInput.addEventListener('input', () => {
        if (errorNode) errorNode.textContent = '';
        passwordInput.removeAttribute('aria-invalid');
      });
    }

    if (form) {
      form.addEventListener('submit', async (event) => {
        event.preventDefault();
        const value = passwordInput ? passwordInput.value : '';
        if (value !== ADMIN_PASSWORD) {
          if (errorNode) errorNode.textContent = 'Contraseña incorrecta.';
          if (passwordInput) {
            passwordInput.setAttribute('aria-invalid', 'true');
            passwordInput.value = '';
            passwordInput.focus();
          }
          return;
        }
        closeAdminDialog();
        await activateAdmin();
      });
    }

    dates.forEach((node) => {
      node.addEventListener('click', () => {
        clicks += 1;
        window.clearTimeout(timer);
        if (clicks >= 5) {
          clicks = 0;
          openAdminDialog();
          return;
        }
        timer = window.setTimeout(() => { clicks = 0; }, 1600);
      });
    });
  }

  function applyActorToUI() {
    const actor = state.actor;
    const sidebarActor = $('#sidebarActor');

    updateAdminNav();
    renderOperatorCard();

    if (!actor) {
      if (sidebarActor) sidebarActor.textContent = 'Turno sin iniciar';
      updateActorInfo();
      return;
    }

    if (sidebarActor) sidebarActor.textContent = actorName(actor);
    updateActorInfo();
  }

  async function setActor(actor) {
    state.actor = actor || null;
    applyActorToUI();
    if ((currentView === 'tarifas' || currentView === 'logs') && !isAdminActor()) {
      showView(state.actor ? 'entrada' : 'registro', { writeHash: true });
    }

    state.catalogo = null;
    state.parametros = [];
    state.pendingExit = null;
    clearPreview();

    if (!state.actor) {
      renderRatesSummary();
      updateEntryRates();
      return;
    }

    try {
      state.catalogo = await call('obtener_catalogo', { actor_id: state.actor.id });
    } catch (error) {
      showToast(errorMessage(error), 'error');
    }

    try {
      state.parametros = await call('listar_parametros', { actor_id: state.actor.id });
    } catch (error) {
      state.parametros = [];
    }

    try {
      const configuracion = await call('obtener_configuracion', { actor_id: state.actor.id });
      state.qrTexto = (configuracion && configuracion.qr_texto) || QR_TEXTO_POR_DEFECTO;
    } catch (error) {
      state.qrTexto = QR_TEXTO_POR_DEFECTO;
    }

    renderRatesSummary();
    updateEntryRates();
    if (currentView === 'tarifas' && !state.booting) loadRates();
    if (currentView === 'logs' && !state.booting) loadLogs();
  }

  async function loadTiposDocumento() {
    const select = $('#operatorDocType');
    let opciones = TIPOS_DOCUMENTO_FALLBACK;
    if (hasBackend) {
      try {
        const data = await call('listar_tipos_documento');
        if (Array.isArray(data) && data.length) opciones = data;
      } catch (error) {
        /* usa la lista local si el comando no responde */
      }
    }
    state.tiposDocumento = opciones;
    if (select) {
      select.innerHTML = opciones.map((item) => (
        `<option value="${escapeHtml(item.valor)}">${escapeHtml(item.etiqueta)}</option>`
      )).join('');
    }
  }

  async function loadActores() {
    await loadTiposDocumento();
    renderRegistroPreviewSafe();

    if (!hasBackend) {
      const hint = $('#actorHint');
      if (hint) hint.textContent = 'Modo navegador: la interfaz está disponible, pero el registro requiere el ejecutable de escritorio.';
      applyActorToUI();
      return;
    }

    try {
      state.actores = await call('listar_actores_disponibles');
    } catch (error) {
      state.actores = [];
      showToast(errorMessage(error), 'error');
    }

    // Siempre se exige registrar al operador del turno antes de operar.
    await setActor(null);
  }

  function renderRegistroPreviewSafe() {
    if (typeof renderOperatorCard === 'function') renderOperatorCard();
  }

  function initActorForm() {
    const form = $('#registroForm');
    const tipoSelect = $('#operatorDocType');
    const numberInput = $('#operatorDocNumber');
    const nameInput = $('#operatorFullName');

    if (!form) return;

    function invalidate(input, invalid) {
      if (input) input.setAttribute('aria-invalid', invalid ? 'true' : 'false');
    }

    [tipoSelect, numberInput, nameInput].forEach((input) => {
      if (!input) return;
      input.addEventListener('input', () => invalidate(input, false));
      input.addEventListener('change', () => invalidate(input, false));
    });

    form.addEventListener('submit', async (event) => {
      event.preventDefault();
      if (!hasBackend) {
        showToast('El backend solo está disponible en la aplicación de escritorio.', 'error');
        return;
      }
      const tipo = tipoSelect ? tipoSelect.value : '';
      const numero = String(numberInput ? numberInput.value : '').trim().replace(/\s+/g, '').toUpperCase();
      const nombre = String(nameInput ? nameInput.value : '').trim().replace(/\s+/g, ' ');

      if (!tipo) {
        invalidate(tipoSelect, true);
        showToast('Selecciona el tipo de identificación.', 'error');
        if (tipoSelect) tipoSelect.focus();
        return;
      }
      const numerico = ['CC', 'TI', 'NIT'].includes(tipo);
      const numeroValido = numerico
        ? /^\d{1,20}$/.test(numero)
        : /^[A-Z0-9-]{1,30}$/.test(numero);
      if (!numero || !numeroValido) {
        invalidate(numberInput, true);
        showToast(
          numerico
            ? 'Para este tipo de documento el número solo admite dígitos (máximo 20).'
            : 'El número de documento debe tener entre 1 y 30 caracteres alfanuméricos.',
          'error'
        );
        if (numberInput) numberInput.focus();
        return;
      }
      if (nombre.length < 2 || nombre.length > 120) {
        invalidate(nameInput, true);
        showToast('Ingresa el nombre completo del operador.', 'error');
        if (nameInput) nameInput.focus();
        return;
      }

      async function findExistingOperador() {
        const match = (list) => list.find((item) => (
          item.perfil !== 'ADMINISTRADOR'
          && String(item.tipo_documento || '').toUpperCase() === tipo
          && String(item.cedula || '').toUpperCase() === numero
        )) || null;
        let existing = match(state.actores);
        if (existing) return existing;
        try {
          state.actores = await call('listar_actores_disponibles');
          existing = match(state.actores);
        } catch (error) {
          /* sin recarga */
        }
        return existing;
      }

      const button = $('#registerOperatorBtn');
      if (button) button.disabled = true;
      try {
        const creado = await call('registrar_operador', {
          input: {
            tipo_documento: tipo,
            numero_documento: numero,
            nombre_completo: nombre
          }
        });
        state.actores = state.actores.filter((item) => item.id !== creado.id).concat(creado);
        await setActor(creado);
        form.reset();
        [tipoSelect, numberInput, nameInput].forEach((input) => invalidate(input, false));
        renderOperatorCard();
        showToast(`Operador registrado: ${actorName(creado)}`, 'ok');
      } catch (error) {
        if (error && error.codigo === 'DOCUMENTO_DUPLICADO') {
          const existente = await findExistingOperador();
          if (existente) {
            await setActor(existente);
            form.reset();
            [tipoSelect, numberInput, nameInput].forEach((input) => invalidate(input, false));
            renderOperatorCard();
            showToast(`El operador ya estaba registrado. Se activó ${actorName(existente)}.`, 'ok');
            return;
          }
        }
        if (error && error.campo === 'numero_documento' && numberInput) {
          invalidate(numberInput, true);
          numberInput.focus();
        } else if (error && error.campo === 'nombre_completo' && nameInput) {
          invalidate(nameInput, true);
          nameInput.focus();
        } else if (error && error.campo === 'tipo_documento' && tipoSelect) {
          invalidate(tipoSelect, true);
          tipoSelect.focus();
        }
        showToast(errorMessage(error), 'error');
      } finally {
        if (button) button.disabled = false;
      }
    });
  }

  /* ========================================================================
     Tarifas / parámetros
     ======================================================================== */

  function parametroFor(parqueadero, tipo) {
    return state.parametros.find((item) => item.parqueadero === parqueadero && item.tipo_vehiculo === tipo) || null;
  }

  function rateText(parametro) {
    if (!parametro) return 'Tarifa vigente';
    if (parametro.modalidad === 'TARIFA_UNICA') {
      return `${fmtPesos(parametro.valor)} única · ${fmtPesos(parametro.valor * 2)} +12 h`;
    }
    return `${fmtPesos(parametro.valor)}/h`;
  }

  function updateEntryRates() {
    const parqueadero = state.entryParqueadero || 'A';
    $$('[data-rate-tipo]').forEach((node) => {
      const tipo = node.dataset.rateTipo;
      const parametro = parametroFor(parqueadero, tipo);
      if (parametro) {
        node.textContent = rateText(parametro);
      } else if (state.actor && state.actor.perfil === 'ADMINISTRADOR') {
        node.textContent = 'Sin tarifa';
      } else {
        node.textContent = 'Tarifa vigente';
      }
    });

    $$('[data-rate-park]').forEach((node) => {
      const park = node.dataset.ratePark;
      const vehiculo = parametroFor(park, 'VEHICULO');
      const moto = parametroFor(park, 'MOTO');
      if (vehiculo || moto) {
        const partes = [];
        if (vehiculo) partes.push(`Vehículo ${rateText(vehiculo)}`);
        if (moto) partes.push(`Moto ${rateText(moto)}`);
        node.textContent = partes.join(' · ');
      } else {
        node.textContent = 'Tarifa según vehículo';
      }
    });
  }

  function renderRatesSummary() {
    const container = $('#salidaRates');
    if (!container) return;
    if (!state.parametros.length) {
      container.innerHTML = `
        <div class="rate-mini__row">
          <span><svg class="ico" aria-hidden="true"><use href="#i-car"></use></svg>Vehículo</span>
          <strong>Tarifa vigente</strong>
        </div>
        <div class="rate-mini__row">
          <span><svg class="ico" aria-hidden="true"><use href="#i-motorcycle"></use></svg>Moto</span>
          <strong>Tarifa vigente</strong>
        </div>`;
      return;
    }

    const orden = { VEHICULO: 0, MOTO: 1 };
    const rows = state.parametros.slice().sort((a, b) => (
      String(a.parqueadero).localeCompare(String(b.parqueadero))
      || (orden[a.tipo_vehiculo] ?? 9) - (orden[b.tipo_vehiculo] ?? 9)
    ));
    container.innerHTML = rows.map((item) => `
      <div class="rate-mini__row">
        <span>
          <svg class="ico" aria-hidden="true"><use href="${tipoIcon(item.tipo_vehiculo)}"></use></svg>
          ${escapeHtml(item.parqueadero)} · ${escapeHtml(tipoLabel(item.tipo_vehiculo))}
        </span>
        <strong>${escapeHtml(rateText(item))}</strong>
      </div>`).join('');
  }

  function renderRatesForm(parametros) {
    const grid = $('#ratesGrid');
    if (!grid) return;
    if (!parametros.length) {
      grid.innerHTML = '<p class="field__hint">No hay parámetros de tarifa registrados.</p>';
      return;
    }

    grid.innerHTML = parametros.map((item) => {
      const idValue = `rate_${item.parqueadero}_${item.tipo_vehiculo}`;
      const idModalidad = `mod_${item.parqueadero}_${item.tipo_vehiculo}`;
      const label = `Parqueadero ${item.parqueadero} · ${tipoLabel(item.tipo_vehiculo)}`;
      return `
        <div class="rate-field" data-parqueadero="${escapeHtml(item.parqueadero)}" data-tipo="${escapeHtml(item.tipo_vehiculo)}" data-original-modalidad="${escapeHtml(item.modalidad)}" data-original-valor="${escapeHtml(item.valor)}">
          <label class="rate-field__type" for="${idValue}">
            <svg class="ico" aria-hidden="true"><use href="${tipoIcon(item.tipo_vehiculo)}"></use></svg>
            ${escapeHtml(label)}
          </label>
          <div class="money-input">
            <span class="money-input__prefix" aria-hidden="true">$</span>
            <input id="${idValue}" type="number" inputmode="numeric" min="1" max="1000000" step="100" value="${escapeHtml(item.valor)}" aria-label="Valor de tarifa para ${escapeHtml(label)}">
            <span class="money-input__suffix" aria-hidden="true">COP</span>
          </div>
          <div class="field">
            <label class="field__hint" for="${idModalidad}">Modalidad</label>
            <div class="select-wrap">
              <select id="${idModalidad}">
                <option value="HORA_FRACCION" ${item.modalidad === 'HORA_FRACCION' ? 'selected' : ''}>Hora o fracción</option>
                <option value="TARIFA_UNICA" ${item.modalidad === 'TARIFA_UNICA' ? 'selected' : ''}>Tarifa única</option>
              </select>
              <svg class="ico" aria-hidden="true"><use href="#i-caret-down"></use></svg>
            </div>
          </div>
        </div>`;
    }).join('');
  }

  async function loadRates() {
    const grid = $('#ratesGrid');
    const notice = $('#ratesNotice');
    const save = $('#saveRates');
    if (!grid) return;

    const qrField = $('#qrConfigField');
    const qrInput = $('#qrTexto');

    if (!state.actor) {
      grid.innerHTML = '<p class="field__hint">Selecciona un operador en Registro.</p>';
      if (qrField) qrField.hidden = true;
      if (save) save.disabled = true;
      return;
    }

    if (state.actor.perfil !== 'ADMINISTRADOR') {
      grid.innerHTML = '<p class="field__hint">Las tarifas solo las puede consultar y modificar un administrador.</p>';
      if (notice) notice.textContent = `El operador ${actorName(state.actor)} no tiene permisos para modificar parámetros.`;
      if (qrField) qrField.hidden = true;
      if (save) save.disabled = true;
      return;
    }

    try {
      state.parametros = await call('listar_parametros', { actor_id: state.actor.id });
    } catch (error) {
      grid.innerHTML = `<p class="field__hint">${escapeHtml(errorMessage(error))}</p>`;
      return;
    }

    try {
      const configuracion = await call('obtener_configuracion', { actor_id: state.actor.id });
      state.qrTexto = (configuracion && configuracion.qr_texto) || QR_TEXTO_POR_DEFECTO;
    } catch (error) {
      state.qrTexto = state.qrTexto || QR_TEXTO_POR_DEFECTO;
    }

    if (qrField) qrField.hidden = false;
    if (qrInput) {
      qrInput.value = state.qrTexto;
      qrInput.removeAttribute('aria-invalid');
    }
    if (notice) notice.textContent = 'Los cambios quedan registrados en el log de auditoría y aplican a los cobros confirmados desde ese momento.';
    if (save) save.disabled = false;
    renderRatesForm(state.parametros);
    renderRatesSummary();
    updateEntryRates();
  }

  function initRatesForm() {
    const form = $('#ratesForm');
    if (!form) return;
    form.addEventListener('submit', async (event) => {
      event.preventDefault();
      if (!state.actor || state.actor.perfil !== 'ADMINISTRADOR') {
        showToast('Solo un administrador puede guardar tarifas.', 'error');
        return;
      }
      const fields = $$('.rate-field', $('#ratesGrid'));
      const updates = [];
      for (const field of fields) {
        const parqueadero = field.dataset.parqueadero;
        const tipo = field.dataset.tipo;
        const valor = Number(field.querySelector('input[type="number"]').value);
        const modalidad = field.querySelector('select').value;
        if (!Number.isInteger(valor) || valor <= 0) {
          showToast(`Valor inválido para ${parqueadero} · ${tipoLabel(tipo)}.`, 'error');
          return;
        }
        const changed = modalidad !== field.dataset.originalModalidad || String(valor) !== field.dataset.originalValor;
        if (changed) updates.push({ parqueadero, tipo_vehiculo: tipo, modalidad, valor });
      }
      const qrInput = $('#qrTexto');
      const originalQr = String(state.qrTexto || QR_TEXTO_POR_DEFECTO).trim();
      const nuevoQr = qrInput ? qrInput.value.trim() : originalQr;
      const qrChanged = nuevoQr !== originalQr;
      if (qrChanged && (!nuevoQr || nuevoQr.length > 2000)) {
        if (qrInput) {
          qrInput.setAttribute('aria-invalid', 'true');
          qrInput.focus();
        }
        showToast('El texto del QR debe tener entre 1 y 2000 caracteres.', 'error');
        return;
      }
      if (!updates.length && !qrChanged) {
        showToast('No hay cambios en las tarifas.');
        return;
      }
      const save = $('#saveRates');
      if (save) save.disabled = true;
      try {
        for (const input of updates) {
          await call('actualizar_parametro', { actor_id: state.actor.id, input });
        }
        if (qrChanged) {
          const configuracion = await call('actualizar_qr_texto', {
            actor_id: state.actor.id,
            input: { qr_texto: nuevoQr }
          });
          state.qrTexto = (configuracion && configuracion.qr_texto) || nuevoQr;
        }
        showToast('Cambios guardados.', 'ok');
        await loadRates();
      } catch (error) {
        showToast(errorMessage(error), 'error');
      } finally {
        if (save) save.disabled = false;
      }
    });
  }

  /* ========================================================================
     Entrada
     ======================================================================== */

  function setupOptionGroup(grid, onSelect) {
    if (!grid) return;
    const buttons = $$('.type-option', grid);

    function select(button) {
      buttons.forEach((item) => {
        const active = item === button;
        item.classList.toggle('is-selected', active);
        item.setAttribute('aria-checked', active ? 'true' : 'false');
        item.tabIndex = active ? 0 : -1;
      });
      onSelect(button);
    }

    buttons.forEach((button) => {
      button.addEventListener('click', () => select(button));
      button.addEventListener('keydown', (event) => {
        if (event.key === ' ' || event.key === 'Enter') {
          event.preventDefault();
          select(button);
        } else if (['ArrowRight', 'ArrowDown', 'ArrowLeft', 'ArrowUp'].includes(event.key)) {
          event.preventDefault();
          const index = buttons.indexOf(button);
          const delta = event.key === 'ArrowRight' || event.key === 'ArrowDown' ? 1 : buttons.length - 1;
          const next = buttons[(index + delta) % buttons.length];
          select(next);
          next.focus();
        }
      });
    });
  }

  function initTypeOptions() {
    setupOptionGroup($('#entryParkingGrid'), (button) => {
      state.entryParqueadero = button.dataset.parqueadero || 'A';
      updateEntryRates();
    });

    setupOptionGroup($('#entryTypeGrid'), (button) => {
      state.entryTipo = button.dataset.tipo || 'VEHICULO';
      updateEntryRates();
    });
  }

  function initEntryPlateCheck() {
    const plateInput = $('#entryPlate');
    const confirmInput = $('#entryPlateConfirm');
    const hint = $('#entryPlateConfirmHint');
    const submitButton = $('#entrySubmit');
    if (!plateInput || !confirmInput || !hint || !submitButton) return;

    function syncInput(input) {
      const clean = normalizePlate(input.value);
      if (input.value !== clean) input.value = clean;
      return clean;
    }

    function syncPlateCheck() {
      const plate = syncInput(plateInput);
      const confirm = syncInput(confirmInput);
      let uiState = 'neutral';
      let message = 'Vuelve a escribir la placa.';

      if (confirm) {
        if (!plate && !confirm) {
          uiState = 'neutral';
          message = 'Escribe la placa dos veces.';
        } else if (confirm !== plate) {
          uiState = 'error';
          message = 'Las placas no coinciden.';
        } else if (plate.length < 5) {
          message = 'La placa debe tener entre 5 y 8 caracteres.';
        } else {
          uiState = 'ok';
          message = 'Las placas coinciden.';
        }
      }

      hint.textContent = message;
      hint.classList.toggle('is-ok', uiState === 'ok');
      hint.classList.toggle('is-error', uiState === 'error');
      if (uiState === 'error') confirmInput.setAttribute('aria-invalid', 'true');
      else confirmInput.removeAttribute('aria-invalid');
      submitButton.disabled = uiState !== 'ok';
    }

    [plateInput, confirmInput].forEach((input) => {
      input.addEventListener('input', syncPlateCheck);
      input.addEventListener('change', syncPlateCheck);
      input.addEventListener('blur', syncPlateCheck);
    });
    syncPlateCheck();
  }

  const ENTRY_IMPORT_HEADERS = ['ID o código', 'Tipo de vehiculo', 'Placa', 'Parque', 'Hora de entrada'];

  function normalizeImportText(value) {
    return String(value == null ? '' : value)
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .toLowerCase()
      .trim()
      .replace(/\s+/g, ' ');
  }

  function parseImportTime(hourText, minuteText, secondText, ampmText) {
    let hours = Number(hourText);
    const minutes = Number(minuteText);
    const seconds = Number(secondText || 0);
    if (!Number.isInteger(hours) || !Number.isInteger(minutes) || !Number.isInteger(seconds)) return null;
    if (minutes < 0 || minutes > 59 || seconds < 0 || seconds > 59) return null;
    if (ampmText) {
      if (hours < 1 || hours > 12) return null;
      const isPm = /^p/i.test(ampmText.trim());
      if (hours === 12) hours = 0;
      if (isPm) hours += 12;
    }
    if (hours < 0 || hours > 23) return null;
    return { hours, minutes, seconds };
  }

  function parseImportDateTime(value) {
    const now = new Date();
    const today = () => new Date(now.getFullYear(), now.getMonth(), now.getDate(), 0, 0, 0, 0);

    if (value instanceof Date && !Number.isNaN(value.getTime())) {
      const time = { hours: value.getHours(), minutes: value.getMinutes(), seconds: value.getSeconds() };
      if (value.getFullYear() < 1902) {
        return new Date(now.getFullYear(), now.getMonth(), now.getDate(), time.hours, time.minutes, time.seconds);
      }
      return new Date(value.getFullYear(), value.getMonth(), value.getDate(), time.hours, time.minutes, time.seconds);
    }

    if (typeof value === 'number' && Number.isFinite(value)) {
      const daySerial = Math.floor(value);
      let seconds = Math.round((value - daySerial) * 86400);
      let extraDay = 0;
      if (seconds >= 86400) {
        seconds = 0;
        extraDay = 1;
      }
      const hours = Math.floor(seconds / 3600);
      const minutes = Math.floor((seconds % 3600) / 60);
      const secs = seconds % 60;
      if (daySerial <= 0) {
        return new Date(now.getFullYear(), now.getMonth(), now.getDate(), hours, minutes, secs);
      }
      const epoch = new Date(Date.UTC(1899, 11, 30) + (daySerial + extraDay) * 86400000);
      return new Date(epoch.getUTCFullYear(), epoch.getUTCMonth(), epoch.getUTCDate(), hours, minutes, secs);
    }

    if (typeof value !== 'string') return null;
    const text = value.trim();
    if (!text) return null;

    let match = /^(\d{1,2}):(\d{2})(?::(\d{2}))?\s*(a\.?\s*m\.?|p\.?\s*m\.?)?$/i.exec(text);
    if (match) {
      const time = parseImportTime(match[1], match[2], match[3], match[4]);
      if (!time) return null;
      return new Date(now.getFullYear(), now.getMonth(), now.getDate(), time.hours, time.minutes, time.seconds);
    }

    match = /^(\d{1,2})\/(\d{1,2})\/(\d{2,4})[:\s](\d{1,2}):(\d{2})(?::(\d{2}))?\s*(a\.?\s*m\.?|p\.?\s*m\.?)?$/i.exec(text);
    if (match) {
      const day = Number(match[1]);
      const month = Number(match[2]);
      let year = Number(match[3]);
      if (year < 100) year += 2000;
      const time = parseImportTime(match[4], match[5], match[6], match[7]);
      if (!time || month < 1 || month > 12 || day < 1 || day > 31) return null;
      const date = new Date(year, month - 1, day, time.hours, time.minutes, time.seconds);
      if (date.getFullYear() !== year || date.getMonth() !== month - 1 || date.getDate() !== day) return null;
      return date;
    }

    match = /^(\d{4})-(\d{1,2})-(\d{1,2})[ T](\d{1,2}):(\d{2})(?::(\d{2}))?$/.exec(text);
    if (match) {
      const year = Number(match[1]);
      const month = Number(match[2]);
      const day = Number(match[3]);
      const time = parseImportTime(match[4], match[5], match[6], '');
      if (!time || month < 1 || month > 12 || day < 1 || day > 31) return null;
      const date = new Date(year, month - 1, day, time.hours, time.minutes, time.seconds);
      if (date.getFullYear() !== year || date.getMonth() !== month - 1 || date.getDate() !== day) return null;
      return date;
    }

    return null;
  }

  function toBackendDateTime(date) {
    return `${date.getFullYear()}-${pad2(date.getMonth() + 1)}-${pad2(date.getDate())} ${pad2(date.getHours())}:${pad2(date.getMinutes())}:${pad2(date.getSeconds())}`;
  }

  function normalizeImportVehicleType(value) {
    const text = normalizeImportText(value).replace(/[^a-z]/g, '');
    if (['vehiculo', 'carro', 'auto', 'automovil', 'camioneta'].includes(text)) return 'VEHICULO';
    if (['moto', 'motocicleta'].includes(text)) return 'MOTO';
    return '';
  }

  function normalizeImportPlate(value) {
    return String(value == null ? '' : value)
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .toUpperCase()
      .replace(/[^A-Z0-9]/g, '')
      .slice(0, 8);
  }

  function normalizeImportCode(value) {
    if (typeof value === 'number' && Number.isFinite(value)) {
      return Number.isInteger(value) ? String(value) : String(value);
    }
    return String(value == null ? '' : value)
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .trim()
      .toUpperCase();
  }

  function isValidImportCode(codigo) {
    return /^[A-Z0-9_-]{1,30}$/.test(codigo) && !codigo.startsWith('SAL-');
  }

  function normalizeExitIdentifier(value) {
    return String(value || '')
      .toUpperCase()
      .replace(/[^A-Z0-9_-]/g, '')
      .slice(0, 30);
  }

  function normalizeImportPark(value) {
    const text = String(value == null ? '' : value)
      .trim()
      .toUpperCase()
      .replace(/^(PARQUEADERO|PARQUE)\s*/, '');
    return text === 'A' || text === 'B' ? text : '';
  }

  function parseEntryImportRows(rows, { placasRegistradas = new Set(), codigosRegistrados = new Set() } = {}) {
    const errors = [];
    const entries = [];
    const skipped = [];
    const seenPlates = new Set();
    const seenCodes = new Set();
    if (!Array.isArray(rows) || !rows.length) {
      return { entries, errors: ['El archivo está vacío.'], skipped };
    }
    const header = (rows[0] || []).map(normalizeImportText);
    const findColumn = (names) => header.findIndex((item) => names.includes(item));
    const colCodigo = findColumn(['id o codigo', 'id', 'codigo', 'codigo ingreso']);
    const colTipo = findColumn(['tipo de vehiculo', 'tipo vehiculo', 'tipo']);
    const colPlaca = findColumn(['placa']);
    const colParque = findColumn(['parque', 'parqueadero']);
    const colHora = findColumn(['hora de entrada', 'hora entrada', 'hora']);

    if (colCodigo !== 0) {
      errors.push('La primera columna debe ser ID o código.');
      return { entries, errors, skipped };
    }
    if (colTipo < 0 || colParque < 0 || colHora < 0) {
      errors.push('El archivo debe tener las columnas: ID o código (primera), Tipo de vehiculo, Parque y Hora de entrada. La Placa es opcional.');
      return { entries, errors, skipped };
    }

    for (let index = 1; index < rows.length; index += 1) {
      const row = rows[index] || [];
      if (!row.some((cell) => cell !== '' && cell != null)) continue;
      const rowNumber = index + 1;
      const codigo = normalizeImportCode(row[colCodigo]);
      const placa = colPlaca >= 0 ? normalizeImportPlate(row[colPlaca]) : '';
      const codigoRef = codigo || '(vacío)';
      const prefix = `Fila ${rowNumber} - ID ${codigoRef}${placa ? ` - Placa ${placa}` : ''}`;

      const tipo = normalizeImportVehicleType(row[colTipo]);
      if (!tipo) {
        errors.push(`${prefix}: tipo de vehículo inválido (usa VEHICULO o MOTO).`);
      }

      let codigoValido = codigo.length > 0 && isValidImportCode(codigo);
      if (!codigo.length) {
        errors.push(`${prefix}: el ID o código es obligatorio.`);
      } else if (!codigoValido) {
        errors.push(`${prefix}: el ID o código no es válido (1 a 30 caracteres A-Z, 0-9, - o _, sin prefijo SAL-).`);
      } else if (seenCodes.has(codigo)) {
        codigoValido = false;
        skipped.push(`${prefix}: ID repetido en el archivo (duplicado, no se importa).`);
      } else if (codigosRegistrados.has(codigo)) {
        codigoValido = false;
        skipped.push(`${prefix}: el ID ya está registrado (duplicado, no se importa).`);
      } else {
        seenCodes.add(codigo);
      }

      let placaValida = true;
      if (placa) {
        if (placa.length < 5 || placa.length > 8) {
          placaValida = false;
          errors.push(`${prefix}: la placa no es válida.`);
        } else if (seenPlates.has(placa)) {
          placaValida = false;
          skipped.push(`${prefix}: placa repetida en el archivo (duplicado, no se importa).`);
        } else if (placasRegistradas.has(placa)) {
          placaValida = false;
          skipped.push(`${prefix}: la placa ya está registrada (duplicado, no se importa).`);
        } else {
          seenPlates.add(placa);
        }
      }

      const parqueadero = normalizeImportPark(row[colParque]);
      if (!parqueadero) {
        errors.push(`${prefix}: parque inválido (usa A o B).`);
      }

      const ingreso = parseImportDateTime(row[colHora]);
      let ingresoFuturo = false;
      if (!ingreso) {
        errors.push(`${prefix}: hora de entrada inválida (usa DD/MM/YYYY:HH:MM:SS).`);
      } else if (ingreso.getTime() > Date.now() + 1000) {
        ingresoFuturo = true;
        errors.push(`${prefix}: la hora de entrada no puede ser futura.`);
      }

      if (tipo && codigoValido && placaValida && parqueadero && ingreso && !ingresoFuturo) {
        entries.push({
          rowNumber,
          codigo,
          placa: placa || null,
          tipo_vehiculo: tipo,
          parqueadero,
          ingreso_en: toBackendDateTime(ingreso)
        });
      }
    }

    if (!entries.length && !errors.length && !skipped.length) {
      errors.push('El archivo no tiene filas para importar.');
    }
    return { entries, errors, skipped };
  }

  function setEntryImportStatus(message, kind = '') {
    const node = $('#entryImportStatus');
    if (!node) return;
    node.textContent = message || '';
    node.hidden = !message;
    node.classList.toggle('is-error', kind === 'error');
    node.classList.toggle('is-ok', kind === 'ok');
  }

  async function downloadEntryTemplate() {
    const XLSX = window.XLSX;
    if (!XLSX) {
      showToast('No se pudo cargar el generador de Excel.', 'error');
      return;
    }
    const button = $('#downloadTemplate');
    if (button) button.disabled = true;
    try {
      const workbook = XLSX.utils.book_new();
      const data = XLSX.utils.aoa_to_sheet([
        ENTRY_IMPORT_HEADERS,
        ['ID-001', 'VEHICULO', 'ABC123', 'A', '30/12/2026:06:15:00'],
        ['ID-002', 'MOTO', '', 'B', '30/12/2026:07:30:00'],
        ['ID-003', 'VEHICULO', 'QWE456', 'A', '30/12/2026:08:45:00']
      ]);
      data['!cols'] = [{ wch: 18 }, { wch: 20 }, { wch: 14 }, { wch: 10 }, { wch: 22 }];
      XLSX.utils.book_append_sheet(workbook, data, 'Datos');

      const help = XLSX.utils.aoa_to_sheet([
        ['Instrucciones'],
        ['1. Escribe una fila por vehículo en la hoja Datos.'],
        ['2. ID o código (primera columna): obligatorio y único en todo el sistema.'],
        ['3. Formato del ID: 1 a 30 caracteres A-Z, 0-9, guion o guion bajo; no empezar por SAL-. Usa formato texto si tiene ceros a la izquierda.'],
        ['4. Tipo de vehiculo: VEHICULO o MOTO.'],
        ['5. Placa: opcional; si la escribes, sin espacios (ejemplo: ABC123).'],
        ['6. Parque: A o B.'],
        ['7. Hora de entrada: DD/MM/YYYY:HH:MM:SS (también DD/MM/YY). Ejemplo: 30/12/2026:06:07:29.'],
        ['Ejemplo:'],
        ENTRY_IMPORT_HEADERS,
        ['ID-001', 'VEHICULO', 'ABC123', 'A', '30/12/2026:06:15:00'],
        ['ID-002', 'MOTO', '', 'B', '30/12/2026:07:30:00'],
        ['ID-003', 'VEHICULO', 'QWE456', 'A', '30/12/2026:08:45:00']
      ]);
      help['!cols'] = [{ wch: 90 }];
      XLSX.utils.book_append_sheet(workbook, help, 'Instrucciones');

      const bytes = new Uint8Array(XLSX.write(workbook, { bookType: 'xlsx', type: 'array' }));
      const saved = await saveBinaryFile(
        'plantilla_importacion_entradas.xlsx',
        bytes,
        'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'
      );
      if (saved) showToast('Plantilla descargada.', 'ok');
    } catch (error) {
      showToast(errorMessage(error), 'error');
    } finally {
      if (button) button.disabled = false;
    }
  }

  async function handleEntryImportFile(file) {
    if (!file) return;
    if (!state.actor) {
      showToast('Registra el operador del turno para importar.', 'error');
      return;
    }
    const XLSX = window.XLSX;
    if (!XLSX) {
      showToast('No se pudo cargar el lector de Excel.', 'error');
      return;
    }
    const importButton = $('#importExcel');
    const templateButton = $('#downloadTemplate');
    if (importButton) importButton.disabled = true;
    if (templateButton) templateButton.disabled = true;

    try {
      const buffer = await file.arrayBuffer();
      const workbook = XLSX.read(buffer, { type: 'array' });
      const sheetName = workbook.SheetNames.includes('Datos') ? 'Datos' : workbook.SheetNames[0];
      const sheet = workbook.Sheets[sheetName];
      const rows = XLSX.utils.sheet_to_json(sheet, { header: 1, raw: true, defval: '' });
      setEntryImportStatus('Validando IDs y placas...');
      const vehiclesReport = await call('generar_reporte_vehiculos', {
        actor_id: state.actor.id,
        filtros: {}
      });
      const codigosRegistrados = new Set(
        (vehiclesReport.vehiculos || [])
          .map((item) => normalizeImportCode(item.codigo_ingreso))
          .filter(Boolean)
      );
      const placasRegistradas = new Set(
        (vehiclesReport.vehiculos || [])
          .filter((item) => item.estado === 'EN_PATIO' || !item.salida_en)
          .map((item) => normalizeImportPlate(item.placa))
          .filter(Boolean)
      );
      const { entries, errors, skipped } = parseEntryImportRows(rows, { placasRegistradas, codigosRegistrados });
      if (errors.length) {
        const shown = errors.slice(0, 10).join('\n');
        const extra = errors.length > 10 ? `\n... y ${errors.length - 10} errores más` : '';
        setEntryImportStatus(`${shown}${extra}`, 'error');
        showToast('El archivo tiene errores; no se importó nada.', 'error');
        return;
      }

      const formatList = (items) => {
        const shown = items.slice(0, 10).join('\n');
        return items.length > 10 ? `${shown}\n... y ${items.length - 10} más` : shown;
      };

      if (!entries.length) {
        setEntryImportStatus(`No se importó ningún ingreso: todos son duplicados.\n${formatList(skipped)}`, 'error');
        showToast(`No se importó nada: ${skipped.length} duplicado(s) omitido(s).`, 'warning');
        return;
      }

      let imported = 0;
      const importErrors = [];
      for (let index = 0; index < entries.length; index += 1) {
        const entry = entries[index];
        setEntryImportStatus(`Importando ${index + 1} de ${entries.length}...`);
        try {
          await call('registrar_ingreso', {
            actor_id: state.actor.id,
            input: {
              codigo: entry.codigo,
              placa: entry.placa,
              tipo_vehiculo: entry.tipo_vehiculo,
              parqueadero: entry.parqueadero,
              ingreso_en: entry.ingreso_en
            }
          });
          imported += 1;
        } catch (error) {
          const platePart = entry.placa ? ` - Placa ${entry.placa}` : '';
          importErrors.push(`Fila ${entry.rowNumber} - ID ${entry.codigo}${platePart}: ${errorMessage(error)}`);
        }
      }

      await refreshCounts();
      const skippedBlock = skipped.length
        ? `\nDuplicados omitidos (${skipped.length}):\n${formatList(skipped)}`
        : '';
      const errorsBlock = importErrors.length
        ? `\nErrores (${importErrors.length}):\n${formatList(importErrors)}`
        : '';

      if (importErrors.length) {
        setEntryImportStatus(`Importados ${imported} de ${entries.length}.${errorsBlock}${skippedBlock}`, 'error');
        showToast(`Importados ${imported}; ${importErrors.length} con error; ${skipped.length} duplicado(s) omitido(s).`, 'warning');
      } else if (skipped.length) {
        setEntryImportStatus(`Importados ${imported} ingresos correctamente.${skippedBlock}`, 'ok');
        showToast(`Importados ${imported}; ${skipped.length} duplicado(s) omitido(s).`, 'ok');
      } else {
        setEntryImportStatus(`Importados ${imported} ingresos correctamente.`, 'ok');
        showToast(`Importados ${imported} ingresos.`, 'ok');
      }
    } catch (error) {
      setEntryImportStatus(errorMessage(error), 'error');
      showToast(errorMessage(error), 'error');
    } finally {
      if (importButton) importButton.disabled = false;
      if (templateButton) templateButton.disabled = false;
      const input = $('#importExcelFile');
      if (input) input.value = '';
    }
  }

  function initEntryImport() {
    const templateButton = $('#downloadTemplate');
    const importButton = $('#importExcel');
    const fileInput = $('#importExcelFile');
    if (templateButton) {
      templateButton.addEventListener('click', () => downloadEntryTemplate());
    }
    if (importButton && fileInput) {
      importButton.addEventListener('click', () => fileInput.click());
      fileInput.addEventListener('change', () => {
        const file = fileInput.files && fileInput.files[0];
        handleEntryImportFile(file);
      });
    }
  }

  function initEntryForm() {
    const form = $('#entryForm');
    if (!form) return;
    form.addEventListener('submit', async (event) => {
      event.preventDefault();
      if (!state.actor) {
        showToast('Selecciona un operador en Registro.', 'error');
        window.location.hash = '#/registro';
        return;
      }
      const placa = normalizePlate($('#entryPlate').value);
      const confirm = normalizePlate($('#entryPlateConfirm').value);
      if (placa.length < 5 || placa !== confirm) {
        showToast('Las placas no coinciden o son inválidas.', 'error');
        return;
      }
      const parqueadero = state.entryParqueadero || 'A';
      const submit = $('#entrySubmit');
      submit.disabled = true;

      try {
        const response = await call('registrar_ingreso', {
          actor_id: state.actor.id,
          input: { placa, tipo_vehiculo: state.entryTipo, parqueadero }
        });
        if (response.alerta_ingreso_abierto) {
          showToast(response.alerta_ingreso_abierto, 'warning');
        } else {
          showToast('Ingreso registrado.', 'ok');
        }
        const ingreso = response.ingreso;
        openTicket(response.tiquete, {
          title: 'Tiquete de ingreso',
          meta: `${displayVehicleIdentity(ingreso.placa, ingreso.codigo)} · Parqueadero ${ingreso.parqueadero} · ${ingreso.codigo}`,
          allowMark: true,
          tipo: 'INGRESO',
          datos: ingreso,
          mistakeTarget: {
            kind: 'INGRESO',
            id: ingreso.id,
            label: vehicleIdentityLabel(ingreso.placa, ingreso.codigo),
            codigo: ingreso.codigo,
            placa: ingreso.placa || '',
            tipo_vehiculo: ingreso.tipo_vehiculo,
            parqueadero: ingreso.parqueadero
          }
        });
        $('#entryPlate').value = '';
        $('#entryPlateConfirm').value = '';
        $('#entryPlate').dispatchEvent(new Event('input'));
        $('#entryPlateConfirm').dispatchEvent(new Event('input'));
        await refreshCounts();
      } catch (error) {
        if (error && error.codigo === 'PLACA_YA_EN_PATIO') {
          const plateInput = $('#entryPlate');
          const confirmInput = $('#entryPlateConfirm');
          [plateInput, confirmInput].forEach((input) => {
            if (!input) return;
            input.setAttribute('aria-invalid', 'true');
          });
          if (plateInput) plateInput.focus();
        }
        showToast(errorMessage(error), 'error');
      } finally {
        const plate = normalizePlate($('#entryPlate').value);
        const confirm = normalizePlate($('#entryPlateConfirm').value);
        submit.disabled = !(plate.length >= 5 && plate === confirm);
      }
    });
  }

  /* ========================================================================
     En patio
     ======================================================================== */

  function updatePatioCount(count) {
    const badge = $('#patioCount');
    const sidebar = $('#sidebarPatioCount');
    if (badge) badge.textContent = String(count);
    if (sidebar) {
      sidebar.textContent = String(count);
      sidebar.setAttribute('aria-label', `${count} vehículos en patio`);
    }
  }

  function updateHistorySidebarCount(count) {
    const node = $('#sidebarHistoryCount');
    if (!node) return;
    node.textContent = String(count);
    node.setAttribute('aria-label', `${count} salidas cobradas hoy`);
  }

  function renderPatio(vehiculos) {
    const list = $('#patioList');
    if (!list) return;
    const query = state.patioQuery.trim();
    const queryUpper = query.toUpperCase();
    const queryClean = normalizePlate(query);
    let visibles = vehiculos.filter((vehiculo) => {
      if (!query) return true;
      const placa = String(vehiculo.placa || '').toUpperCase();
      const codigo = String(vehiculo.codigo_ingreso || '').toUpperCase();
      return placa.includes(queryClean) || placa.includes(queryUpper) || codigo.includes(queryUpper);
    });
    visibles = visibles.slice().sort((a, b) => {
      const comparacion = String(a.ingreso_en).localeCompare(String(b.ingreso_en))
        || String(a.ingreso_id).localeCompare(String(b.ingreso_id));
      return state.patioSort === 'antiguo' ? comparacion : -comparacion;
    });

    if (!visibles.length) {
      list.innerHTML = `<p class="field__hint">${vehiculos.length ? 'No hay vehículos que coincidan con el filtro.' : 'No hay vehículos en patio.'}</p>`;
      return;
    }
    list.innerHTML = visibles.map((vehiculo) => {
      const elapsed = Math.max(0, Math.floor((Date.now() - (parseBd(vehiculo.ingreso_en)?.getTime() || Date.now())) / 1000));
      const identidad = displayVehicleIdentity(vehiculo.placa, vehiculo.codigo_ingreso);
      const identificador = String(vehiculo.placa || vehiculo.codigo_ingreso || '');
      const mistakeLabel = vehicleIdentityLabel(vehiculo.placa, vehiculo.codigo_ingreso);
      return `
        <div class="patio-item">
          <a class="stay-ticket" href="#/salida" data-patio-ingreso="${escapeHtml(vehiculo.ingreso_id)}" data-identificador="${escapeHtml(identificador)}" data-placa="${escapeHtml(vehiculo.placa || '')}" aria-label="Cobrar salida de ${escapeHtml(identidad)}, ${escapeHtml(tipoLabel(vehiculo.tipo_vehiculo))}">
            <span class="stay-ticket__icon"><svg class="ico" aria-hidden="true"><use href="${tipoIcon(vehiculo.tipo_vehiculo)}"></use></svg></span>
            <span class="stay-ticket__main">
              <span class="stay-ticket__top">
                <strong class="plate">${escapeHtml(identidad)}</strong>
                <span class="stay-ticket__type">${escapeHtml(tipoLabel(vehiculo.tipo_vehiculo))} · Parqueadero ${escapeHtml(vehiculo.parqueadero)}</span>
              </span>
              <span class="stay-ticket__meta">
                <span><svg class="ico" aria-hidden="true"><use href="#i-clock"></use></svg>Entró ${escapeHtml(fmtTime(vehiculo.ingreso_en))}</span>
                <span><svg class="ico" aria-hidden="true"><use href="#i-hourglass-medium"></use></svg>Lleva <strong class="stay-ticket__elapsed" data-since="${escapeHtml(vehiculo.ingreso_en)}">${escapeHtml(fmtDuration(elapsed))}</strong></span>
              </span>
            </span>
            <span class="stay-ticket__action">
              <span class="stay-ticket__rate">${escapeHtml(vehiculo.codigo_ingreso)}</span>
              <span class="stay-ticket__cta">Cobrar <svg class="ico" aria-hidden="true"><use href="#i-arrow-right"></use></svg></span>
            </span>
          </a>
          <div class="patio-actions">
            <button type="button" class="btn btn--outline btn--sm patio-reprint" data-reprint-ingreso="${escapeHtml(vehiculo.ingreso_id)}">Reimprimir tiquete</button>
            <button type="button" class="btn btn--quiet btn--sm patio-mistake" data-mistake-ingreso="${escapeHtml(vehiculo.ingreso_id)}" data-mistake-label="${escapeHtml(mistakeLabel)}" data-mistake-codigo="${escapeHtml(vehiculo.codigo_ingreso)}" data-mistake-placa="${escapeHtml(vehiculo.placa || '')}" data-mistake-tipo="${escapeHtml(vehiculo.tipo_vehiculo)}" data-mistake-parqueadero="${escapeHtml(vehiculo.parqueadero)}">Marcar como equivocada</button>
          </div>
        </div>`;
    }).join('');
  }

  async function loadPatio() {
    const list = $('#patioList');
    if (!state.actor) {
      if (list) list.innerHTML = '<p class="field__hint">Selecciona un operador en Registro.</p>';
      return;
    }
    try {
      const report = await call('generar_reporte_vehiculos', {
        actor_id: state.actor.id,
        filtros: {}
      });
      state.vehicles = report;
      state.patioVehiculos = report.vehiculos.filter((item) => (
        item.estado === 'EN_PATIO' || !item.salida_en
      ));
      renderPatio(state.patioVehiculos);
      updatePatioCount(report.en_patio);
    } catch (error) {
      if (list) list.innerHTML = `<p class="field__hint">${escapeHtml(errorMessage(error))}</p>`;
    }
  }

  function initPatio() {
    const list = $('#patioList');
    if (list) {
      list.addEventListener('click', async (event) => {
        const reprintButton = event.target.closest('[data-reprint-ingreso]');
        if (reprintButton) {
          event.preventDefault();
          await reimprimirTiqueteIngreso(reprintButton.dataset.reprintIngreso);
          return;
        }
        const mistakeButton = event.target.closest('[data-mistake-ingreso]');
        if (mistakeButton) {
          event.preventDefault();
          openMistakeDialog({
            kind: 'INGRESO',
            id: mistakeButton.dataset.mistakeIngreso,
            label: mistakeButton.dataset.mistakeLabel || '',
            codigo: mistakeButton.dataset.mistakeCodigo || '',
            placa: mistakeButton.dataset.mistakePlaca || '',
            tipo_vehiculo: mistakeButton.dataset.mistakeTipo || 'VEHICULO',
            parqueadero: mistakeButton.dataset.mistakeParqueadero || 'A'
          });
          return;
        }
        const ticket = event.target.closest('[data-patio-ingreso]');
        if (!ticket) return;
        state.pendingExit = {
          ingreso_id: ticket.dataset.patioIngreso,
          identificador: ticket.dataset.identificador
        };
      });
    }

    const search = $('#patioSearch');
    if (search) {
      search.addEventListener('input', () => {
        state.patioQuery = search.value;
        renderPatio(state.patioVehiculos || []);
      });
    }

    const sort = $('#patioSort');
    if (sort) {
      sort.addEventListener('click', (event) => {
        const chip = event.target.closest('[data-patio-sort]');
        if (!chip) return;
        state.patioSort = chip.dataset.patioSort || 'reciente';
        $$('.filter-chip', sort).forEach((item) => {
          const active = item === chip;
          item.classList.toggle('is-active', active);
          item.setAttribute('aria-pressed', active ? 'true' : 'false');
        });
        renderPatio(state.patioVehiculos || []);
      });
    }

    window.setInterval(() => {
      if (currentView !== 'patio') return;
      $$('[data-since]').forEach((node) => {
        const date = parseBd(node.dataset.since);
        if (!date) return;
        const elapsed = Math.max(0, Math.floor((Date.now() - date.getTime()) / 1000));
        node.textContent = fmtDuration(elapsed);
      });
    }, 1000);
  }

  /* ========================================================================
     Salida y cobro
     ======================================================================== */

  function setExitMessage(message, kind = 'info') {
    const node = $('#exitMessage');
    if (!node) return;
    node.textContent = message || '';
    node.classList.toggle('is-error', kind === 'error');
    node.classList.toggle('is-ok', kind === 'ok');
  }

  function setPayBusy(busy) {
    const yes = $('#payYes');
    const no = $('#payNo');
    if (yes) yes.disabled = busy;
    if (no) no.disabled = busy;
  }

  function updatePaymentTypeUI() {
    $$('#paymentTypeOptions [data-tipo-pago]').forEach((button) => {
      const active = button.dataset.tipoPago === state.exitTipoPago;
      button.classList.toggle('is-selected', active);
      button.setAttribute('aria-checked', active ? 'true' : 'false');
    });
  }

  function updateInvoiceFieldsVisibility() {
    const toggle = $('#invoiceToggle');
    const fields = $('#invoiceFields');
    if (!toggle || !fields) return;
    fields.hidden = !toggle.checked;
  }

  function resetInvoiceFields() {
    const toggle = $('#invoiceToggle');
    const fields = $('#invoiceFields');
    const identification = $('#invoiceIdentification');
    const email = $('#invoiceEmail');
    if (toggle) toggle.checked = false;
    if (fields) fields.hidden = true;
    [identification, email].forEach((input) => {
      if (!input) return;
      input.value = '';
      input.removeAttribute('aria-invalid');
    });
  }

  function renderExitOptions(opciones, mensaje) {
    const container = $('#exitOptions');
    if (!container) return;
    if (!opciones || !opciones.length) {
      container.hidden = true;
      container.innerHTML = '';
      return;
    }
    container.innerHTML = `
      <p class="field__hint">${escapeHtml(mensaje || 'La placa o ID tiene varios ingresos abiertos. Elige uno:')}</p>
      ${opciones.map((opcion) => `
        <button type="button" class="btn btn--outline btn--block option-item" data-option-id="${escapeHtml(opcion.id)}" data-option-identificador="${escapeHtml(opcion.placa || opcion.codigo)}">
          <span><strong>${escapeHtml(displayVehicleIdentity(opcion.placa, opcion.codigo))}</strong> · Parqueadero ${escapeHtml(opcion.parqueadero)} · ${escapeHtml(tipoLabel(opcion.tipo_vehiculo))}</span>
          <small>${escapeHtml(opcion.codigo)} · Entró ${escapeHtml(fmtTime(opcion.ingreso_en))}</small>
        </button>`).join('')}`;
    container.hidden = false;
  }

  function renderPreview(calculo) {
    state.preview = calculo;
    const result = $('#checkoutResult');
    if (!result) return;
    result.hidden = false;

    const codeNode = $('#checkoutCode');
    if (codeNode) {
      codeNode.textContent = calculo.ingreso.codigo;
      codeNode.hidden = false;
    }

    $('#exitPlateLabel').textContent = displayVehicleIdentity(calculo.ingreso.placa, calculo.ingreso.codigo);
    $('#exitTypeTag').innerHTML = `<svg class="ico" aria-hidden="true"><use href="${tipoIcon(calculo.ingreso.tipo_vehiculo)}"></use></svg>${escapeHtml(tipoLabel(calculo.ingreso.tipo_vehiculo))}`;
    $('#exitEntryTime').textContent = fmtTime(calculo.ingreso.ingreso_en);
    $('#exitOutTime').textContent = fmtTime(calculo.salida_en);
    $('#exitParkingInfo').textContent = `Parqueadero ${calculo.ingreso.parqueadero} · Código de ingreso ${calculo.ingreso.codigo}`;
    $('#exitElapsed').textContent = calculo.permanencia_texto;
    $('#exitRate').textContent = `${fmtPesos(calculo.valor_tarifa)}${calculo.modalidad === 'HORA_FRACCION' ? '/h' : ''}`;
    $('#exitRateSub').textContent = `${tipoLabel(calculo.ingreso.tipo_vehiculo)} · ${modalidadLabel(calculo.modalidad)}`;
    if (!calculo.cobra) {
      $('#exitBillable').textContent = 'No cobra (menos de 15 min)';
    } else if (calculo.modalidad === 'TARIFA_UNICA') {
      $('#exitBillable').textContent = calculo.total > calculo.valor_tarifa ? 'Tarifa única (+12 h)' : 'Tarifa única';
    } else {
      $('#exitBillable').textContent = `${calculo.horas_cobradas} h`;
    }
    $('#exitTotal').textContent = fmtPesos(calculo.total);
    state.exitTipoPago = '';
    updatePaymentTypeUI();
    resetInvoiceFields();
    $('#paymentBlock').hidden = !calculo.cobra;
    const noChargeBlock = $('#noChargeBlock');
    if (noChargeBlock) noChargeBlock.hidden = calculo.cobra;
    setPayBusy(false);
    updateLiveExitPreview();
  }

  function updateLiveExitPreview() {
    if (!state.preview || currentView !== 'salida') return;
    const preview = state.preview;
    const start = parseBd(preview.ingreso.ingreso_en);
    if (!start) return;

    const now = new Date();
    const seconds = Math.max(0, Math.floor((now.getTime() - start.getTime()) / 1000));
    const cobra = seconds >= 900;
    let horas = 0;
    let total = 0;
    let facturable = 'No cobra (menos de 15 min)';

    if (cobra) {
      if (preview.modalidad === 'TARIFA_UNICA') {
        const larga = seconds > 12 * 3600;
        total = larga ? preview.valor_tarifa * 2 : preview.valor_tarifa;
        facturable = larga ? 'Tarifa única (+12 h)' : 'Tarifa única';
      } else {
        horas = Math.ceil(seconds / 3600);
        total = horas * preview.valor_tarifa;
        facturable = `${horas} h`;
      }
    }

    preview.segundos_permanencia = seconds;
    preview.permanencia_texto = fmtDuration(seconds);
    preview.cobra = cobra;
    preview.horas_cobradas = horas;
    preview.total = total;

    $('#exitOutTime').textContent = formatClock(now, { seconds: true });
    $('#exitElapsed').textContent = preview.permanencia_texto;
    $('#exitRate').textContent = `${fmtPesos(preview.valor_tarifa)}${preview.modalidad === 'HORA_FRACCION' ? '/h' : ''}`;
    $('#exitRateSub').textContent = `${tipoLabel(preview.ingreso.tipo_vehiculo)} · ${modalidadLabel(preview.modalidad)}`;
    $('#exitBillable').textContent = facturable;
    $('#exitTotal').textContent = fmtPesos(total);
    $('#paymentBlock').hidden = !cobra;
    const noChargeBlock = $('#noChargeBlock');
    if (noChargeBlock) noChargeBlock.hidden = cobra;
  }

  function clearPreview() {
    state.preview = null;
    state.exitTipoPago = '';
    updatePaymentTypeUI();
    resetInvoiceFields();
    const result = $('#checkoutResult');
    if (result) result.hidden = true;
    const codeNode = $('#checkoutCode');
    if (codeNode) {
      codeNode.textContent = '';
      codeNode.hidden = true;
    }
    renderExitOptions([], '');
  }

  function handlePreview(response) {
    if (response && response.requiere_seleccion) {
      state.preview = null;
      const result = $('#checkoutResult');
      if (result) result.hidden = true;
      renderExitOptions(response.opciones || [], response.mensaje);
      setExitMessage(response.mensaje || 'Selecciona el ingreso abierto que deseas cerrar.');
      return;
    }
    if (response && response.calculo) {
      renderExitOptions([], '');
      renderPreview(response.calculo);
      setExitMessage('');
      return;
    }
    clearPreview();
    setExitMessage((response && response.mensaje) || 'No se pudo calcular la salida.', 'error');
  }

  async function calculateExit(ingresoId = null) {
    if (!state.actor) {
      setExitMessage('Selecciona un operador en Registro.', 'error');
      return;
    }
    const plateInput = $('#exitPlate');
    const confirmInput = $('#exitPlateConfirm');
    const identificador = normalizeExitIdentifier(plateInput.value);
    const confirmar = normalizeExitIdentifier(confirmInput.value);
    plateInput.value = identificador;
    confirmInput.value = confirmar;

    if (!identificador || identificador !== confirmar) {
      setExitMessage('Escribe la placa o ID dos veces; deben coincidir.', 'error');
      return;
    }

    setExitMessage('Calculando salida…');
    try {
      const response = await call('calcular_salida', {
        actor_id: state.actor.id,
        input: {
          identificador,
          confirmar_identificador: confirmar,
          ingreso_id: ingresoId
        }
      });
      handlePreview(response);
    } catch (error) {
      clearPreview();
      setExitMessage(errorMessage(error), 'error');
      showToast(errorMessage(error), 'error');
    }
  }

  async function confirmarPago(recibido) {
    if (!state.actor || !state.preview) return;
    const ingresoId = state.preview.ingreso.id;
    const tipoPago = state.exitTipoPago || (!state.preview.cobra ? 'EFECTIVO' : '');
    if (recibido && state.preview.cobra && !tipoPago) {
      setExitMessage('Selecciona el tipo de pago.', 'error');
      showToast('Selecciona el tipo de pago.', 'warning');
      return;
    }

    let facturaData = {
      factura_electronica: false,
      factura_identificacion: null,
      factura_correo: null
    };
    const invoiceToggle = $('#invoiceToggle');
    if (recibido && invoiceToggle && invoiceToggle.checked) {
      const identificationInput = $('#invoiceIdentification');
      const emailInput = $('#invoiceEmail');
      const identificacion = String(identificationInput ? identificationInput.value : '')
        .trim()
        .replace(/\s+/g, '')
        .toUpperCase();
      const correo = String(emailInput ? emailInput.value : '').trim().toLowerCase();
      let valid = true;
      if (!/^[A-Z0-9-]{5,20}$/.test(identificacion)) {
        if (identificationInput) identificationInput.setAttribute('aria-invalid', 'true');
        valid = false;
      } else if (identificationInput) {
        identificationInput.removeAttribute('aria-invalid');
      }
      if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(correo)) {
        if (emailInput) emailInput.setAttribute('aria-invalid', 'true');
        valid = false;
      } else if (emailInput) {
        emailInput.removeAttribute('aria-invalid');
      }
      if (!valid) {
        setExitMessage('Completa los datos de facturación electrónica.', 'error');
        showToast('Completa los datos de facturación electrónica.', 'warning');
        const firstInvalid = identificationInput && identificationInput.getAttribute('aria-invalid') === 'true'
          ? identificationInput
          : emailInput;
        if (firstInvalid) firstInvalid.focus();
        return;
      }
      facturaData = {
        factura_electronica: true,
        factura_identificacion: identificacion,
        factura_correo: correo
      };
    }

    setPayBusy(true);
    setExitMessage(state.preview.cobra ? 'Confirmando pago…' : 'Registrando salida sin cobro…');
    try {
      const response = await call('confirmar_pago_y_salida', {
        actor_id: state.actor.id,
        input: {
          ingreso_id: ingresoId,
          pago_recibido: recibido,
          tipo_pago: tipoPago || null,
          ...facturaData
        }
      });

      if (!response.registrada) {
        setExitMessage(response.mensaje || 'No se realizó el cobro.');
        showToast(response.mensaje || 'No se realizó el cobro.', 'warning');
        return;
      }

      setExitMessage(response.mensaje || 'Salida registrada.', 'ok');
      showToast('Salida registrada.', 'ok');
      clearPreview();
      $('#exitPlate').value = '';
      $('#exitPlateConfirm').value = '';

      if (response.tiquete) {
        openTicket(response.tiquete, {
          title: 'Tiquete de salida',
          meta: `${displayVehicleIdentity(response.salida.placa, response.salida.codigo_ingreso)} · ${response.salida.codigo}`,
          allowMark: true,
          tipo: 'SALIDA',
          datos: response.salida,
          mistakeTarget: {
            kind: 'SALIDA',
            id: response.salida.id,
            label: vehicleIdentityLabel(response.salida.placa, response.salida.codigo_ingreso)
          }
        });
      }
      await refreshCounts();
    } catch (error) {
      if (error && error.campo === 'factura_identificacion') {
        const input = $('#invoiceIdentification');
        if (input) { input.setAttribute('aria-invalid', 'true'); input.focus(); }
      } else if (error && error.campo === 'factura_correo') {
        const input = $('#invoiceEmail');
        if (input) { input.setAttribute('aria-invalid', 'true'); input.focus(); }
      }
      setExitMessage(errorMessage(error), 'error');
      showToast(errorMessage(error), 'error');
    } finally {
      setPayBusy(false);
    }
  }

  function initExit() {
    const searchBlock = $('#exitSearchBlock');
    let autoTimer = null;

    if (searchBlock) {
      searchBlock.addEventListener('click', (event) => {
        const option = event.target.closest('[data-option-id]');
        if (!option) return;
        $('#exitPlate').value = option.dataset.optionIdentificador;
        $('#exitPlateConfirm').value = option.dataset.optionIdentificador;
        calculateExit(option.dataset.optionId);
      });
    }

    function scheduleAutoCalculate() {
      window.clearTimeout(autoTimer);
      const identificador = normalizeExitIdentifier($('#exitPlate').value);
      const confirm = normalizeExitIdentifier($('#exitPlateConfirm').value);
      if (identificador && identificador === confirm) {
        autoTimer = window.setTimeout(() => calculateExit(null), 450);
      } else if (state.preview) {
        clearPreview();
        setExitMessage('');
      }
    }

    $$('#exitPlate, #exitPlateConfirm').forEach((input) => {
      input.addEventListener('input', () => {
        const clean = normalizeExitIdentifier(input.value);
        if (input.value !== clean) input.value = clean;
        scheduleAutoCalculate();
      });
      input.addEventListener('keydown', (event) => {
        if (event.key === 'Enter') {
          event.preventDefault();
          window.clearTimeout(autoTimer);
          calculateExit(null);
        }
      });
    });
    const payYes = $('#payYes');
    const payNo = $('#payNo');
    if (payYes) payYes.addEventListener('click', () => confirmarPago(true));
    if (payNo) payNo.addEventListener('click', () => confirmarPago(false));
    const freeExit = $('#confirmFreeExit');
    if (freeExit) freeExit.addEventListener('click', () => confirmarPago(true));

    const paymentTypes = $('#paymentTypeOptions');
    if (paymentTypes) {
      paymentTypes.addEventListener('click', (event) => {
        const button = event.target.closest('[data-tipo-pago]');
        if (!button) return;
        state.exitTipoPago = button.dataset.tipoPago || '';
        updatePaymentTypeUI();
        setExitMessage('');
      });
    }

    const invoiceToggle = $('#invoiceToggle');
    if (invoiceToggle) {
      invoiceToggle.addEventListener('change', () => {
        updateInvoiceFieldsVisibility();
        setExitMessage('');
        if (invoiceToggle.checked) {
          const input = $('#invoiceIdentification');
          if (input) window.setTimeout(() => input.focus(), 0);
        }
      });
    }
    const invoiceIdentification = $('#invoiceIdentification');
    if (invoiceIdentification) {
      invoiceIdentification.addEventListener('input', () => {
        invoiceIdentification.removeAttribute('aria-invalid');
      });
    }
    const invoiceEmail = $('#invoiceEmail');
    if (invoiceEmail) {
      invoiceEmail.addEventListener('input', () => {
        invoiceEmail.removeAttribute('aria-invalid');
      });
    }

    const reprintEntry = $('#reprintEntryTicket');
    if (reprintEntry) {
      reprintEntry.addEventListener('click', () => {
        if (state.preview && state.preview.ingreso) {
          reimprimirTiqueteIngreso(state.preview.ingreso.id);
        }
      });
    }

    window.setInterval(updateLiveExitPreview, 1000);
  }

  /* ========================================================================
     Historial y exportación
     ======================================================================== */

  function buildReceiptText(salida) {
    const line = '========================================';
    const horas = salida.modalidad === 'TARIFA_UNICA' ? 'Tarifa única' : String(salida.horas_cobradas);
    const valor = salida.modalidad === 'TARIFA_UNICA'
      ? `Valor tarifa única: ${fmtPesos(salida.valor_tarifa)}`
      : `Valor por hora: ${fmtPesos(salida.valor_tarifa)}`;
    return [
      line,
      '      Parqueadero Parque de la Marina',
      `      ${RECEIPT_BUSINESS.address}`,
      `      NIT: ${RECEIPT_BUSINESS.nit}`,
      '         TIQUETE DE SALIDA',
      line,
      `Código de ingreso: ${salida.codigo_ingreso || '-'}`,
      `Código de salida / tiquete: ${salida.codigo_salida}`,
      ...(String(salida.placa || '').trim()
        ? [`Placa: ${salida.placa}`]
        : [`ID: ${salida.codigo_ingreso || '-'}`]),
      `Tipo de vehículo: ${salida.tipo_vehiculo}`,
      `Parqueadero: ${salida.parqueadero}`,
      `Fecha y hora de ingreso: ${fmtTicketDate(salida.ingreso_en)}`,
      `Fecha y hora de salida: ${fmtTicketDate(`${salida.fecha_salida} ${salida.hora_salida}`)}`,
      `Tiempo de permanencia: ${salida.permanencia_texto}`,
      `Horas cobradas: ${horas}`,
      valor,
      `Tipo de pago: ${tipoPagoLabel(salida.tipo_pago)}`,
      ...(salida.factura_electronica
        ? [
            'Facturación electrónica: SI',
            `Número de identificación: ${salida.factura_identificacion || '-'}`,
            `Correo electrónico: ${salida.factura_correo || '-'}`
          ]
        : ['Facturación electrónica: NO']),
      `Ya pagó: ${fmtPesos(salida.total)}`,
      `Registró entrada: ${salida.usuario_ingreso_nombre || '-'} - Cédula ${salida.usuario_ingreso_cedula || '-'}`,
      `Registró salida: ${salida.usuario_nombre || '—'} - Cédula ${salida.usuario_cedula || '—'}`,
      line,
      'Pago confirmado. No se permite reimprimir.'
    ].join('\n');
  }

  function filteredSalidas() {
    const report = state.report;
    if (!report) return [];
    const query = state.historyQuery.trim().toUpperCase();
    return report.salidas.filter((salida) => {
      if (state.historyTipo && salida.tipo_vehiculo !== state.historyTipo) return false;
      if (query) {
        const haystack = [
          salida.placa || '',
          salida.codigo_ingreso || '',
          salida.codigo_salida || ''
        ].join(' ').toUpperCase();
        if (!haystack.includes(query)) return false;
      }
      return true;
    });
  }

  function renderHistoryTable() {
    const bodyNode = $('#historyBody');
    const cardsNode = $('#historyCards');
    const foot = $('#historyFoot');
    if (!bodyNode || !cardsNode) return;
    const rows = filteredSalidas();

    if (!rows.length) {
      bodyNode.innerHTML = '<tr class="history-row"><td colspan="12">No hay salidas que coincidan con el filtro.</td></tr>';
      cardsNode.innerHTML = '';
      if (foot) foot.innerHTML = '<span>0 movimientos</span><span>Abre un movimiento para ver su comprobante.</span>';
      return;
    }

    function facturaCell(salida) {
      if (!salida.factura_electronica) {
        return '<span class="invoice-cell invoice-cell--no">No</span>';
      }
      return `<span class="invoice-cell invoice-cell--yes">
        <strong>Sí</strong>
        <span class="invoice-cell__line"><em>ID</em><span>${escapeHtml(salida.factura_identificacion || '—')}</span></span>
        <span class="invoice-cell__line"><em>Correo</em><span>${escapeHtml(salida.factura_correo || '—')}</span></span>
      </span>`;
    }

    bodyNode.innerHTML = rows.map((salida, index) => {
      const identidad = displayVehicleIdentity(salida.placa, salida.codigo_ingreso);
      return `
      <tr class="history-row">
        <td><div class="plate-cell"><strong class="plate plate--sm">${escapeHtml(identidad)}</strong><small class="plate-code">${escapeHtml(salida.codigo_salida || '')}</small></div></td>
        <td><span class="vehicle-cell"><svg class="ico" aria-hidden="true"><use href="${tipoIcon(salida.tipo_vehiculo)}"></use></svg>${escapeHtml(tipoLabel(salida.tipo_vehiculo))}</span></td>
        <td><span class="time-cell">${escapeHtml(salida.parqueadero)}</span></td>
        <td><span class="time-cell">${escapeHtml(tipoPagoLabel(salida.tipo_pago))}</span></td>
        <td>${facturaCell(salida)}</td>
        <td><span class="time-cell">${escapeHtml(fmtTime(salida.ingreso_en))}</span></td>
        <td><span class="time-cell">${escapeHtml(fmtTime(`${salida.fecha_salida} ${salida.hora_salida}`))}</span></td>
        <td><span class="user-cell"><strong>${escapeHtml(salida.usuario_ingreso_nombre || '-')}</strong><small>${escapeHtml(fmtDoc(salida.usuario_ingreso_cedula || ''))}</small></span></td>
        <td><span class="user-cell"><strong>${escapeHtml(salida.usuario_nombre || '-')}</strong><small>${escapeHtml(fmtDoc(salida.usuario_cedula || ''))}</small></span></td>
        <td>${escapeHtml(salida.permanencia_texto)}</td>
        <td class="num"><span class="value-cell">${escapeHtml(fmtPesos(salida.total))}</span></td>
        <td>
          <div class="rowactions">
            <button type="button" class="rowaction__btn" data-history-index="${index}" aria-label="Ver comprobante de ${escapeHtml(identidad)}" title="Ver comprobante">
              <svg class="ico" aria-hidden="true"><use href="#i-arrow-up-right"></use></svg>
            </button>
            <button type="button" class="rowaction__btn" data-history-reprint="${index}" aria-label="Reimprimir tiquete de salida de ${escapeHtml(identidad)}" title="Reimprimir tiquete de salida">
              <svg class="ico" aria-hidden="true"><use href="#i-receipt"></use></svg>
            </button>
          </div>
        </td>
      </tr>`;
    }).join('');

    cardsNode.innerHTML = rows.map((salida, index) => {
      const identidad = displayVehicleIdentity(salida.placa, salida.codigo_ingreso);
      return `
      <div class="history-card-wrap">
      <button type="button" class="history-card" data-history-index="${index}">
        <span class="history-card__main">
          <span class="history-card__plate-row">
            <span class="plate-cell"><strong class="plate plate--sm">${escapeHtml(identidad)}</strong><small class="plate-code">${escapeHtml(salida.codigo_salida || '')}</small></span>
            <span class="history-card__type"><svg class="ico" aria-hidden="true"><use href="${tipoIcon(salida.tipo_vehiculo)}"></use></svg>${escapeHtml(tipoLabel(salida.tipo_vehiculo))}</span>
          </span>
          <span class="history-card__meta">
            <span>Entrada <strong>${escapeHtml(fmtTime(salida.ingreso_en))}</strong></span>
            <span>Salida <strong>${escapeHtml(fmtTime(`${salida.fecha_salida} ${salida.hora_salida}`))}</strong></span>
            <span>Pago <strong>${escapeHtml(tipoPagoLabel(salida.tipo_pago))}</strong></span>
            <span>Facturación <strong>${salida.factura_electronica ? 'Sí' : 'No'}</strong></span>
            ${salida.factura_electronica ? `<span>ID factura <strong>${escapeHtml(salida.factura_identificacion || '—')}</strong></span>
            <span>Correo factura <strong>${escapeHtml(salida.factura_correo || '—')}</strong></span>` : ''}
            <span>Registró entrada <strong>${escapeHtml(salida.usuario_ingreso_nombre || '-')}</strong></span>
            <span>Registió salida <strong>${escapeHtml(salida.usuario_nombre || '-')}</strong></span>
            <span><strong>${escapeHtml(salida.permanencia_texto)}</strong></span>
          </span>
        </span>
        <span class="history-card__value">
          <strong>${escapeHtml(fmtPesos(salida.total))}</strong>
          <span class="pay-badge pay-badge--efectivo">Parqueadero ${escapeHtml(salida.parqueadero)}</span>
        </span>
      </button>
      <div class="history-card-actions">
        <button type="button" class="btn btn--outline btn--sm" data-history-reprint="${index}">Reimprimir tiquete de salida</button>
      </div>
      </div>`;
    }).join('');

    if (foot) foot.innerHTML = `<span>${rows.length} movimiento${rows.length === 1 ? '' : 's'}</span><span>Abre un movimiento para ver su comprobante.</span>`;
    state.lastFiltered = rows;
  }

  function historyDateISO() {
    const today = todayISO();
    const chosen = state.historyDate || today;
    return chosen > today ? today : chosen;
  }

  function historyDateLabel(iso) {
    const parts = String(iso || '').split('-');
    return parts.length === 3 ? `${parts[2]}/${parts[1]}/${parts[0]}` : String(iso || '');
  }

  function renderHistory() {
    const report = state.report;
    if (!report) return;
    const fecha = historyDateISO();
    $('#historyTotal').textContent = fmtMiles(report.total_recaudado);
    const count = report.cantidad_salidas;
    const promedio = count > 0 ? Math.round(report.total_recaudado / count) : 0;
    $('#historySub').innerHTML = `${count} salida${count === 1 ? '' : 's'} cobrada${count === 1 ? '' : 's'} <span class="dot-sep" aria-hidden="true">·</span> Ticket promedio <strong>${escapeHtml(fmtPesos(promedio))}</strong>`;
    $('#historyLedgerTotal').textContent = fmtPesos(report.total_recaudado);
    $('#historyNote').textContent = `Incluye las salidas registradas el ${historyDateLabel(fecha)} según la hora local del equipo.`;

    const enPatio = state.vehicles ? state.vehicles.en_patio : 0;
    $('#historyInPatio').textContent = String(enPatio);
    $('#historyFinished').textContent = String(count);

    const groups = new Map();
    report.salidas.forEach((salida) => {
      const key = tipoPagoLabel(salida.tipo_pago);
      const current = groups.get(key) || { count: 0, total: 0 };
      current.count += 1;
      current.total += salida.total;
      groups.set(key, current);
    });

    const ledger = $('#historyLedger');
    if (!groups.size) {
      ledger.innerHTML = '<div class="ledger__row"><span class="ledger__label">Sin movimientos en la fecha</span><strong>$ 0</strong></div>';
    } else {
      const marks = ['ledger__mark--cash', 'ledger__mark--transfer', 'ledger__mark--validation', 'ledger__mark--cash'];
      ledger.innerHTML = Array.from(groups.entries()).map(([label, data], index) => `
        <div class="ledger__row">
          <span class="ledger__label"><span class="ledger__mark ${marks[index % marks.length]}" aria-hidden="true"></span>${escapeHtml(label)} <em>${data.count}</em></span>
          <strong>${escapeHtml(fmtPesos(data.total))}</strong>
        </div>`).join('');
    }

    renderHistoryTable();
    updateHistorySidebarCount(count);
    updatePatioCount(state.vehicles ? state.vehicles.en_patio : 0);
  }

  async function loadHistory() {
    if (!state.actor) {
      $('#historyBody').innerHTML = '<tr class="history-row"><td colspan="12">Selecciona un operador en Registro.</td></tr>';
      return;
    }
    const fecha = historyDateISO();
    state.historyDate = fecha;
    const dateInput = $('#historyDate');
    if (dateInput) {
      dateInput.max = todayISO();
      dateInput.value = fecha;
    }
    try {
      const [report, vehicles] = await Promise.all([
        call('generar_reporte_recaudo', {
          actor_id: state.actor.id,
          filtros: { desde: fecha, hasta: fecha }
        }),
        call('generar_reporte_vehiculos', {
          actor_id: state.actor.id,
          filtros: {}
        })
      ]);
      state.report = report;
      state.vehicles = vehicles;
      renderHistory();
    } catch (error) {
      $('#historyBody').innerHTML = `<tr class="history-row"><td colspan="12">${escapeHtml(errorMessage(error))}</td></tr>`;
      showToast(errorMessage(error), 'error');
    }
  }

  async function saveFile(nombre, contenido, mime) {
    if (hasBackend) {
      const ruta = await call('elegir_ruta_guardado', { nombre });
      if (!ruta) return false;
      await call('guardar_archivo', { ruta, contenido });
      return true;
    }
    const blob = new Blob([contenido], { type: mime || 'text/csv;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = nombre;
    document.body.appendChild(link);
    link.click();
    link.remove();
    URL.revokeObjectURL(url);
    return true;
  }

  async function saveBinaryFile(nombre, bytes, mime) {
    if (hasBackend) {
      const ruta = await call('elegir_ruta_guardado', { nombre });
      if (!ruta) return false;
      await call('guardar_archivo_base64', { ruta, contenidoBase64: bytesToBase64(bytes) });
      return true;
    }
    const blob = new Blob([bytes], { type: mime || 'application/octet-stream' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = nombre;
    document.body.appendChild(link);
    link.click();
    link.remove();
    URL.revokeObjectURL(url);
    return true;
  }

  function initHistory() {
    state.historyDate = todayISO();
    const dateInput = $('#historyDate');
    if (dateInput) {
      dateInput.value = state.historyDate;
      dateInput.max = todayISO();
      dateInput.addEventListener('change', () => {
        const today = todayISO();
        dateInput.max = today;
        const value = dateInput.value;
        if (!value) {
          dateInput.value = state.historyDate || today;
          return;
        }
        if (value > today) {
          showToast('No se puede consultar el historial de una fecha futura.', 'error');
          dateInput.value = state.historyDate || today;
          return;
        }
        state.historyDate = value;
        loadHistory();
      });
    }

    const search = $('#historySearch');
    if (search) {
      search.addEventListener('input', () => {
        state.historyQuery = search.value;
        renderHistoryTable();
      });
    }

    const filters = $('#historyFilters');
    if (filters) {
      filters.addEventListener('click', (event) => {
        const chip = event.target.closest('[data-tipo-filter]');
        if (!chip) return;
        state.historyTipo = chip.dataset.tipoFilter || '';
        $$('.filter-chip', filters).forEach((item) => {
          const active = item === chip;
          item.classList.toggle('is-active', active);
          item.setAttribute('aria-pressed', active ? 'true' : 'false');
        });
        renderHistoryTable();
      });
    }

    function openHistoryReceipt(index) {
      const salida = (state.lastFiltered || [])[Number(index)];
      if (!salida) return;
      const identidad = displayVehicleIdentity(salida.placa, salida.codigo_ingreso);
      openReadOnlyReceipt(
        'Comprobante de salida',
        `${identidad} · ${salida.codigo_salida}`,
        buildReceiptText(salida),
        {
          kind: 'SALIDA',
          id: salida.salida_id,
          label: vehicleIdentityLabel(salida.placa, salida.codigo_ingreso)
        }
      );
    }

    const bodyNode = $('#historyBody');
    const cardsNode = $('#historyCards');
    [bodyNode, cardsNode].forEach((node) => {
      if (!node) return;
      node.addEventListener('click', (event) => {
        const reprint = event.target.closest('[data-history-reprint]');
        if (reprint) {
          event.preventDefault();
          event.stopPropagation();
          const salida = (state.lastFiltered || [])[Number(reprint.dataset.historyReprint)];
          if (salida) reimprimirTiqueteSalida(salida.salida_id);
          return;
        }
        const button = event.target.closest('[data-history-index]');
        if (button) openHistoryReceipt(button.dataset.historyIndex);
      });
    });

    const exportButton = $('#exportCsv');
    if (exportButton) {
      exportButton.addEventListener('click', async () => {
        if (!state.actor) {
          showToast('Selecciona un operador en Registro.', 'error');
          return;
        }
        const XLSX = window.XLSX;
        if (!XLSX) {
          showToast('No se pudo cargar el generador de Excel.', 'error');
          return;
        }
        exportButton.disabled = true;
        const fecha = historyDateISO();
        try {
          const archivo = await call('exportar_reporte_recaudo', {
            actor_id: state.actor.id,
            filtros: { desde: fecha, hasta: fecha }
          });
          const workbook = XLSX.read(archivo.contenido, { type: 'string', raw: true });
          const sheetName = workbook.SheetNames[0];
          const sheet = workbook.Sheets[sheetName];
          if (sheet) {
            const range = XLSX.utils.decode_range(sheet['!ref'] || 'A1');
            const widths = [];
            for (let col = range.s.c; col <= range.e.c; col += 1) {
              let maxLength = 10;
              for (let row = range.s.r; row <= range.e.r; row += 1) {
                const cell = sheet[XLSX.utils.encode_cell({ r: row, c: col })];
                if (cell && cell.v != null) maxLength = Math.max(maxLength, String(cell.v).length);
              }
              widths.push({ wch: Math.min(maxLength + 2, 42) });
            }
            sheet['!cols'] = widths;
          }
          const bytes = new Uint8Array(XLSX.write(workbook, { bookType: 'xlsx', type: 'array' }));
          const nombre = String(archivo.nombre_archivo || `reporte_recaudo_${fecha}.csv`)
            .replace(/\.csv$/i, '.xlsx');
          const saved = await saveBinaryFile(
            nombre,
            bytes,
            'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'
          );
          if (saved) showToast(`Excel exportado (${archivo.total_registros} registros).`, 'ok');
        } catch (error) {
          showToast(errorMessage(error), 'error');
        } finally {
          exportButton.disabled = false;
        }
      });
    }
  }

  /* ========================================================================
     Logs (vista 06)
     ======================================================================== */

  function logActionLabel(accion) {
    return LOG_ACTION_LABELS[accion] || String(accion || 'Acción').replace(/_/g, ' ').toLowerCase();
  }

  function logWho(log) {
    const name = log.usuario_nombre || log.usuario_email || 'Usuario';
    const tipo = log.usuario_tipo_documento ? tipoDocumentoLabel(log.usuario_tipo_documento) : '';
    const doc = [tipo, fmtDoc(log.usuario_cedula)].filter(Boolean).join(' ');
    return { name, doc };
  }

  function logWhen(fechaHora) {
    const date = parseBd(fechaHora);
    if (!date) return { date: String(fechaHora || '—'), time: '' };
    return {
      date: `${pad2(date.getDate())}/${pad2(date.getMonth() + 1)}/${date.getFullYear()}`,
      time: `${pad2(date.getHours())}:${pad2(date.getMinutes())}:${pad2(date.getSeconds())}`
    };
  }

  function filteredLogs() {
    const query = state.logsQuery.trim().toLowerCase();
    if (!query) return state.logs;
    return state.logs.filter((log) => {
      const who = logWho(log);
      const haystack = [
        logWhen(log.fecha_hora).date,
        logWhen(log.fecha_hora).time,
        logActionLabel(log.accion),
        log.accion,
        log.detalle,
        log.ubicacion,
        who.name,
        who.doc
      ].join(' ').toLowerCase();
      return haystack.includes(query);
    });
  }

  function renderLogs() {
    const body = $('#logsBody');
    const cards = $('#logsCards');
    const foot = $('#logsFoot');
    if (!body) return;
    if (!state.actor) {
      body.innerHTML = '<tr class="log-row"><td colspan="4">Registra un operador en Registro para consultar los logs.</td></tr>';
      if (cards) cards.innerHTML = '';
      if (foot) foot.innerHTML = '<span>0 registros</span><span>Registra el operador del turno.</span>';
      return;
    }
    const rows = filteredLogs();
    if (!rows.length) {
      const message = state.logs.length
        ? 'No hay logs que coincidan con la búsqueda.'
        : 'Todavía no hay logs registrados.';
      body.innerHTML = `<tr class="log-row"><td colspan="4">${escapeHtml(message)}</td></tr>`;
      if (cards) cards.innerHTML = `<p class="logs-empty">${escapeHtml(message)}</p>`;
      if (foot) foot.innerHTML = `<span>0 registro${state.logs.length ? 's' : ''}</span><span>${state.logs.length ? 'Ajusta la búsqueda.' : 'Las acciones aparecerán aquí.'}</span>`;
      return;
    }

    body.innerHTML = rows.map((log) => {
      const when = logWhen(log.fecha_hora);
      const who = logWho(log);
      return `<tr class="log-row">
        <td><span class="log-date">${escapeHtml(when.date)}</span><span class="log-time">${escapeHtml(when.time)}</span></td>
        <td>
          <span class="log-action">
            <span class="log-action__label">${escapeHtml(logActionLabel(log.accion))}</span>
            <span class="log-action__detail">${escapeHtml(log.detalle || '')}</span>
          </span>
        </td>
        <td>
          <span class="log-who">
            <strong>${escapeHtml(who.name)}</strong>
            <span>${escapeHtml(who.doc || log.usuario_email || log.usuario_id)}</span>
          </span>
        </td>
        <td><span class="log-location">${escapeHtml(log.ubicacion || 'Sistema')}</span></td>
      </tr>`;
    }).join('');

    if (cards) {
      cards.innerHTML = rows.map((log) => {
        const when = logWhen(log.fecha_hora);
        const who = logWho(log);
        return `<div class="history-card log-card">
          <div class="log-card__top">
            <span class="log-action__label">${escapeHtml(logActionLabel(log.accion))}</span>
            <span class="log-card__when">${escapeHtml(when.date)} · ${escapeHtml(when.time)}</span>
          </div>
          <span class="log-action__detail">${escapeHtml(log.detalle || '')}</span>
          <div class="log-card__top">
            <span class="log-card__who"><strong>${escapeHtml(who.name)}</strong>${who.doc ? ` · ${escapeHtml(who.doc)}` : ''}</span>
            <span class="log-location">${escapeHtml(log.ubicacion || 'Sistema')}</span>
          </div>
        </div>`;
      }).join('');
    }

    if (foot) {
      foot.innerHTML = `<span>${rows.length} registro${rows.length === 1 ? '' : 's'}${rows.length !== state.logs.length ? ` de ${state.logs.length}` : ''}</span><span>Cada consulta a esta vista también queda registrada.</span>`;
    }
  }

  async function loadLogs() {
    if (!hasBackend) return;
    if (!state.actor) {
      renderLogs();
      return;
    }
    const button = $('#refreshLogs');
    if (button) button.disabled = true;
    try {
      state.logs = await call('listar_logs', { actor_id: state.actor.id });
      renderLogs();
    } catch (error) {
      const body = $('#logsBody');
      if (body) body.innerHTML = `<tr class="log-row"><td colspan="4">${escapeHtml(errorMessage(error))}</td></tr>`;
      showToast(errorMessage(error), 'error');
    } finally {
      if (button) button.disabled = false;
    }
  }

  function initLogs() {
    const search = $('#logsSearch');
    if (search) {
      search.addEventListener('input', () => {
        state.logsQuery = search.value;
        renderLogs();
      });
    }
    const refresh = $('#refreshLogs');
    if (refresh) refresh.addEventListener('click', () => loadLogs());
  }

  /* ========================================================================
     Refresco global y arranque
     ======================================================================== */

  async function refreshCounts() {
    if (!state.actor || !hasBackend) return;
    try {
      const [vehicles, report] = await Promise.all([
        call('generar_reporte_vehiculos', { actor_id: state.actor.id, filtros: {} }),
        call('generar_reporte_recaudo', {
          actor_id: state.actor.id,
          filtros: { desde: todayISO(), hasta: todayISO() }
        })
      ]);
      state.vehicles = vehicles;
      state.patioVehiculos = vehicles.vehiculos.filter((item) => (
        item.estado === 'EN_PATIO' || !item.salida_en
      ));
      updatePatioCount(vehicles.en_patio);
      updateHistorySidebarCount(report.cantidad_salidas);
      if (currentView === 'patio') {
        renderPatio(state.patioVehiculos);
      }
      if (currentView === 'historial' && state.report) {
        state.report = report;
        renderHistory();
      }
    } catch (error) {
      /* los contadores no deben bloquear la operación */
    }
  }

  function loadViewData(view) {
    if (!hasBackend) return;
    if (view === 'registro') {
      updateActorInfo();
      applyActorToUI();
    } else if (view === 'entrada') {
      applyActorToUI();
      updateEntryRates();
    } else if (view === 'patio') {
      loadPatio();
    } else if (view === 'salida') {
      applyActorToUI();
      renderRatesSummary();
      if (state.pendingExit) {
        const pending = state.pendingExit;
        state.pendingExit = null;
        $('#exitPlate').value = pending.identificador;
        $('#exitPlateConfirm').value = pending.identificador;
        calculateExit(pending.ingreso_id);
      } else {
        setExitMessage('');
      }
    } else if (view === 'historial') {
      loadHistory();
    } else if (view === 'tarifas') {
      loadRates();
    } else if (view === 'logs') {
      loadLogs();
    }
  }

  async function bootstrap() {
    initNavigation();
    initLiveClock();
    initTicketDialog();
    initRegistroPreview();
    initAdminShortcut();
    initMistakeDialog();
    initActorForm();
    updateAdminNav();
    initTypeOptions();
    initEntryPlateCheck();
    initEntryForm();
    initEntryImport();
    initPatio();
    initExit();
    initHistory();
    initRatesForm();
    initLogs();

    const initial = viewFromHash();
    showView(initial || 'registro', { focus: false, writeHash: !initial });

    await loadActores();
    state.booting = false;
    await refreshCounts();
    loadViewData(currentView);

    if (!hasBackend) {
      showToast('Modo navegador: abre la app de escritorio para usar SQLite.', 'warning');
    }
  }

  bootstrap();
})();
