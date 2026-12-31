(() => {
  'use strict';

  /* ========================================================================
     Constantes y utilidades
     ======================================================================== */

  const STORAGE_KEY = 'garita.state.v1';
  const VERSION = 1;
  const FUTURE_TOLERANCE_MS = 60 * 1000;
  const MAX_RATE = 1000000;

  const TYPE_ORDER = ['carro', 'moto', 'camioneta', 'camion'];

  const TYPES = {
    carro: { label: 'Carro', icon: 'car' },
    moto: { label: 'Moto', icon: 'motorcycle' },
    camioneta: { label: 'Camioneta', icon: 'jeep' },
    camion: { label: 'Camión', icon: 'truck' }
  };

  const DEFAULT_RATES = {
    carro: 5000,
    moto: 2500,
    camioneta: 6000,
    camion: 10000
  };

  const DOC_TYPES = {
    CC: { short: 'CC', name: 'Cédula de ciudadanía', field: 'Número de cédula', placeholder: 'Ej. 1020334556', mode: 'digits' },
    CE: { short: 'CE', name: 'Cédula de extranjería', field: 'Número de cédula de extranjería', placeholder: 'Ej. 512345', mode: 'digits' },
    TI: { short: 'TI', name: 'Tarjeta de identidad', field: 'Número de tarjeta de identidad', placeholder: 'Ej. 1088456721', mode: 'digits' },
    PAS: { short: 'Pasaporte', name: 'Pasaporte', field: 'Número de pasaporte', placeholder: 'Ej. AB123456', mode: 'alnum' },
    NIT: { short: 'NIT', name: 'NIT', field: 'Número de NIT', placeholder: 'Ej. 901234567', mode: 'digits' }
  };

  const PAYMENT_METHODS = ['efectivo', 'transferencia', 'validacion'];
  const PAYMENT_LABELS = { efectivo: 'Efectivo', transferencia: 'Transferencia', validacion: 'Validación' };
  const PAYMENT_ICONS = { efectivo: 'coins', transferencia: 'bank', validacion: 'storefront' };

  const byId = (id) => document.getElementById(id);
  const $$ = (selector, root = document) => Array.from(root.querySelectorAll(selector));
  const pad2 = (value) => String(value).padStart(2, '0');

  function escapeHtml(value) {
    return String(value ?? '').replace(/[&<>"']/g, (character) => ({
      '&': '&amp;',
      '<': '&lt;',
      '>': '&gt;',
      '"': '&quot;',
      "'": '&#39;'
    }[character]));
  }

  function icon(name, extraClass = '') {
    return `<svg class="ico${extraClass ? ' ' + extraClass : ''}" aria-hidden="true" focusable="false"><use href="#i-${name}"></use></svg>`;
  }

  function setText(id, text) {
    const node = byId(id);
    if (node) node.textContent = text;
  }

  function startOfDay(date) {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate(), 0, 0, 0, 0);
  }

  function dateKey(date) {
    return `${date.getFullYear()}-${pad2(date.getMonth() + 1)}-${pad2(date.getDate())}`;
  }

  function toTimeInput(date) {
    return `${pad2(date.getHours())}:${pad2(date.getMinutes())}`;
  }

  function combineTodayWithTime(timeString, reference = new Date()) {
    if (!/^\d{2}:\d{2}$/.test(String(timeString || ''))) return null;
    const [hours, minutes] = timeString.split(':').map(Number);
    if (hours > 23 || minutes > 59) return null;
    return new Date(reference.getFullYear(), reference.getMonth(), reference.getDate(), hours, minutes, 0, 0);
  }

  function formatTime(date) {
    return `${pad2(date.getHours())}:${pad2(date.getMinutes())}`;
  }

  function formatDateTime(iso) {
    const date = new Date(iso);
    return `${pad2(date.getDate())}/${pad2(date.getMonth() + 1)}/${date.getFullYear()} ${formatTime(date)}`;
  }

  function formatShortDate(date) {
    const raw = new Intl.DateTimeFormat('es-CO', { weekday: 'short', day: 'numeric', month: 'short' }).format(date);
    return raw.replace(/\./g, '').replace(',', '').replace(/\s+/g, ' ').trim().toUpperCase();
  }

  function formatLongDate(date) {
    const raw = new Intl.DateTimeFormat('es-CO', { weekday: 'long', day: 'numeric', month: 'long' }).format(date);
    return raw.charAt(0).toUpperCase() + raw.slice(1);
  }

  function formatNumber(value) {
    return Math.round(Number(value) || 0).toLocaleString('es-CO');
  }

  function formatCOP(value) {
    return `$\u00A0${formatNumber(value)}`;
  }

  function formatCOPCompact(value) {
    return `$${formatNumber(value)}`;
  }

  function formatDuration(totalMinutes) {
    const minutes = Math.max(0, Math.floor(Number(totalMinutes) || 0));
    if (minutes < 60) return `${minutes} min`;
    const hours = Math.floor(minutes / 60);
    const rest = minutes % 60;
    return rest === 0 ? `${hours} h` : `${hours} h ${pad2(rest)} min`;
  }

  function formatPlate(plate) {
    const value = String(plate || '').toUpperCase();
    if (/^[A-Z]{3}\d{3}$/.test(value) || /^[A-Z]{3}\d{2}[A-Z]$/.test(value)) {
      return `${value.slice(0, 3)} ${value.slice(3)}`;
    }
    return value;
  }

  function normalizePlate(value) {
    return String(value || '').toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 8);
  }

  function groupDigits(value) {
    return String(value || '').replace(/\B(?=(\d{3})+(?!\d))/g, '.');
  }

  function sanitizeDocInput(docType, value) {
    const config = DOC_TYPES[docType] || DOC_TYPES.CC;
    const raw = String(value || '');
    if (config.mode === 'digits') return raw.replace(/\D/g, '').slice(0, 12);
    return raw.toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 20);
  }

  function formatDocNumber(docType, rawNumber) {
    const config = DOC_TYPES[docType] || DOC_TYPES.CC;
    const clean = sanitizeDocInput(docType, rawNumber);
    return config.mode === 'digits' ? groupDigits(clean) : clean;
  }

  function formatDoc(operator) {
    if (!operator) return '';
    const config = DOC_TYPES[operator.docType] || DOC_TYPES.CC;
    return `${config.short} ${formatDocNumber(operator.docType, operator.docNumber)}`;
  }

  function formatDocFull(operator) {
    if (!operator) return '';
    const config = DOC_TYPES[operator.docType] || DOC_TYPES.CC;
    return `${config.name} · ${formatDocNumber(operator.docType, operator.docNumber)}`;
  }

  function operatorSummary(operator) {
    const name = operator && operator.name ? operator.name.trim().replace(/\s+/g, ' ') : '';
    const doc = operator && operator.docNumber ? formatDoc(operator) : '';
    return [name || 'Sin nombre', doc].filter(Boolean).join(' · ');
  }

  function makeId() {
    if (window.crypto && typeof window.crypto.randomUUID === 'function') return window.crypto.randomUUID();
    return `id-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 9)}`;
  }

  function prefersReducedMotion() {
    return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  }

  function isNarrowLayout() {
    return window.matchMedia('(max-width: 1159px)').matches;
  }

  /* ========================================================================
     Reglas de negocio
     ======================================================================== */

  function calcPrice(entryAt, exitAt, type, rates = state.rates) {
    const entryMs = new Date(entryAt).getTime();
    const exitMs = new Date(exitAt).getTime();
    const diffMs = Math.max(0, exitMs - entryMs);
    const totalMinutes = Math.floor(diffMs / 60000);
    const units = Math.max(1, Math.ceil(totalMinutes / 60));
    const rate = Math.max(0, Number(rates[type]) || 0);
    return { totalMinutes, units, rate, total: units * rate };
  }

  function revenueParts(record) {
    const payment = record.payment || {};
    const total = Number(record.pricing && record.pricing.total) || 0;

    if (payment.method === 'transferencia') {
      return { cash: 0, transfer: total, validation: 0 };
    }
    if (payment.method === 'validacion') {
      const validation = Math.min(total, Math.max(0, Number(payment.validationAmount) || 0));
      return { cash: total - validation, transfer: 0, validation };
    }
    return { cash: total, transfer: 0, validation: 0 };
  }

  function summarize(records) {
    const summary = { total: 0, cash: 0, transfer: 0, validation: 0, validationCount: 0, count: records.length, average: 0 };
    records.forEach((record) => {
      const part = revenueParts(record);
      summary.total += Number(record.pricing.total) || 0;
      summary.cash += part.cash;
      summary.transfer += part.transfer;
      summary.validation += part.validation;
      if (record.payment.method === 'validacion') summary.validationCount += 1;
    });
    summary.average = records.length ? Math.round(summary.total / records.length) : 0;
    return summary;
  }

  function validateOperator(operator) {
    const errors = {};
    const rawName = String(operator && operator.name ? operator.name : '').trim().replace(/\s+/g, ' ');
    const nameParts = rawName ? rawName.split(' ') : [];
    const docType = operator && DOC_TYPES[operator.docType] ? operator.docType : 'CC';
    const config = DOC_TYPES[docType];
    const docNumber = sanitizeDocInput(docType, operator && operator.docNumber ? operator.docNumber : '');

    if (!rawName) {
      errors.name = 'Escribe el nombre completo de quien registra.';
    } else if (nameParts.length < 2 || nameParts.some((part) => part.length < 2) || rawName.length < 5) {
      errors.name = 'Escribe nombre y apellido (mínimo dos palabras).';
    }

    if (config.mode === 'digits') {
      if (!/^\d{5,12}$/.test(docNumber)) {
        errors.docNumber = 'Ingresa un número de documento válido (5 a 12 dígitos).';
      }
    } else if (!/^[A-Z0-9]{5,20}$/.test(docNumber)) {
      errors.docNumber = 'Ingresa un número de pasaporte válido (5 a 20 letras o números).';
    }

    return {
      errors,
      cleaned: { name: rawName, docType, docNumber }
    };
  }

  /* ========================================================================
     Estado y datos de ejemplo
     ======================================================================== */

  let storageOK = true;
  let state;
  let ui;
  let entryType = 'carro';
  let entryTimeDirty = false;
  let toastTimer = null;

  function seedState(now = new Date()) {
    const dayStartMs = startOfDay(now).getTime();
    const currentMinuteMs = Math.floor(now.getTime() / 60000) * 60000;

    const clampToToday = (ms) => new Date(Math.max(dayStartMs, Math.min(currentMinuteMs, Math.floor(ms / 60000) * 60000)));
    const ago = (minutes) => clampToToday(now.getTime() - minutes * 60000);
    const rates = { ...DEFAULT_RATES };

    const laura = { name: 'Laura Gómez', docType: 'CC', docNumber: '1020334556' };
    const andres = { name: 'Andrés Salazar', docType: 'CC', docNumber: '1032456789' };
    const valentina = { name: 'Valentina Ríos', docType: 'CE', docNumber: '512345' };
    const camilo = { name: 'Camilo Restrepo', docType: 'CC', docNumber: '1017234890' };

    const active = [
      {
        id: makeId(),
        plate: 'NRT905',
        type: 'camioneta',
        entryAt: ago(306).toISOString(),
        operator: { ...laura }
      },
      {
        id: makeId(),
        plate: 'PXT318',
        type: 'carro',
        entryAt: ago(222).toISOString(),
        operator: { ...laura }
      },
      {
        id: makeId(),
        plate: 'KLM482',
        type: 'carro',
        entryAt: ago(138).toISOString(),
        operator: { ...andres }
      },
      {
        id: makeId(),
        plate: 'JHG27D',
        type: 'moto',
        entryAt: ago(47).toISOString(),
        operator: { ...valentina }
      }
    ];

    const history = [];

    function addSeedRecord({ plate, type, entryOperator, exitOperator, stayMinutes, exitAgoMinutes, method, validationShare = 0, entity = '' }) {
      const exitAt = ago(exitAgoMinutes);
      const entryMs = Math.max(dayStartMs, Math.min(exitAt.getTime(), Math.floor((exitAt.getTime() - stayMinutes * 60000) / 60000) * 60000));
      const entryAt = new Date(entryMs);
      const pricing = calcPrice(entryAt, exitAt, type, rates);
      let payment;

      if (method === 'validacion') {
        const validationAmount = Math.min(pricing.total, Math.max(1, validationShare || pricing.total));
        payment = {
          method: 'validacion',
          validationAmount,
          cashAmount: pricing.total - validationAmount,
          entity
        };
      } else {
        payment = { method };
      }

      history.push({
        id: makeId(),
        plate,
        type,
        entryAt: entryAt.toISOString(),
        exitAt: exitAt.toISOString(),
        entryOperator: { ...entryOperator },
        exitOperator: { ...exitOperator },
        payment,
        pricing
      });
    }

    addSeedRecord({
      plate: 'RQT83C', type: 'moto',
      entryOperator: valentina, exitOperator: laura,
      stayMinutes: 72, exitAgoMinutes: 25, method: 'efectivo'
    });
    addSeedRecord({
      plate: 'HBD720', type: 'carro',
      entryOperator: laura, exitOperator: laura,
      stayMinutes: 225, exitAgoMinutes: 78, method: 'validacion',
      validationShare: 15000, entity: 'Clínica San Rafael'
    });
    addSeedRecord({
      plate: 'LKM119', type: 'carro',
      entryOperator: andres, exitOperator: laura,
      stayMinutes: 48, exitAgoMinutes: 125, method: 'transferencia'
    });
    addSeedRecord({
      plate: 'GTR604', type: 'camioneta',
      entryOperator: camilo, exitOperator: andres,
      stayMinutes: 260, exitAgoMinutes: 190, method: 'validacion',
      validationShare: 30000, entity: 'Centro Comercial Plaza Norte'
    });
    addSeedRecord({
      plate: 'TQS410', type: 'camion',
      entryOperator: camilo, exitOperator: camilo,
      stayMinutes: 125, exitAgoMinutes: 280, method: 'efectivo'
    });
    addSeedRecord({
      plate: 'CJZ552', type: 'carro',
      entryOperator: valentina, exitOperator: laura,
      stayMinutes: 61, exitAgoMinutes: 335, method: 'validacion',
      validationShare: 6000, entity: 'Restaurante El Fogón'
    });

    return {
      version: VERSION,
      day: dateKey(now),
      seededAt: now.toISOString(),
      rates,
      active,
      history,
      lastOperator: { ...laura }
    };
  }

  function loadState() {
    const now = new Date();
    try {
      const raw = window.localStorage.getItem(STORAGE_KEY);
      if (raw) {
        const saved = JSON.parse(raw);
        const ratesAreValid = saved && saved.rates && TYPE_ORDER.every((type) => Number.isFinite(Number(saved.rates[type])));
        if (saved && saved.version === VERSION && saved.day === dateKey(now) && ratesAreValid && Array.isArray(saved.active) && Array.isArray(saved.history)) {
          return saved;
        }
      }
    } catch (error) {
      storageOK = false;
    }

    const fresh = seedState(now);
    try {
      window.localStorage.setItem(STORAGE_KEY, JSON.stringify(fresh));
    } catch (error) {
      storageOK = false;
    }
    return fresh;
  }

  function persist() {
    try {
      window.localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
    } catch (error) {
      storageOK = false;
    }
  }

  function todayRecords(now = new Date()) {
    const key = dateKey(now);
    return state.history
      .filter((record) => dateKey(new Date(record.exitAt)) === key)
      .sort((a, b) => new Date(b.exitAt).getTime() - new Date(a.exitAt).getTime());
  }

  function activeSorted() {
    return [...state.active].sort((a, b) => new Date(a.entryAt).getTime() - new Date(b.entryAt).getTime());
  }

  function getActive(id) {
    return state.active.find((entry) => entry.id === id) || null;
  }

  function formatDayTitle(date) {
    const raw = formatLongDate(date);
    return raw.charAt(0).toUpperCase() + raw.slice(1);
  }

  /* ========================================================================
     Estado de interfaz
     ======================================================================== */

  state = loadState();

  ui = {
    view: 'garita',
    mobileTab: 'entrada',
    selectedId: null,
    payment: 'efectivo',
    exitTimeValue: '',
    exitTimeDirty: false,
    validationAmount: '',
    validationTouched: false,
    validationEntity: '',
    exitOp: { name: '', docType: 'CC', docNumber: '' },
    exitOpOpen: true,
    success: null,
    historyFilter: 'todos',
    historySearch: ''
  };

  /* ========================================================================
     Render
     ======================================================================== */

  function renderDates() {
    const now = new Date();
    setText('garitaDate', formatDayTitle(now));
    setText('historyDate', formatDayTitle(now));
    setText('topDate', formatShortDate(now));
  }

  function renderNavCounts() {
    const activeCount = state.active.length;
    setText('activeCount', activeCount);
    setText('mobileActiveCount', activeCount);
    setText('navHistoryCount', todayRecords().length);
  }

  function renderEntryRates() {
    $$('[data-rate-label]').forEach((node) => {
      const type = node.dataset.rateLabel;
      node.textContent = `${formatCOPCompact(state.rates[type])}/h`;
    });
  }

  function renderActiveList() {
    const list = byId('activeList');
    const activeEntries = activeSorted();
    const hint = byId('patioHint');
    if (hint) {
      hint.textContent = activeEntries.length
        ? 'Elige un vehículo para calcular y cobrar su salida.'
        : 'No hay vehículos dentro. Registra una entrada para comenzar.';
    }

    if (!activeEntries.length) {
      list.innerHTML = `
        <div class="patio-empty">
          <span class="patio-empty__icon">${icon('car')}</span>
          <h3>El patio está vacío</h3>
          <p>Registra una entrada y el vehículo aparecerá aquí para calcular y cobrar su salida.</p>
          <button type="button" class="btn btn--outline btn--sm" data-action="go-entry">
            ${icon('arrow-left')} Registrar entrada
          </button>
        </div>`;
      return;
    }

    const now = Date.now();
    list.innerHTML = activeEntries.map((entry) => {
      const type = TYPES[entry.type];
      const selected = entry.id === ui.selectedId;
      const entryMs = new Date(entry.entryAt).getTime();
      const elapsed = Math.max(0, Math.floor((now - entryMs) / 60000));

      return `
        <button type="button" class="stay-ticket${selected ? ' is-selected' : ''}" data-active-id="${escapeHtml(entry.id)}" aria-pressed="${selected}">
          <span class="stay-ticket__icon">${icon(type.icon)}</span>
          <span class="stay-ticket__main">
            <span class="stay-ticket__top">
              <strong class="plate">${escapeHtml(formatPlate(entry.plate))}</strong>
              <span class="stay-ticket__type">${escapeHtml(type.label)}</span>
            </span>
            <span class="stay-ticket__meta">
              <span>${icon('clock')}Entró ${formatTime(new Date(entry.entryAt))}</span>
              <span>${icon('hourglass-medium')}Lleva <strong class="stay-ticket__elapsed" data-entry-ms="${entryMs}">${formatDuration(elapsed)}</strong></span>
            </span>
          </span>
          <span class="stay-ticket__action">
            <span class="stay-ticket__rate">${escapeHtml(formatCOPCompact(state.rates[entry.type]))}/h</span>
            <span class="stay-ticket__cta">${selected ? 'Cobrando' : 'Cobrar'} ${icon('arrow-right')}</span>
          </span>
        </button>`;
    }).join('');
  }

  function currentCheckout(active) {
    const now = new Date();
    const exitAt = combineTodayWithTime(ui.exitTimeValue, now);
    let error = '';

    if (!exitAt) {
      error = 'Ingresa una hora de salida válida.';
    } else {
      const entryMs = new Date(active.entryAt).getTime();
      const exitMs = exitAt.getTime();
      if (exitMs < entryMs) {
        error = 'La salida no puede ser anterior a la hora de entrada.';
      } else if (exitMs > now.getTime() + FUTURE_TOLERANCE_MS) {
        error = 'La salida no puede estar en el futuro.';
      }
    }

    const price = exitAt && !error
      ? calcPrice(active.entryAt, exitAt, active.type)
      : calcPrice(active.entryAt, active.entryAt, active.type);

    return { exitAt, error, price };
  }

  function syncValidationForTotal(total) {
    if (ui.payment !== 'validacion') return;
    if (!ui.validationTouched) {
      ui.validationAmount = String(total);
      return;
    }
    const numeric = parseInt(String(ui.validationAmount ?? '').replace(/\D/g, ''), 10);
    if (Number.isFinite(numeric) && numeric > total) {
      ui.validationAmount = String(total);
    }
  }

  function docOptions(selectedValue) {
    return Object.keys(DOC_TYPES).map((value) => (
      `<option value="${value}"${value === selectedValue ? ' selected' : ''}>${DOC_TYPES[value].short}</option>`
    )).join('');
  }

  function checkoutEmptyTemplate() {
    const noActive = state.active.length === 0;
    const rateRows = TYPE_ORDER.map((type) => `
      <div class="rate-mini__row">
        <span>${icon(TYPES[type].icon)}${escapeHtml(TYPES[type].label)}</span>
        <strong>${escapeHtml(formatCOPCompact(state.rates[type]))}/h</strong>
      </div>`).join('');

    return `
      <div class="checkout-empty">
        <div class="empty-ticket" aria-hidden="true">
          <span class="empty-ticket__stub">${icon(noActive ? 'car' : 'ticket')}</span>
          <span class="empty-ticket__lines">
            <span class="empty-ticket__line"></span>
            <span class="empty-ticket__line empty-ticket__line--short"></span>
          </span>
        </div>
        <h3>${noActive ? 'No hay vehículos en el patio' : 'Elige un vehículo del patio'}</h3>
        <p>${noActive ? 'Registra una entrada para empezar a calcular salidas.' : 'Al seleccionarlo calculamos el tiempo transcurrido y el valor según la tarifa.'}</p>
        <div class="rate-mini">
          <p class="rate-mini__title">Tarifas vigentes · por hora o fracción</p>
          ${rateRows}
        </div>
      </div>`;
  }

  function checkoutFormTemplate(active) {
    const type = TYPES[active.type];
    const calc = currentCheckout(active);
    const invalid = Boolean(calc.error);
    const total = calc.price.total;
    const method = ui.payment;

    if (method === 'validacion' && !invalid) syncValidationForTotal(total);

    const valRaw = String(ui.validationAmount ?? '').replace(/\D/g, '');
    const valNum = valRaw === '' ? NaN : parseInt(valRaw, 10);
    let valError = '';

    if (method === 'validacion' && !invalid) {
      if (!Number.isFinite(valNum) || valNum < 1) {
        valError = 'Ingresa un valor mayor a $0.';
      } else if (valNum > total) {
        valError = `La validación no puede superar el total (${formatCOP(total)}).`;
      }
    }

    const valCash = (!invalid && !valError && Number.isFinite(valNum)) ? total - valNum : null;
    const docConfig = DOC_TYPES[ui.exitOp.docType] || DOC_TYPES.CC;

    const payButtons = PAYMENT_METHODS.map((paymentMethod) => `
      <button type="button" class="payopt${paymentMethod === method ? ' is-selected' : ''}" aria-pressed="${paymentMethod === method}" data-payment="${paymentMethod}">${PAYMENT_LABELS[paymentMethod]}</button>
    `).join('');

    return `
      <form id="checkoutForm" class="checkout-form" novalidate>
        <div class="co-vehicle">
          <div class="co-vehicle__id">
            <span class="co-label">Vehículo en cobro</span>
            <strong class="plate plate--xl">${escapeHtml(formatPlate(active.plate))}</strong>
          </div>
          <span class="vehicle-tag">${icon(type.icon)}${escapeHtml(type.label)}</span>
        </div>

        <div class="co-times">
          <div class="co-time">
            <span class="co-label">Entrada</span>
            <strong class="co-time__value">${formatTime(new Date(active.entryAt))}</strong>
          </div>
          <span class="co-times__arrow" aria-hidden="true">${icon('arrow-right')}</span>
          <div class="co-time">
            <label class="co-label" for="exitTime">Salida</label>
            <input class="input input--time" type="time" id="exitTime" name="exitTime" step="60" value="${escapeHtml(ui.exitTimeValue)}" required${invalid ? ' aria-invalid="true"' : ''} aria-describedby="exitTimeErr">
          </div>
        </div>
        <p class="field__error" id="exitTimeErr" ${invalid ? '' : 'hidden'}>${invalid ? escapeHtml(calc.error) : ''}</p>

        <div class="calc">
          <div class="calc__row">
            <span>Tiempo en patio</span>
            <strong id="calcDuration">${invalid ? '—' : escapeHtml(formatDuration(calc.price.totalMinutes))}</strong>
          </div>
          <div class="calc__row">
            <span>Tarifa <span class="calc__sub">${escapeHtml(type.label)} · por hora o fracción</span></span>
            <strong id="calcRate">${invalid ? '—' : escapeHtml(formatCOPCompact(calc.price.rate) + '/h')}</strong>
          </div>
          <div class="calc__row">
            <span>Tiempo facturable <span class="calc__sub">se redondea hacia arriba</span></span>
            <strong id="calcUnits">${invalid ? '—' : `${calc.price.units} h`}</strong>
          </div>
        </div>

        <div class="perf" aria-hidden="true"></div>

        <div class="co-total" aria-live="polite">
          <span>Total a cobrar</span>
          <strong id="calcTotal">${invalid ? '—' : escapeHtml(formatCOP(total))}</strong>
        </div>

        <fieldset class="pay-block">
          <legend class="co-label">Forma de pago</legend>
          <div class="paymethods" role="group" aria-label="Forma de pago">
            ${payButtons}
          </div>
        </fieldset>

        <div class="validation-box" id="validationBox" ${method === 'validacion' ? '' : 'hidden'}>
          <div class="field">
            <label for="valEntity">Entidad que valida <span class="optional">(opcional)</span></label>
            <input class="input" type="text" id="valEntity" name="valEntity" maxlength="48" autocomplete="off" placeholder="Ej. Clínica del Norte" value="${escapeHtml(ui.validationEntity)}">
          </div>
          <div class="field-row">
            <div class="field">
              <label for="valAmount">Ingreso por validación</label>
              <div class="money-input${valError ? ' is-invalid' : ''}">
                <span class="money-input__prefix" aria-hidden="true">$</span>
                <input type="text" id="valAmount" name="valAmount" inputmode="numeric" autocomplete="off" maxlength="9" value="${escapeHtml(valRaw)}" aria-describedby="valAmountErr validationHint"${valError ? ' aria-invalid="true"' : ''}>
              </div>
            </div>
            <div class="field">
              <span class="label">Paga el cliente</span>
              <output class="cashout" id="valCash">${valCash === null ? '—' : escapeHtml(formatCOP(valCash))}</output>
            </div>
          </div>
          <p class="field__hint" id="validationHint">Si la validación cubre solo una parte, el resto se cobra en efectivo.</p>
          <p class="field__error" id="valAmountErr" ${valError ? '' : 'hidden'}>${escapeHtml(valError)}</p>
        </div>

        <div class="exit-operator">
          <div class="exit-operator__summary">
            <div>
              <span class="co-label">Registra la salida</span>
              <strong id="exitOpSummary">${escapeHtml(operatorSummary(ui.exitOp))}</strong>
            </div>
            <button type="button" class="btn btn--quiet btn--sm" id="toggleExitOp" aria-expanded="${ui.exitOpOpen}" aria-controls="exitOpFields">${ui.exitOpOpen ? 'Ocultar' : 'Cambiar'}</button>
          </div>
          <div class="exit-operator__fields" id="exitOpFields" ${ui.exitOpOpen ? '' : 'hidden'}>
            <div class="field">
              <label for="exitOpName">Nombre completo</label>
              <input class="input" type="text" id="exitOpName" name="exitOpName" autocomplete="name" placeholder="Ej. Laura Gómez" value="${escapeHtml(ui.exitOp.name)}" aria-describedby="exitOpNameErr">
              <p class="field__error" id="exitOpNameErr" hidden></p>
            </div>
            <div class="field-row">
              <div class="field">
                <label for="exitOpDocType">Tipo de documento</label>
                <div class="select-wrap">
                  <select id="exitOpDocType" name="exitOpDocType">${docOptions(ui.exitOp.docType)}</select>
                  ${icon('caret-down')}
                </div>
              </div>
              <div class="field">
                <label for="exitOpDocNum" id="exitOpDocNumLabel">${escapeHtml(docConfig.field)}</label>
                <input class="input" type="text" id="exitOpDocNum" name="exitOpDocNum" inputmode="${docConfig.mode === 'digits' ? 'numeric' : 'text'}" autocomplete="off" maxlength="20" placeholder="${escapeHtml(docConfig.placeholder)}" value="${escapeHtml(ui.exitOp.docNumber)}" aria-describedby="exitOpDocNumErr">
                <p class="field__error" id="exitOpDocNumErr" hidden></p>
              </div>
            </div>
          </div>
        </div>

        <button type="submit" class="btn btn--primary btn--block" id="confirmExit"${invalid ? ' disabled' : ''}>
          ${icon('sign-out')}
          <span>Confirmar salida</span>
          ${icon('arrow-right', 'ico--end')}
        </button>
      </form>`;
  }

  function successTemplate(record) {
    const type = TYPES[record.type];
    const payment = record.payment;
    let paymentLines = '';

    if (payment.method === 'validacion') {
      const entity = payment.entity ? ` · ${escapeHtml(payment.entity)}` : '';
      paymentLines += `<div class="rline"><span>Validación${entity}</span><strong>${escapeHtml(formatCOP(payment.validationAmount))}</strong></div>`;
      if (payment.cashAmount > 0) {
        paymentLines += `<div class="rline"><span>Efectivo</span><strong>${escapeHtml(formatCOP(payment.cashAmount))}</strong></div>`;
      }
    } else {
      paymentLines += `<div class="rline"><span>Pago</span><strong>${escapeHtml(PAYMENT_LABELS[payment.method])}</strong></div>`;
    }

    return `
      <div class="checkout-success">
        <div class="success-stamp">${icon('seal-check')} Salida registrada</div>
        <p class="co-label">Vehículo entregado</p>
        <strong class="plate plate--xl">${escapeHtml(formatPlate(record.plate))}</strong>
        <p class="success-meta">${escapeHtml(type.label)} · ${escapeHtml(formatDuration(record.pricing.totalMinutes))} en patio</p>
        <div class="success-card" aria-live="polite">
          <div class="rline"><span>Total cobrado</span><strong>${escapeHtml(formatCOP(record.pricing.total))}</strong></div>
          ${paymentLines}
          <div class="rline"><span>Recibió</span><strong>${escapeHtml(record.exitOperator.name)}</strong></div>
        </div>
        ${state.active.length ? `<button type="button" class="btn btn--primary btn--block" id="nextCheckout">Seguir cobrando ${icon('arrow-right', 'ico--end')}</button>` : ''}
        <button type="button" class="btn btn--quiet btn--block" id="successNewEntry">Registrar nueva entrada</button>
      </div>`;
  }

  function renderCheckout() {
    const body = byId('checkoutBody');
    const clearButton = byId('clearSelection');

    if (ui.success) {
      clearButton.hidden = true;
      body.innerHTML = successTemplate(ui.success);
      return;
    }

    const active = getActive(ui.selectedId);
    if (!active) {
      ui.selectedId = null;
      clearButton.hidden = true;
      body.innerHTML = checkoutEmptyTemplate();
      return;
    }

    clearButton.hidden = false;
    body.innerHTML = checkoutFormTemplate(active);
  }

  function paymentSplitText(record) {
    if (record.payment.method !== 'validacion') return '';
    const cash = Number(record.payment.cashAmount) || 0;
    if (cash > 0) return `Validó ${formatCOP(record.payment.validationAmount)}`;
    return 'Cubre el 100%';
  }

  function renderHistoryTable(records = todayRecords()) {
    const wrap = byId('historyTableWrap');
    const empty = byId('historyEmpty');
    const tbody = byId('historyBody');
    const cards = byId('historyCards');
    const countLabel = byId('historyCountLabel');
    const footHint = byId('historyFootHint');

    const query = ui.historySearch.toUpperCase().replace(/[^A-Z0-9]/g, '');
    const filtered = records.filter((record) => {
      const matchesMethod = ui.historyFilter === 'todos' || record.payment.method === ui.historyFilter;
      const matchesQuery = !query || record.plate.toUpperCase().includes(query);
      return matchesMethod && matchesQuery;
    });

    const hasFilters = ui.historyFilter !== 'todos' || Boolean(query);

    if (!filtered.length) {
      wrap.hidden = true;
      empty.hidden = false;

      const noRecords = records.length === 0;
      setText('historyEmptyTitle', noRecords ? 'Aún no hay salidas cobradas hoy' : 'Sin resultados');
      setText(
        'historyEmptyText',
        noRecords
          ? 'Cuando confirmes el primer cobro, aparecerá aquí con su tiempo, valor y forma de pago.'
          : 'No hay movimientos que coincidan con la búsqueda o el filtro. Prueba con otra placa.'
      );

      const action = byId('historyEmptyAction');
      action.dataset.emptyAction = noRecords ? 'go-garita' : 'clear-filters';
      action.innerHTML = noRecords
        ? `Ir a la garita ${icon('arrow-right', 'ico--end')}`
        : `Limpiar filtros ${icon('x')}`;
      byId('historyEmptyIcon').innerHTML = icon(noRecords ? 'receipt' : 'magnifying-glass');

      countLabel.textContent = noRecords
        ? '0 movimientos'
        : `0 de ${records.length} ${records.length === 1 ? 'movimiento' : 'movimientos'}`;
      footHint.hidden = true;
      return;
    }

    wrap.hidden = false;
    empty.hidden = true;
    footHint.hidden = false;

    tbody.innerHTML = filtered.map((record) => {
      const type = TYPES[record.type];
      const split = paymentSplitText(record);
      return `
        <tr class="history-row" data-history-id="${escapeHtml(record.id)}">
          <td><strong class="plate plate--sm">${escapeHtml(formatPlate(record.plate))}</strong></td>
          <td><span class="vehicle-cell">${icon(type.icon)}${escapeHtml(type.label)}</span></td>
          <td><span class="time-cell">${formatTime(new Date(record.entryAt))}</span></td>
          <td><span class="time-cell">${formatTime(new Date(record.exitAt))}</span></td>
          <td>${escapeHtml(formatDuration(record.pricing.totalMinutes))}</td>
          <td class="num"><span class="value-cell">${escapeHtml(formatCOP(record.pricing.total))}</span></td>
          <td>
            <span class="pay-cell">
              <span class="pay-badge pay-badge--${escapeHtml(record.payment.method)}">${icon(PAYMENT_ICONS[record.payment.method])}${escapeHtml(PAYMENT_LABELS[record.payment.method])}</span>
              ${split ? `<small class="pay-split">${escapeHtml(split)}</small>` : ''}
            </span>
          </td>
          <td>
            <button type="button" class="rowaction__btn" data-history-id="${escapeHtml(record.id)}" aria-label="Ver comprobante de ${escapeHtml(formatPlate(record.plate))}" title="Ver comprobante">
              ${icon('arrow-up-right')}
            </button>
          </td>
        </tr>`;
    }).join('');

    cards.innerHTML = filtered.map((record) => {
      const type = TYPES[record.type];
      return `
        <button type="button" class="history-card" data-history-id="${escapeHtml(record.id)}" title="Ver comprobante">
          <span class="history-card__main">
            <span class="history-card__plate-row">
              <strong class="plate plate--sm">${escapeHtml(formatPlate(record.plate))}</strong>
              <span class="history-card__type">${icon(type.icon)}${escapeHtml(type.label)}</span>
            </span>
            <span class="history-card__meta">
              <span>Entrada <strong>${formatTime(new Date(record.entryAt))}</strong></span>
              <span>Salida <strong>${formatTime(new Date(record.exitAt))}</strong></span>
              <span><strong>${escapeHtml(formatDuration(record.pricing.totalMinutes))}</strong></span>
            </span>
          </span>
          <span class="history-card__value">
            <strong>${escapeHtml(formatCOP(record.pricing.total))}</strong>
            <span class="pay-badge pay-badge--${escapeHtml(record.payment.method)}">${icon(PAYMENT_ICONS[record.payment.method])}${escapeHtml(PAYMENT_LABELS[record.payment.method])}</span>
          </span>
        </button>`;
    }).join('');

    countLabel.textContent = hasFilters
      ? `Mostrando ${filtered.length} de ${records.length} ${records.length === 1 ? 'movimiento' : 'movimientos'}`
      : `${records.length} ${records.length === 1 ? 'movimiento' : 'movimientos'}`;
  }

  function renderHistory() {
    const records = todayRecords();
    const summary = summarize(records);

    setText('grandTotal', formatNumber(summary.total));
    setText('closedCount', summary.count);
    setText('avgTicket', formatCOP(summary.average));
    setText('openCount', state.active.length);

    const now = new Date();
    const openEstimate = activeSorted().reduce((accumulator, entry) => accumulator + calcPrice(entry.entryAt, now, entry.type).total, 0);
    setText('openEstimate', formatCOP(openEstimate));

    setText('cashTotal', formatCOP(summary.cash));
    setText('transferTotal', formatCOP(summary.transfer));
    setText('validationTotal', formatCOP(summary.validation));
    setText('validationCount', summary.validationCount);
    setText('ledgerGrandTotal', formatCOP(summary.total));

    const note = byId('validationNote');
    if (summary.validationCount > 0) {
      note.innerHTML = `Incluye <strong>${escapeHtml(formatCOP(summary.validation))}</strong> ingresados por <strong>${summary.validationCount} ${summary.validationCount === 1 ? 'validación' : 'validaciones'}</strong>.`;
    } else {
      note.textContent = 'Hoy no se registraron ingresos por validaciones.';
    }

    const exportButton = byId('exportCsv');
    exportButton.disabled = records.length === 0;

    renderHistoryTable(records);
  }

  function renderAll() {
    renderDates();
    renderEntryRates();
    renderActiveList();
    renderCheckout();
    renderHistory();
    renderNavCounts();
  }

  /* ========================================================================
     Navegacion y estados de vista
     ======================================================================== */

  function applyView() {
    byId('view-garita').hidden = ui.view !== 'garita';
    byId('view-historial').hidden = ui.view !== 'historial';

    $$('.navlink').forEach((button) => {
      const isActive = button.dataset.viewLink === ui.view;
      button.classList.toggle('is-active', isActive);
      if (isActive) button.setAttribute('aria-current', 'page');
      else button.removeAttribute('aria-current');
    });

    $$('.mobilenav__item[data-view-link]').forEach((button) => {
      const isActive = button.dataset.viewLink === ui.view;
      button.classList.toggle('is-active', isActive);
      if (isActive) button.setAttribute('aria-current', 'page');
      else button.removeAttribute('aria-current');
    });

    document.title = ui.view === 'historial'
      ? 'Historial del día · Garita'
      : 'Garita · Control de parqueadero';
  }

  function setView(view) {
    if (view !== 'garita' && view !== 'historial') return;

    if (ui.view === view) {
      window.scrollTo(0, 0);
      return;
    }

    ui.view = view;
    applyView();
    if (view === 'historial') renderHistory();
    try {
      window.history.replaceState(null, '', `#${view}`);
    } catch (error) {
      /* file:// en algunos navegadores puede bloquear replaceState; la vista ya cambió. */
    }
    window.scrollTo(0, 0);
  }

  function setMobileTab(tab, { scroll = false } = {}) {
    if (tab !== 'entrada' && tab !== 'salida') return;
    ui.mobileTab = tab;
    byId('workspace').dataset.mobile = tab;

    [byId('tabEntrada'), byId('tabSalida')].forEach((button) => {
      const isActive = button.dataset.mobileTab === tab;
      button.classList.toggle('is-active', isActive);
      button.setAttribute('aria-selected', String(isActive));
      button.tabIndex = isActive ? 0 : -1;
    });

    if (scroll && isNarrowLayout()) {
      byId('workspace').scrollIntoView({
        behavior: prefersReducedMotion() ? 'auto' : 'smooth',
        block: 'start'
      });
    }
  }

  function scrollToCheckout() {
    const panel = byId('checkoutPanel');
    panel.scrollIntoView({
      behavior: prefersReducedMotion() ? 'auto' : 'smooth',
      block: 'start'
    });
  }

  function focusCheckout() {
    if (isNarrowLayout()) scrollToCheckout();
    byId('checkoutTitle').focus({ preventScroll: true });
  }

  function goToEntry() {
    setMobileTab('entrada');
    const entryPanel = byId('entryPanel');
    const plateInput = byId('entryPlate');

    if (isNarrowLayout()) {
      entryPanel.scrollIntoView({
        behavior: prefersReducedMotion() ? 'auto' : 'smooth',
        block: 'start'
      });
      plateInput.focus({ preventScroll: true });
    } else {
      plateInput.focus();
    }
  }

  /* ========================================================================
     Seleccion y cobro
     ======================================================================== */

  function prepareSelection(id) {
    const active = getActive(id);
    if (!active) return;

    ui.selectedId = id;
    ui.success = null;
    ui.payment = 'efectivo';
    ui.exitTimeValue = toTimeInput(new Date());
    ui.exitTimeDirty = false;
    ui.validationAmount = '';
    ui.validationTouched = false;
    ui.validationEntity = '';
    ui.exitOp = state.lastOperator
      ? { ...state.lastOperator }
      : { name: '', docType: 'CC', docNumber: '' };
    ui.exitOpOpen = !(state.lastOperator && state.lastOperator.name && state.lastOperator.docNumber);
  }

  function selectActive(id, { focus = false } = {}) {
    if (!getActive(id)) return;
    prepareSelection(id);
    renderActiveList();
    renderCheckout();
    if (focus) focusCheckout();
  }

  function clearCheckout() {
    if (!ui.selectedId && !ui.success) return;
    ui.selectedId = null;
    ui.success = null;
    renderActiveList();
    renderCheckout();
    byId('checkoutTitle').focus({ preventScroll: true });
  }

  function updateValidationUI(total, invalidCalc = false) {
    const box = byId('validationBox');
    if (!box || box.hidden) return;

    const valueInput = byId('valAmount');
    const errorNode = byId('valAmountErr');
    const cashOutput = byId('valCash');
    const raw = String(ui.validationAmount ?? '').replace(/\D/g, '');
    const numeric = raw === '' ? NaN : parseInt(raw, 10);
    let error = '';

    if (!invalidCalc) {
      if (!Number.isFinite(numeric) || numeric < 1) {
        error = 'Ingresa un valor mayor a $0.';
      } else if (numeric > total) {
        error = `La validación no puede superar el total (${formatCOP(total)}).`;
      }
    }

    setError(valueInput, errorNode, error);
    if (cashOutput) {
      cashOutput.textContent = (invalidCalc || error || !Number.isFinite(numeric))
        ? '—'
        : formatCOP(total - numeric);
    }
  }

  function updateCheckoutCalc() {
    const active = getActive(ui.selectedId);
    if (!active) return;

    const exitInput = byId('exitTime');
    if (exitInput) ui.exitTimeValue = exitInput.value;

    const calc = currentCheckout(active);
    const invalid = Boolean(calc.error);
    const total = calc.price.total;

    const errorNode = byId('exitTimeErr');
    if (errorNode) {
      errorNode.textContent = calc.error;
      errorNode.hidden = !invalid;
    }
    if (exitInput) {
      if (invalid) exitInput.setAttribute('aria-invalid', 'true');
      else exitInput.removeAttribute('aria-invalid');
    }

    setText('calcDuration', invalid ? '—' : formatDuration(calc.price.totalMinutes));
    setText('calcRate', invalid ? '—' : `${formatCOPCompact(calc.price.rate)}/h`);
    setText('calcUnits', invalid ? '—' : `${calc.price.units} h`);
    setText('calcTotal', invalid ? '—' : formatCOP(total));

    const confirmButton = byId('confirmExit');
    if (confirmButton) confirmButton.disabled = invalid;

    if (ui.payment === 'validacion') {
      if (!invalid) {
        syncValidationForTotal(total);
        const valInput = byId('valAmount');
        if (valInput) valInput.value = String(ui.validationAmount ?? '').replace(/\D/g, '');
        updateValidationUI(total, false);
      } else {
        updateValidationUI(0, true);
      }
    }
  }

  function setPayment(method) {
    if (!PAYMENT_LABELS[method]) return;
    ui.payment = method;

    $$('.payopt', byId('checkoutPanel')).forEach((button) => {
      const isSelected = button.dataset.payment === method;
      button.classList.toggle('is-selected', isSelected);
      button.setAttribute('aria-pressed', String(isSelected));
    });

    const box = byId('validationBox');
    const active = getActive(ui.selectedId);
    if (!box || !active) return;

    box.hidden = method !== 'validacion';
    if (method === 'validacion') {
      const calc = currentCheckout(active);
      if (!calc.error) {
        syncValidationForTotal(calc.price.total);
        const valInput = byId('valAmount');
        if (valInput) valInput.value = String(ui.validationAmount ?? '').replace(/\D/g, '');
        updateValidationUI(calc.price.total, false);
      } else {
        updateValidationUI(0, true);
      }
    }
  }

  function toggleExitOperator() {
    ui.exitOpOpen = !ui.exitOpOpen;
    const fields = byId('exitOpFields');
    const button = byId('toggleExitOp');
    if (fields) fields.hidden = !ui.exitOpOpen;
    if (button) {
      button.textContent = ui.exitOpOpen ? 'Ocultar' : 'Cambiar';
      button.setAttribute('aria-expanded', String(ui.exitOpOpen));
    }
    if (ui.exitOpOpen) {
      const nameInput = byId('exitOpName');
      if (nameInput) nameInput.focus();
    }
  }

  function updateExitOpSummary() {
    setText('exitOpSummary', operatorSummary(ui.exitOp));
  }

  /* ========================================================================
     Validacion de campos
     ======================================================================== */

  function setError(input, errorNode, message) {
    if (errorNode) {
      errorNode.textContent = message || '';
      errorNode.hidden = !message;
    }

    if (input) {
      if (message) input.setAttribute('aria-invalid', 'true');
      else input.removeAttribute('aria-invalid');

      const wrapper = input.closest('.money-input');
      if (wrapper) wrapper.classList.toggle('is-invalid', Boolean(message));
    }
  }

  function setOperatorErrors(prefix, errors) {
    const nameInput = byId(`${prefix}Name`);
    const docInput = byId(`${prefix}DocNum`);
    setError(nameInput, byId(`${prefix}NameErr`), errors.name || '');
    setError(docInput, byId(`${prefix}DocNumErr`), errors.docNumber || '');
  }

  function applyOperatorErrors(prefix, errors) {
    setOperatorErrors(prefix, errors);
    if (errors.name) {
      const input = byId(`${prefix}Name`);
      if (input) input.focus();
    } else if (errors.docNumber) {
      const input = byId(`${prefix}DocNum`);
      if (input) input.focus();
    }
  }

  function readOperatorFromDom(prefix) {
    return {
      name: byId(`${prefix}Name`).value,
      docType: byId(`${prefix}DocType`).value,
      docNumber: byId(`${prefix}DocNum`).value
    };
  }

  function applyDocField(prefix, docType, { sanitizeValue = true } = {}) {
    const config = DOC_TYPES[docType] || DOC_TYPES.CC;
    const input = byId(`${prefix}DocNum`);
    const label = byId(`${prefix}DocNumLabel`);
    const errorNode = byId(`${prefix}DocNumErr`);

    if (label) label.textContent = config.field;
    if (input) {
      input.placeholder = config.placeholder;
      input.setAttribute('inputmode', config.mode === 'digits' ? 'numeric' : 'text');
      if (sanitizeValue) input.value = sanitizeDocInput(docType, input.value);
      setError(input, errorNode, '');
    }
  }

  /* ========================================================================
     Acciones de entrada y salida
     ======================================================================== */

  function selectEntryType(type, { focus = false } = {}) {
    if (!TYPES[type]) return;
    entryType = type;
    byId('entryType').value = type;

    $$('#entryTypeGrid .type-option').forEach((button) => {
      const isSelected = button.dataset.type === type;
      button.classList.toggle('is-selected', isSelected);
      button.setAttribute('aria-checked', String(isSelected));
      button.tabIndex = isSelected ? 0 : -1;
      if (isSelected && focus) button.focus();
    });
  }

  function resetEntryFormAfterSubmit() {
    const plateInput = byId('entryPlate');
    const timeInput = byId('entryTime');
    plateInput.value = '';
    timeInput.value = toTimeInput(new Date());
    entryTimeDirty = false;
    setError(plateInput, byId('entryPlateErr'), '');
    setError(timeInput, byId('entryTimeErr'), '');
  }

  function handleEntrySubmit(event) {
    event.preventDefault();

    const nameInput = byId('opName');
    const docTypeInput = byId('opDocType');
    const docNumInput = byId('opDocNum');
    const plateInput = byId('entryPlate');
    const timeInput = byId('entryTime');
    const plateError = byId('entryPlateErr');
    const timeError = byId('entryTimeErr');

    setOperatorErrors('op', {});
    setError(plateInput, plateError, '');
    setError(timeInput, timeError, '');

    const operator = readOperatorFromDom('op');
    const operatorCheck = validateOperator(operator);
    setOperatorErrors('op', operatorCheck.errors);

    let firstInvalid = operatorCheck.errors.name ? nameInput : (operatorCheck.errors.docNumber ? docNumInput : null);

    const plate = normalizePlate(plateInput.value);
    let plateMessage = '';
    if (!plate) {
      plateMessage = 'Escribe la placa del vehículo.';
    } else if (!/^[A-Z0-9]{5,8}$/.test(plate)) {
      plateMessage = 'Placa inválida. Usa entre 5 y 8 letras o números, sin espacios.';
    } else if (state.active.some((entry) => entry.plate === plate)) {
      plateMessage = 'Ya hay un vehículo con esta placa en el patio.';
    }
    if (plateMessage) {
      setError(plateInput, plateError, plateMessage);
      if (!firstInvalid) firstInvalid = plateInput;
    }

    if (!entryTimeDirty) timeInput.value = toTimeInput(new Date());
    const now = new Date();
    const entryAt = combineTodayWithTime(timeInput.value, now);
    let timeMessage = '';
    if (!entryAt) {
      timeMessage = 'Ingresa una hora de entrada válida.';
    } else if (entryAt.getTime() > now.getTime() + FUTURE_TOLERANCE_MS) {
      timeMessage = 'La hora de entrada no puede estar en el futuro.';
    }
    if (timeMessage) {
      setError(timeInput, timeError, timeMessage);
      if (!firstInvalid) firstInvalid = timeInput;
    }

    if (firstInvalid) {
      firstInvalid.focus();
      return;
    }

    const cleanedOperator = operatorCheck.cleaned;
    nameInput.value = cleanedOperator.name;
    docNumInput.value = cleanedOperator.docNumber;
    plateInput.value = plate;

    const newEntry = {
      id: makeId(),
      plate,
      type: entryType,
      entryAt: entryAt.toISOString(),
      operator: { ...cleanedOperator }
    };

    const wasEmpty = state.active.length === 0;
    state.active.push(newEntry);
    state.lastOperator = { ...cleanedOperator };
    persist();

    resetEntryFormAfterSubmit();

    if (wasEmpty) {
      ui.success = null;
      prepareSelection(newEntry.id);
    }

    renderAll();
    showToast(`Entrada registrada · ${formatPlate(plate)} · ${TYPES[entryType].label}`, 'check-circle');
    plateInput.focus();
  }

  function handleExitSubmit(event) {
    event.preventDefault();

    const active = getActive(ui.selectedId);
    if (!active) return;

    const exitInput = byId('exitTime');
    if (exitInput) ui.exitTimeValue = exitInput.value;

    // Si el operador no ajusto la hora, la salida es ahora.
    if (!ui.exitTimeDirty) {
      ui.exitTimeValue = toTimeInput(new Date());
      if (exitInput) exitInput.value = ui.exitTimeValue;
    }

    const calc = currentCheckout(active);

    if (calc.error) {
      updateCheckoutCalc();
      const currentExitInput = byId('exitTime');
      if (currentExitInput) currentExitInput.focus();
      return;
    }

    const total = calc.price.total;
    let payment;

    if (ui.payment === 'validacion') {
      if (!ui.validationTouched) {
        ui.validationAmount = String(total);
        const valInput = byId('valAmount');
        if (valInput) valInput.value = ui.validationAmount;
      }

      const raw = String(ui.validationAmount ?? '').replace(/\D/g, '');
      const numeric = raw === '' ? NaN : parseInt(raw, 10);
      let valMessage = '';

      if (!Number.isFinite(numeric) || numeric < 1) {
        valMessage = 'Ingresa un valor mayor a $0.';
      } else if (numeric > total) {
        valMessage = `La validación no puede superar el total (${formatCOP(total)}).`;
      }

      if (valMessage) {
        updateValidationUI(total, false);
        const valInput = byId('valAmount');
        if (valInput) valInput.focus();
        return;
      }

      payment = {
        method: 'validacion',
        validationAmount: numeric,
        cashAmount: total - numeric,
        entity: (ui.validationEntity || '').trim().replace(/\s+/g, ' ').slice(0, 48)
      };
    } else if (ui.payment === 'transferencia') {
      payment = { method: 'transferencia' };
    } else {
      payment = { method: 'efectivo' };
    }

    const operatorCheck = validateOperator(ui.exitOp);
    if (Object.keys(operatorCheck.errors).length) {
      if (!ui.exitOpOpen) {
        ui.exitOpOpen = true;
        renderCheckout();
      }
      applyOperatorErrors('exitOp', operatorCheck.errors);
      return;
    }

    const record = {
      id: makeId(),
      plate: active.plate,
      type: active.type,
      entryAt: active.entryAt,
      exitAt: calc.exitAt.toISOString(),
      entryOperator: { ...active.operator },
      exitOperator: { ...operatorCheck.cleaned },
      payment,
      pricing: { ...calc.price }
    };

    state.active = state.active.filter((entry) => entry.id !== active.id);
    state.history.push(record);
    state.lastOperator = { ...operatorCheck.cleaned };
    persist();

    ui.success = record;
    ui.selectedId = null;
    ui.payment = 'efectivo';
    ui.validationAmount = '';
    ui.validationTouched = false;
    ui.validationEntity = '';
    ui.exitTimeDirty = false;
    ui.exitOpOpen = false;

    renderAll();
    showToast(`Salida registrada · ${formatPlate(record.plate)} · ${formatCOP(record.pricing.total)}`, 'seal-check');

    const focusTarget = byId('nextCheckout') || byId('successNewEntry');
    if (focusTarget) focusTarget.focus();
  }

  /* ========================================================================
     Historial, comprobante y CSV
     ======================================================================== */

  function updateFilterChips() {
    $$('#historyFilters [data-filter]').forEach((chip) => {
      const isActive = chip.dataset.filter === ui.historyFilter;
      chip.classList.toggle('is-active', isActive);
      chip.setAttribute('aria-pressed', String(isActive));
    });
  }

  function clearHistoryFilters() {
    ui.historyFilter = 'todos';
    ui.historySearch = '';
    byId('historySearch').value = '';
    updateFilterChips();
    renderHistoryTable();
  }

  function receiptHtml(record) {
    const type = TYPES[record.type];
    const payment = record.payment;
    const pricing = record.pricing;
    const exitDate = new Date(record.exitAt);
    const entryDate = new Date(record.entryAt);
    const payRows = [];

    if (payment.method === 'validacion') {
      payRows.push(`<div class="rline"><span>Ingreso por validación</span><strong>${escapeHtml(formatCOP(payment.validationAmount))}</strong></div>`);
      if (payment.entity) {
        payRows.push(`<div class="rline"><span>Entidad que valida</span><strong>${escapeHtml(payment.entity)}</strong></div>`);
      }
      if (payment.cashAmount > 0) {
        payRows.push(`<div class="rline"><span>Efectivo (saldo)</span><strong>${escapeHtml(formatCOP(payment.cashAmount))}</strong></div>`);
      }
    } else {
      payRows.push(`<div class="rline"><span>${escapeHtml(PAYMENT_LABELS[payment.method])}</span><strong>${escapeHtml(formatCOP(pricing.total))}</strong></div>`);
    }

    return `
      <div class="modal__card receipt" role="document">
        <div class="receipt__head">
          <div>
            <p class="modal__eyebrow">Garita · Comprobante</p>
            <h2 id="receiptTitle">Salida cobrada</h2>
          </div>
          <button type="button" class="iconbtn" data-close-receipt aria-label="Cerrar comprobante">
            ${icon('x')}
          </button>
        </div>

        <div class="receipt__plate-row">
          <div>
            <span class="receipt__plate-label">Placa</span>
            <strong class="plate">${escapeHtml(formatPlate(record.plate))}</strong>
          </div>
          <span class="vehicle-tag vehicle-tag--dark">${icon(type.icon)}${escapeHtml(type.label)}</span>
        </div>

        <div class="receipt__grid">
          <div class="receipt__item"><span>Entrada</span><strong>${formatTime(entryDate)} · ${escapeHtml(formatShortDate(entryDate))}</strong></div>
          <div class="receipt__item"><span>Salida</span><strong>${formatTime(exitDate)} · ${escapeHtml(formatShortDate(exitDate))}</strong></div>
          <div class="receipt__item"><span>Tiempo en patio</span><strong>${escapeHtml(formatDuration(pricing.totalMinutes))}</strong></div>
          <div class="receipt__item"><span>Tarifa</span><strong>${escapeHtml(formatCOPCompact(pricing.rate))}/h · ${pricing.units} h o fracción</strong></div>
        </div>

        <div class="receipt__section">
          <h3>Pago</h3>
          ${payRows.join('')}
          <div class="rline rline--total"><span>Total</span><strong>${escapeHtml(formatCOP(pricing.total))}</strong></div>
        </div>

        <div class="receipt__section">
          <h3>Responsables</h3>
          <div class="receipt__ops">
            <div class="receipt__op">
              <span>Registró la entrada</span>
              <strong>${escapeHtml(record.entryOperator.name)}</strong>
              <small>${escapeHtml(formatDocFull(record.entryOperator))}</small>
            </div>
            <div class="receipt__op">
              <span>Registró la salida</span>
              <strong>${escapeHtml(record.exitOperator.name)}</strong>
              <small>${escapeHtml(formatDocFull(record.exitOperator))}</small>
            </div>
          </div>
        </div>

        <p class="receipt__foot">${escapeHtml(formatLongDate(exitDate))} · ${formatTime(exitDate)} · Comprobante generado en este navegador.</p>
        <button type="button" class="btn btn--primary btn--block" data-close-receipt>Listo</button>
      </div>`;
  }

  function openReceipt(recordId) {
    const record = state.history.find((item) => item.id === recordId);
    if (!record) return;

    const dialog = byId('receiptDialog');
    byId('receiptBody').innerHTML = receiptHtml(record);
    if (!dialog.open) dialog.showModal();

    const closeButton = dialog.querySelector('[data-close-receipt]');
    if (closeButton) closeButton.focus();
  }

  function csvCell(value) {
    let text = String(value ?? '');
    if (/^[=+\-@]/.test(text)) text = `'${text}`;
    if (/[";\r\n]/.test(text)) return `"${text.replace(/"/g, '""')}"`;
    return text;
  }

  function exportCsv() {
    const records = todayRecords().slice().sort((a, b) => new Date(a.exitAt).getTime() - new Date(b.exitAt).getTime());
    if (!records.length) return;

    const headers = [
      'Placa', 'Tipo de vehículo', 'Entrada', 'Salida', 'Duración (min)', 'Horas facturadas',
      'Tarifa por hora', 'Valor total', 'Método de pago', 'Ingreso por validación', 'Entidad que valida',
      'Efectivo', 'Transferencia', 'Registró entrada', 'Tipo doc. registro entrada', 'Documento registro entrada',
      'Registró salida', 'Tipo doc. registro salida', 'Documento registro salida'
    ];

    const rows = records.map((record) => {
      const part = revenueParts(record);
      const entryDoc = DOC_TYPES[record.entryOperator.docType] || DOC_TYPES.CC;
      const exitDoc = DOC_TYPES[record.exitOperator.docType] || DOC_TYPES.CC;
      return [
        formatPlate(record.plate),
        TYPES[record.type].label,
        formatDateTime(record.entryAt),
        formatDateTime(record.exitAt),
        record.pricing.totalMinutes,
        record.pricing.totalMinutes + ' min / ' + record.pricing.units + ' h',
        record.pricing.rate,
        record.pricing.total,
        PAYMENT_LABELS[record.payment.method],
        part.validation,
        record.payment.entity || '',
        part.cash,
        part.transfer,
        record.entryOperator.name,
        entryDoc.name,
        record.entryOperator.docNumber,
        record.exitOperator.name,
        exitDoc.name,
        record.exitOperator.docNumber
      ];
    });

    const csv = '\uFEFF' + [headers, ...rows].map((row) => row.map(csvCell).join(';')).join('\r\n');
    const blob = new Blob([csv], { type: 'text/csv;charset=utf-8;' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = `garita-historial-${dateKey(new Date())}.csv`;
    document.body.appendChild(link);
    link.click();
    link.remove();
    window.setTimeout(() => URL.revokeObjectURL(url), 1000);

    showToast(`Historial exportado · ${records.length} ${records.length === 1 ? 'movimiento' : 'movimientos'}`, 'download-simple');
  }

  /* ========================================================================
     Tarifas
     ======================================================================== */

  function openRates() {
    const form = byId('ratesForm');
    const dialog = byId('ratesDialog');

    TYPE_ORDER.forEach((type) => {
      const input = form.querySelector(`[data-rate="${type}"]`);
      if (!input) return;
      input.value = state.rates[type];
      input.removeAttribute('aria-invalid');
    });

    const errorNode = byId('ratesError');
    errorNode.textContent = '';
    errorNode.hidden = true;

    if (dialog.open) return;
    dialog.showModal();

    const firstInput = form.querySelector('[data-rate]');
    if (firstInput) {
      window.requestAnimationFrame(() => {
        firstInput.focus();
        if (typeof firstInput.select === 'function') firstInput.select();
      });
    }
  }

  function handleRatesSubmit(event) {
    event.preventDefault();

    const form = byId('ratesForm');
    const errorNode = byId('ratesError');
    const nextRates = {};
    let firstInvalid = null;

    TYPE_ORDER.forEach((type) => {
      const input = form.querySelector(`[data-rate="${type}"]`);
      const raw = input.value.trim();
      const numeric = Number(raw);
      const isValid = raw !== '' && Number.isFinite(numeric) && Number.isInteger(numeric) && numeric >= 0 && numeric <= MAX_RATE;

      if (!isValid) {
        if (!firstInvalid) firstInvalid = input;
      } else {
        input.removeAttribute('aria-invalid');
        nextRates[type] = numeric;
      }
    });

    if (firstInvalid) {
      errorNode.textContent = 'Revisa las tarifas: deben ser números enteros entre 0 y 1.000.000.';
      errorNode.hidden = false;
      firstInvalid.setAttribute('aria-invalid', 'true');
      firstInvalid.focus();
      return;
    }

    errorNode.hidden = true;
    errorNode.textContent = '';

    // Conserva lo que el operador haya escrito en el cobro actual.
    if (byId('exitTime')) ui.exitTimeValue = byId('exitTime').value;

    state.rates = nextRates;
    persist();

    byId('ratesDialog').close();
    renderAll();
    showToast('Tarifas actualizadas', 'check-circle');
  }

  /* ========================================================================
     Reloj y toast
     ======================================================================== */

  function updateClock() {
    const now = new Date();
    setText('topTime', `${pad2(now.getHours())}:${pad2(now.getMinutes())}:${pad2(now.getSeconds())}`);
    setText('topDate', formatShortDate(now));

    const nowMs = Date.now();
    $$('.stay-ticket__elapsed[data-entry-ms]').forEach((node) => {
      const entryMs = Number(node.dataset.entryMs);
      if (!Number.isFinite(entryMs)) return;
      node.textContent = formatDuration(Math.max(0, Math.floor((nowMs - entryMs) / 60000)));
    });
  }

  function showToast(message, iconName = 'check') {
    const toast = byId('toast');
    toast.innerHTML = `${icon(iconName)}<span></span>`;
    const textNode = toast.querySelector('span');
    if (textNode) textNode.textContent = message;
    toast.classList.add('is-visible');

    if (toastTimer) window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => {
      toast.classList.remove('is-visible');
    }, 3600);
  }

  /* ========================================================================
     Eventos
     ======================================================================== */

  function handleCheckoutClick(event) {
    const panel = byId('checkoutPanel');
    if (!panel.contains(event.target)) return;

    const paymentButton = event.target.closest('[data-payment]');
    if (paymentButton) {
      setPayment(paymentButton.dataset.payment);
      return;
    }

    if (event.target.closest('#toggleExitOp')) {
      toggleExitOperator();
      return;
    }

    if (event.target.closest('#nextCheckout')) {
      const next = activeSorted()[0];
      if (next) selectActive(next.id, { focus: true });
      return;
    }

    if (event.target.closest('#successNewEntry')) {
      goToEntry();
    }
  }

  function handleCheckoutInput(event) {
    const target = event.target;
    if (!(target instanceof HTMLElement)) return;

    if (target.id === 'exitTime') {
      ui.exitTimeValue = target.value;
      ui.exitTimeDirty = true;
      updateCheckoutCalc();
      return;
    }

    if (target.id === 'valEntity') {
      ui.validationEntity = target.value;
      return;
    }

    if (target.id === 'valAmount') {
      const digits = target.value.replace(/\D/g, '').slice(0, 9);
      if (target.value !== digits) target.value = digits;
      ui.validationAmount = digits;
      ui.validationTouched = true;

      const active = getActive(ui.selectedId);
      if (active) {
        const calc = currentCheckout(active);
        updateValidationUI(calc.error ? 0 : calc.price.total, Boolean(calc.error));
      }
      return;
    }

    if (target.id === 'exitOpName') {
      ui.exitOp.name = target.value;
      setError(target, byId('exitOpNameErr'), '');
      updateExitOpSummary();
      return;
    }

    if (target.id === 'exitOpDocNum') {
      const cleaned = sanitizeDocInput(ui.exitOp.docType, target.value);
      if (target.value !== cleaned) target.value = cleaned;
      ui.exitOp.docNumber = cleaned;
      setError(target, byId('exitOpDocNumErr'), '');
      updateExitOpSummary();
    }
  }

  function handleCheckoutChange(event) {
    const target = event.target;
    if (!(target instanceof HTMLElement)) return;

    if (target.id === 'exitTime') {
      ui.exitTimeValue = target.value;
      ui.exitTimeDirty = true;
      updateCheckoutCalc();
      return;
    }

    if (target.id === 'exitOpDocType') {
      ui.exitOp.docType = target.value;
      applyDocField('exitOp', target.value);
      updateExitOpSummary();
    }
  }

  function handleActiveListClick(event) {
    const emptyButton = event.target.closest('[data-action="go-entry"]');
    if (emptyButton) {
      goToEntry();
      return;
    }

    const ticket = event.target.closest('[data-active-id]');
    if (!ticket) return;

    const id = ticket.dataset.activeId;
    if (ui.selectedId === id) {
      focusCheckout();
      return;
    }

    selectActive(id, { focus: true });
  }

  function handleMobileTabKeydown(event) {
    if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;

    const tabs = [byId('tabEntrada'), byId('tabSalida')];
    const currentIndex = tabs.indexOf(document.activeElement);
    if (currentIndex === -1) return;

    event.preventDefault();
    let nextIndex;
    if (event.key === 'Home') nextIndex = 0;
    else if (event.key === 'End') nextIndex = 1;
    else if (event.key === 'ArrowRight') nextIndex = (currentIndex + 1) % tabs.length;
    else nextIndex = (currentIndex - 1 + tabs.length) % tabs.length;

    setMobileTab(tabs[nextIndex].dataset.mobileTab);
    tabs[nextIndex].focus();
  }

  function bindEvents() {
    // Navegacion global y apertura de tarifas.
    document.addEventListener('click', (event) => {
      const viewLink = event.target.closest('[data-view-link]');
      if (viewLink) {
        event.preventDefault();
        setView(viewLink.dataset.viewLink);
        return;
      }

      const ratesTrigger = event.target.closest('[data-open-rates]');
      if (ratesTrigger) openRates();
    });

    window.addEventListener('hashchange', () => {
      const view = window.location.hash.replace('#', '');
      if ((view === 'garita' || view === 'historial') && view !== ui.view) {
        ui.view = view;
        applyView();
        if (view === 'historial') renderHistory();
        window.scrollTo(0, 0);
      }
    });

    // Pestanas moviles.
    $$('.mobile-tab').forEach((button) => {
      button.addEventListener('click', () => setMobileTab(button.dataset.mobileTab, { scroll: true }));
      button.addEventListener('keydown', handleMobileTabKeydown);
    });

    // Entrada.
    byId('entryForm').addEventListener('submit', handleEntrySubmit);

    byId('entryTypeGrid').addEventListener('click', (event) => {
      const option = event.target.closest('.type-option');
      if (option) selectEntryType(option.dataset.type);
    });

    byId('entryTypeGrid').addEventListener('keydown', (event) => {
      if (!['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key)) return;
      const options = $$('#entryTypeGrid .type-option');
      const currentIndex = options.indexOf(document.activeElement);
      if (currentIndex === -1) return;

      event.preventDefault();
      const step = (event.key === 'ArrowRight' || event.key === 'ArrowDown') ? 1 : -1;
      const nextIndex = (currentIndex + step + options.length) % options.length;
      selectEntryType(options[nextIndex].dataset.type, { focus: true });
    });

    byId('opName').addEventListener('input', (event) => {
      setError(event.target, byId('opNameErr'), '');
    });

    byId('opDocType').addEventListener('change', (event) => {
      applyDocField('op', event.target.value);
    });

    byId('opDocNum').addEventListener('input', (event) => {
      const cleaned = sanitizeDocInput(byId('opDocType').value, event.target.value);
      if (event.target.value !== cleaned) event.target.value = cleaned;
      setError(event.target, byId('opDocNumErr'), '');
    });

    const entryPlate = byId('entryPlate');
    entryPlate.addEventListener('input', (event) => {
      const cleaned = normalizePlate(event.target.value);
      if (event.target.value !== cleaned) event.target.value = cleaned;
      setError(event.target, byId('entryPlateErr'), '');
    });

    entryPlate.addEventListener('focus', () => {
      if (!entryTimeDirty && !entryPlate.value) {
        byId('entryTime').value = toTimeInput(new Date());
      }
    });

    const entryTime = byId('entryTime');
    const markEntryTimeDirty = () => {
      entryTimeDirty = true;
      setError(entryTime, byId('entryTimeErr'), '');
    };
    entryTime.addEventListener('input', markEntryTimeDirty);
    entryTime.addEventListener('change', markEntryTimeDirty);

    // Patio y cobro.
    byId('activeList').addEventListener('click', handleActiveListClick);
    byId('clearSelection').addEventListener('click', clearCheckout);

    const checkoutPanel = byId('checkoutPanel');
    checkoutPanel.addEventListener('click', handleCheckoutClick);
    checkoutPanel.addEventListener('input', handleCheckoutInput);
    checkoutPanel.addEventListener('change', handleCheckoutChange);
    checkoutPanel.addEventListener('submit', (event) => {
      if (event.target && event.target.id === 'checkoutForm') handleExitSubmit(event);
    });

    // Historial.
    byId('historySearch').addEventListener('input', (event) => {
      ui.historySearch = event.target.value;
      renderHistoryTable();
    });

    byId('historyFilters').addEventListener('click', (event) => {
      const chip = event.target.closest('[data-filter]');
      if (!chip) return;
      ui.historyFilter = chip.dataset.filter;
      updateFilterChips();
      renderHistoryTable();
    });

    byId('historyEmptyAction').addEventListener('click', (event) => {
      const action = event.currentTarget.dataset.emptyAction;
      if (action === 'clear-filters') clearHistoryFilters();
      else setView('garita');
    });

    byId('historyTableWrap').addEventListener('click', (event) => {
      const target = event.target.closest('[data-history-id]');
      if (target) openReceipt(target.dataset.historyId);
    });

    byId('exportCsv').addEventListener('click', exportCsv);

    // Dialogo de tarifas.
    const ratesDialog = byId('ratesDialog');
    const ratesForm = byId('ratesForm');

    ratesForm.addEventListener('submit', handleRatesSubmit);
    ratesForm.addEventListener('input', (event) => {
      if (event.target.matches('[data-rate]')) {
        event.target.removeAttribute('aria-invalid');
        const errorNode = byId('ratesError');
        errorNode.textContent = '';
        errorNode.hidden = true;
      }
    });

    ratesDialog.addEventListener('click', (event) => {
      if (event.target === ratesDialog || event.target.closest('[data-close-dialog]')) {
        ratesDialog.close();
      }
    });

    // Dialogo de comprobante.
    const receiptDialog = byId('receiptDialog');
    receiptDialog.addEventListener('click', (event) => {
      if (event.target === receiptDialog || event.target.closest('[data-close-receipt]')) {
        receiptDialog.close();
      }
    });
  }

  /* ========================================================================
     Inicio
     ======================================================================== */

  function init() {
    bindEvents();

    byId('entryTime').value = toTimeInput(new Date());
    entryTimeDirty = false;
    applyDocField('op', 'CC', { sanitizeValue: false });

    const firstActive = activeSorted()[0];
    if (firstActive) prepareSelection(firstActive.id);

    const initialView = window.location.hash.replace('#', '') === 'historial' ? 'historial' : 'garita';
    ui.view = initialView;

    renderAll();
    updateClock();
    applyView();

    window.setInterval(updateClock, 1000);
  }

  init();
})();
