/* ==========================================================================
   Garita · Navegación del diseño
   Solo cambia entre vistas, abre/cierra el sidebar angosto y muestra el
   comprobante de ejemplo. No hay lógica de negocio ni persistencia.
   ========================================================================== */
(() => {
  'use strict';

  const VIEWS = ['registro', 'entrada', 'patio', 'salida', 'historial', 'tarifas'];
  const TITLES = {
    registro: 'Registro · Garita',
    entrada: 'Entrada · Garita',
    patio: 'En patio · Garita',
    salida: 'Cobro y salida · Garita',
    historial: 'Historial del día · Garita',
    tarifas: 'Tarifas · Garita'
  };

  /* Catálogo de documentos para la vista Registro.
     digits: solo números, se muestran con puntos de mil en la tarjeta.
     alnum: letras y números en mayúscula, sin separadores. */
  const REG_DOC_TYPES = {
    RC:      { mode: 'digits', placeholder: 'Ej. 1088456721' },
    TI:      { mode: 'digits', placeholder: 'Ej. 1088456721' },
    CC:      { mode: 'digits', placeholder: 'Ej. 1020334556' },
    NUIP:    { mode: 'digits', placeholder: 'Ej. 1088456721' },
    TE:      { mode: 'digits', placeholder: 'Ej. 512345' },
    CE:      { mode: 'digits', placeholder: 'Ej. 512345' },
    PA:      { mode: 'alnum',  placeholder: 'Ej. AB123456' },
    DIE:     { mode: 'alnum',  placeholder: 'Ej. AB123456' },
    PEP:     { mode: 'alnum',  placeholder: 'Ej. 1234567' },
    PPT:     { mode: 'alnum',  placeholder: 'Ej. 1234567890' },
    PTP:     { mode: 'alnum',  placeholder: 'Ej. 1234567' },
    SC:      { mode: 'alnum',  placeholder: 'Ej. SC123456' },
    CD:      { mode: 'alnum',  placeholder: 'Ej. CD123456' },
    PONU:    { mode: 'alnum',  placeholder: 'Ej. AB123456' },
    NIT:     { mode: 'digits', placeholder: 'Ej. 901234567' },
    'NIT-EX': { mode: 'alnum', placeholder: 'Ej. AB123456789' },
    CNV:     { mode: 'digits', placeholder: 'Ej. 1234567890' },
    OTRO:    { mode: 'alnum',  placeholder: 'Ej. ABC123456' }
  };

  const body = document.body;
  const main = document.getElementById('main');
  const sidebar = document.getElementById('appSidebar');
  const openSidebarButton = document.getElementById('openSidebar');
  const views = Array.from(document.querySelectorAll('[data-view]'));
  const viewLinks = Array.from(document.querySelectorAll('.side-link[data-view-link]'));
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
  }

  /* Navegación por hash: #/entrada, #/patio, #/salida, #/historial, #/tarifas */
  window.addEventListener('hashchange', () => {
    const next = viewFromHash();
    if (!next) return;
    const changed = next !== currentView;
    showView(next, { focus: changed });
  });

  /* Sidebar en ventana angosta */
  openSidebarButton.addEventListener('click', () => {
    if (body.classList.contains('sidebar-open')) closeSidebar({ restoreFocus: true });
    else openSidebar();
  });

  document.querySelector('[data-sidebar-close]').addEventListener('click', () => {
    closeSidebar({ restoreFocus: true });
  });

  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && body.classList.contains('sidebar-open')) {
      closeSidebar({ restoreFocus: true });
    }
  });

  const onViewportChange = (event) => {
    if (!event.matches) closeSidebar();
  };
  if (typeof drawerQuery.addEventListener === 'function') drawerQuery.addEventListener('change', onViewportChange);
  else drawerQuery.addListener(onViewportChange);

  /* Saltar al contenido sin cambiar de vista */
  document.querySelectorAll('.skip-link').forEach((link) => {
    link.addEventListener('click', (event) => {
      event.preventDefault();
      closeSidebar();
      main.focus();
    });
  });

  /* Formularios de muestra: no envían ni recargan mientras sea solo diseño */
  document.addEventListener('submit', (event) => {
    if (event.target instanceof HTMLFormElement) event.preventDefault();
  });

  /* Comprobante de ejemplo */
  const receiptDialog = document.getElementById('receiptDialog');

  document.addEventListener('click', (event) => {
    const opener = event.target.closest('[data-open-receipt]');
    if (opener && receiptDialog && !receiptDialog.open) {
      receiptDialog.showModal();
      return;
    }

    if (event.target.closest('[data-close-receipt]') || event.target === receiptDialog) {
      if (receiptDialog && receiptDialog.open) receiptDialog.close();
    }
  });

  /* Reloj local: sidebar, barra angosta y fechas de los encabezados */
  function initLiveClock() {
    const timeNodes = Array.from(document.querySelectorAll('[data-current-time]'));
    const longDateNodes = Array.from(document.querySelectorAll('[data-current-date]'));
    const shortDateNodes = Array.from(document.querySelectorAll('[data-current-date-short]'));
    if (!timeNodes.length && !longDateNodes.length && !shortDateNodes.length) return;

    const longDateFormatter = new Intl.DateTimeFormat('es-CO', { weekday: 'long', day: 'numeric', month: 'long' });
    const shortDateFormatter = new Intl.DateTimeFormat('es-CO', { weekday: 'short', day: 'numeric', month: 'short' });
    const pad2 = (value) => String(value).padStart(2, '0');

    let lastTime = '';
    let lastLongDate = '';
    let lastShortDate = '';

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
      const time = `${pad2(now.getHours())}:${pad2(now.getMinutes())}`;
      const longDate = formatLongDate(now);
      const shortDate = formatShortDate(now);

      if (time !== lastTime) {
        lastTime = time;
        timeNodes.forEach((node) => { node.textContent = time; });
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
    window.setInterval(tick, 1000);
  }

  /* Registro: la tarjeta de la derecha refleja los campos en vivo */
  function sanitizeRegDocNumber(docType, value) {
    const config = REG_DOC_TYPES[docType] || REG_DOC_TYPES.CC;
    const raw = String(value || '');
    if (config.mode === 'digits') return raw.replace(/\D/g, '').slice(0, 12);
    return raw.toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 20);
  }

  function formatRegDocNumber(docType, cleanNumber) {
    const config = REG_DOC_TYPES[docType] || REG_DOC_TYPES.CC;
    if (!cleanNumber) return '—';
    return config.mode === 'digits'
      ? cleanNumber.replace(/\B(?=(\d{3})+(?!\d))/g, '.')
      : cleanNumber;
  }

  function initRegistroPreview() {
    const nameInput = document.getElementById('regName');
    const docTypeSelect = document.getElementById('regDocType');
    const docNumberInput = document.getElementById('regDocNum');
    const docHint = document.getElementById('regDocHint');
    const cardName = document.getElementById('operatorCardName');
    const cardDoc = document.getElementById('operatorCardDoc');

    if (!nameInput || !docTypeSelect || !docNumberInput || !cardName || !cardDoc) return;

    function currentDocType() {
      return REG_DOC_TYPES[docTypeSelect.value] ? docTypeSelect.value : 'CC';
    }

    function syncDocField({ sanitize = true } = {}) {
      const docType = currentDocType();
      const config = REG_DOC_TYPES[docType];

      docNumberInput.placeholder = config.placeholder;
      docNumberInput.setAttribute('inputmode', config.mode === 'digits' ? 'numeric' : 'text');

      if (docHint) {
        docHint.textContent = config.mode === 'digits'
          ? 'Solo números, sin puntos ni espacios.'
          : 'Letras y números, sin espacios.';
      }

      if (sanitize) {
        const cleaned = sanitizeRegDocNumber(docType, docNumberInput.value);
        if (docNumberInput.value !== cleaned) docNumberInput.value = cleaned;
      }
    }

    function syncPreview() {
      const name = nameInput.value.replace(/\s+/g, ' ').trim();
      cardName.textContent = name || 'Nombre del operador';
      cardName.classList.toggle('is-placeholder', !name);

      const docType = currentDocType();
      const cleanNumber = sanitizeRegDocNumber(docType, docNumberInput.value);
      cardDoc.textContent = `${docType} · ${formatRegDocNumber(docType, cleanNumber)}`;
      cardDoc.classList.toggle('is-placeholder', !cleanNumber);
    }

    nameInput.addEventListener('input', syncPreview);
    docTypeSelect.addEventListener('change', () => {
      syncDocField();
      syncPreview();
    });
    docNumberInput.addEventListener('input', () => {
      syncDocField();
      syncPreview();
    });

    syncDocField({ sanitize: false });
    syncPreview();
  }

  /* Entrada: la placa debe coincidir con su confirmación */
  function normalizeEntryPlate(value) {
    return String(value || '').toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 8);
  }

  function initEntryPlateCheck() {
    const plateInput = document.getElementById('entryPlate');
    const confirmInput = document.getElementById('entryPlateConfirm');
    const hint = document.getElementById('entryPlateConfirmHint');
    const submitButton = document.getElementById('entrySubmit');

    if (!plateInput || !confirmInput || !hint || !submitButton) return;

    function syncInput(input) {
      const clean = normalizeEntryPlate(input.value);
      if (input.value !== clean) input.value = clean;
      return clean;
    }

    function syncPlateCheck() {
      const plate = syncInput(plateInput);
      const confirm = syncInput(confirmInput);

      let state = 'neutral';
      let message = 'Vuelve a escribir la placa.';

      if (confirm) {
        if (confirm !== plate) {
          state = 'error';
          message = 'Las placas no coinciden.';
        } else if (plate.length < 5) {
          message = 'La placa debe tener entre 5 y 8 caracteres.';
        } else {
          state = 'ok';
          message = 'Las placas coinciden.';
        }
      }

      hint.textContent = message;
      hint.classList.toggle('is-ok', state === 'ok');
      hint.classList.toggle('is-error', state === 'error');

      if (state === 'error') confirmInput.setAttribute('aria-invalid', 'true');
      else confirmInput.removeAttribute('aria-invalid');

      submitButton.disabled = state !== 'ok';
    }

    [plateInput, confirmInput].forEach((input) => {
      input.addEventListener('input', syncPlateCheck);
      input.addEventListener('change', syncPlateCheck);
      input.addEventListener('blur', syncPlateCheck);
    });

    syncPlateCheck();
  }

  /* Arranque */
  initLiveClock();
  initRegistroPreview();
  initEntryPlateCheck();
  const initial = viewFromHash();
  showView(initial || 'registro', { writeHash: !initial });
})();
