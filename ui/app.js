(function () {
  'use strict';

  /* ==================== Константы ==================== */

  const DEFAULT_BG = {
    mode: 'obsidian',
    color1: '#090b10',
    color2: '#263144',
    speed: 1.0,
    contrast: 0.45,
    scale: 1.1,
    alive: true,
    cursor: true,
    cursorPower: 0.65,
    veil: 0.28,
    blur: 0,
    customPath: null,
    logoTone: 'auto',
  };

  const DEFAULT_GLASS = {
    finish: 'satin',
    tint: '#10131b',
    opacity: 0.56,
    tone: 0.0,
    blur: 24,
  };

  const GLASS_FINISH_BLUR = {
    gloss: 12,
    satin: 24,
    matte: 36,
  };

  const GLASS_SWATCHES = [
    { name: 'Обсидиан', hex: '#10131b' },
    { name: 'Графит',   hex: '#1f232c' },
    { name: 'Лёд',      hex: '#172638' },
    { name: 'Нефрит',   hex: '#122826' },
    { name: 'Слива',    hex: '#281826' },
    { name: 'Снег',     hex: '#dde3ee' },
  ];

  const BG_PRESETS = [
    { id: 'obsidian', name: 'Обсидиан', c1: '#090b10', c2: '#263144', contrast: 0.45 },
    { id: 'graphite', name: 'Графит',   c1: '#0c0d10', c2: '#343942', contrast: 0.48 },
    { id: 'jade',     name: 'Нефрит',   c1: '#060f0e', c2: '#1d4d46', contrast: 0.46 },
    { id: 'indigo',   name: 'Индиго',   c1: '#070914', c2: '#243161', contrast: 0.48 },
    { id: 'bordo',    name: 'Бордо',    c1: '#10070a', c2: '#4d1e2b', contrast: 0.48 },
    { id: 'ash',      name: 'Пепел',    c1: '#14161b', c2: '#626978', contrast: 0.42 },
  ];

  const LIGHT_SWATCHES = ['#ffffff', '#7da6ff', '#40d9ff', '#4ce08a', '#ffd166', '#ff7b47', '#ff4d8d', '#a27bff'];
  const DPI_PRESETS = [400, 800, 1200, 1600, 2400, 3200, 6400];

  const ICONS = {
    back: '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M15 18l-6-6 6-6"/></svg>',
    mouse: '<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="3" width="12" height="18" rx="6"/><path d="M12 7v4"/></svg>',
    light: '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0-3.7 10.7c.7.6 1.2 1.4 1.2 2.3h5c0-.9.5-1.7 1.2-2.3A6 6 0 0 0 12 3Z"/><path d="M9.5 19h5M10.5 22h3"/></svg>',
    dpi: '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="7.5"/><circle cx="12" cy="12" r="2.2"/><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3"/></svg>',
    rate: '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M13 2 4 14h7l-1 8 9-12h-7l1-8Z"/></svg>',
    mode: '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="5" width="16" height="14" rx="3"/><path d="M8 10h8M8 14h5"/></svg>',
    buttons: '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="5" width="16" height="14" rx="4"/><path d="M9 9.5h2M13 9.5h2M8.5 14h7"/></svg>',
    refresh: '<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3L19.5 9"/><path d="M19.5 4.2V9h-4.8"/></svg>',
    reset: '<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M4.5 12a7.5 7.5 0 1 0 2.2-5.3L4.5 9"/><path d="M4.5 4.2V9h4.8"/></svg>',
    kbd: '<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="2.5" y="6" width="19" height="12" rx="3"/><path d="M6.5 10h.01M10 10h.01M13.5 10h.01M17 10h.01M7.5 14h9"/></svg>',
    plus: '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>',
    x: '<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><path d="M6 6l12 12M18 6L6 18"/></svg>',
    arrowRight: '<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14M13 6l6 6-6 6"/></svg>',
    ok: '<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12.5l4.2 4.2L19 7"/></svg>',
    err: '<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 8v5M12 16.5v.5"/></svg>',
    info: '<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8v.1"/></svg>',
    folder: '<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z"/></svg>',
    games: '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="2.5" y="6.5" width="19" height="11" rx="5.5"/><path d="M8 10.5v3M6.5 12h3"/><circle cx="15.3" cy="11.1" r=".7" fill="currentColor" stroke="none"/><circle cx="17.6" cy="12.9" r=".7" fill="currentColor" stroke="none"/></svg>',
    edit: '<svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z"/></svg>',
    play: '<svg viewBox="0 0 24 24" width="12" height="12" fill="currentColor" stroke="none"><path d="M8 5.5v13l10-6.5Z"/></svg>',
  };

  /* ==================== Состояние ==================== */

  const state = {
    version: '',
    devices: [],
    selectedKey: null,
    info: null,
    infoError: null,
    tab: 'device', // 'device' | 'lighting' | 'dpi' | 'buttons' | 'rate' | 'mode'
    lastRenderedTab: null,
    viewDir: 'up', // 'left' | 'right' | 'up' | 'fade'
    dockIndicatorRect: null,
    busy: false,
    maximized: false,

    // Подсветка
    drafts: {},
    baseDrafts: {},
    lightBusy: {},
    lightErr: {},

    // DPI со ступенями
    dpiStages: [],
    dpiDefaultIdx: 0,
    dpiShiftIdx: 0,
    dpiActiveIdx: 0,
    dpiSingleVal: 1000,
    dpiInputText: '1000',
    dpiStatus: 'idle', // 'idle' | 'pending' | 'saving' | 'saved' | 'error'
    dpiStatusText: '',
    dpiErr: '',
    dpiSaveTimer: null,
    dpiReqSeq: 0,

    // Настройки
    settings: {
      autostart: false,
      closeToTray: true,
      startMinimized: false,
      trayAvailable: true,
      settingsError: null,
      background: Object.assign({}, DEFAULT_BG),
      glass: Object.assign({}, DEFAULT_GLASS),
      bgPresets: [],
      bgFile: null,
      gameAutoSwitch: true,
      gamePresets: [],
      activeGamePreset: null,
      foregroundExe: null,
    },
    modalOpen: false,
    modalKind: 'settings', // 'settings' | 'game_picker' | 'game_editor' | 'button_editor'
    modalTab: 'bg', // 'bg' | 'glass' | 'sys'
    modalCloseTimer: null,
    modalPrevTabIdx: -1,
    addingPreset: false,
    presetNameDraft: '',

    // Редактор кнопок мыши
    btnEditorSlot: null,
    btnEditorBinding: null,
    btnCapturing: false,
    btnCapturedFlash: false,
    btnBusySlot: null,

    // Игровые пресеты и сканирование процессов
    gameScan: {
      loaded: false,
      loading: false,
      runningVerified: [],
      processes: [],
      catalog: [],
    },
    gamePickerTab: 'running', // 'running' | 'all' | 'catalog'
    gamePickerQuery: '',
    gameEditorDraft: null,
    bgSaveTimer: null,
    glassSaveTimer: null,
  };

  /* ==================== IPC ==================== */

  let ipcSeq = 1;
  const ipcWaiters = new Map();

  window.__rghubResponse = function (id, ok, payload) {
    const w = ipcWaiters.get(id);
    if (!w) return;
    ipcWaiters.delete(id);
    if (ok) w.resolve(payload);
    else w.reject(new Error(typeof payload === 'string' ? payload : String(payload)));
  };

  window.__rghubEvent = function (name, payload) {
    if (name === 'window' && payload) {
      state.maximized = !!payload.maximized;
      document.body.classList.toggle('is-max', state.maximized);
    } else if (name === 'settings' && payload && payload.settings) {
      applyIncomingSettings(payload.settings);
      updateCloseTooltip();
      if (state.modalOpen) renderModal();
    } else if (name === 'dpi' && payload && payload.key === state.selectedKey && state.info && state.info.dpi) {
      const next = Number(payload.dpi);
      if (Number.isFinite(next) && next > 0 && state.dpiStatus !== 'pending' && state.dpiStatus !== 'saving') {
        state.info.dpi.current = next;
        state.dpiSingleVal = next;
        if (state.dpiStages.length) {
          const match = state.dpiStages.indexOf(next);
          if (match >= 0) state.dpiActiveIdx = match;
        }
        state.dpiInputText = String(next);
        state.dpiStatus = 'saved';
        state.dpiStatusText = fmtNum(next) + ' DPI';
        if (state.tab === 'dpi') {
          render();
          pulseDpiNum();
        }
      }
    } else if (name === 'game_preset' && payload) {
      state.settings.activeGamePreset = payload.activeId || null;
      if (payload.exe) state.settings.foregroundExe = payload.exe;
      if (payload.rate && state.info) state.info.rate = payload.rate;
      if (payload.mode && state.info) state.info.mode = payload.mode;
      if (payload.dpiInfo && state.info) {
        state.info.dpi = payload.dpiInfo;
      } else if (payload.dpi && state.info && state.info.dpi) {
        state.info.dpi.current = Number(payload.dpi);
      }
      if (payload.activeId && payload.name) {
        toast('Пресет: ' + payload.name + (payload.dpi ? ' (' + fmtNum(payload.dpi) + ' DPI)' : ''), 'info');
      }
      renderDock();
      if (state.tab === 'dpi' || state.tab === 'rate') render();
    } else if (name === 'toast' && payload) {
      toast(payload.text || '', payload.kind || 'info');
    }
  };

  function call(cmd, args) {
    if (window.chrome && window.chrome.webview && window.chrome.webview.postMessage) {
      return new Promise((resolve, reject) => {
        const id = ipcSeq++;
        ipcWaiters.set(id, { resolve, reject });
        window.chrome.webview.postMessage(JSON.stringify({ id, cmd, args: args || {} }));
      });
    }
    if (typeof window.__rghubMock === 'function') {
      return Promise.resolve().then(() => window.__rghubMock(cmd, args || {}));
    }
    return Promise.reject(new Error('Нет связи с приложением'));
  }

  /* ==================== Утилиты ==================== */

  function esc(v) {
    return String(v == null ? '' : v)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function normHex(v) {
    const s = String(v || '').trim().toLowerCase();
    if (/^#[0-9a-f]{6}$/.test(s)) return s;
    if (/^[0-9a-f]{6}$/.test(s)) return '#' + s;
    return null;
  }

  function hexToRgb01(hex) {
    const h = normHex(hex) || '#000000';
    return [
      parseInt(h.slice(1, 3), 16) / 255,
      parseInt(h.slice(3, 5), 16) / 255,
      parseInt(h.slice(5, 7), 16) / 255,
    ];
  }

  function luminance(hex) {
    const [r, g, b] = hexToRgb01(hex);
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }

  function clamp(v, lo, hi) {
    return Math.max(lo, Math.min(hi, v));
  }

  function fmtNum(n) {
    return String(n).replace(/\B(?=(\d{3})+(?!\d))/g, '\u00a0');
  }

  function nearestDpi(val, list) {
    if (!list || !list.length) return [];
    let lo = null;
    let hi = null;
    for (let i = 0; i < list.length; i++) {
      const v = list[i];
      if (v <= val) lo = v;
      if (v >= val && hi === null) { hi = v; break; }
    }
    const out = [];
    if (lo !== null) out.push(lo);
    if (hi !== null && hi !== lo) out.push(hi);
    return out;
  }

  function getSupportedDpiList() {
    return (state.info && state.info.dpi && Array.isArray(state.info.dpi.supported))
      ? state.info.dpi.supported
      : [];
  }

  function dpiBounds() {
    const list = getSupportedDpiList();
    if (list.length >= 2) {
      const step = list[1] - list[0];
      return {
        min: list[0],
        max: list[list.length - 1],
        step: step > 0 ? step : 50,
        list,
      };
    }
    return { min: 100, max: 25600, step: 50, list };
  }

  function snapToDpiList(val) {
    const list = getSupportedDpiList();
    if (!list.length) return clamp(Math.round(val / 50) * 50, 100, 25600);
    let best = list[0];
    let diff = Math.abs(list[0] - val);
    for (let i = 1; i < list.length; i++) {
      const d = Math.abs(list[i] - val);
      if (d < diff) {
        diff = d;
        best = list[i];
      }
    }
    return best;
  }

  function draftEquals(a, b) {
    if (!a || !b) return false;
    return a.mode === b.mode
      && a.color === b.color
      && a.color2 === b.color2
      && Number(a.period) === Number(b.period)
      && Number(a.intensity) === Number(b.intensity);
  }

  function anyLightDirty() {
    if (!state.info || !state.info.lighting) return false;
    return state.info.lighting.zones.some((z) => {
      const d = state.drafts[z.index];
      const b = state.baseDrafts[z.index];
      return d && b && !draftEquals(d, b);
    });
  }

  /* ==================== Тосты ==================== */

  function toast(text, kind) {
    const wrap = document.getElementById('toasts');
    if (!wrap || !text) return;
    while (wrap.children.length >= 3) {
      wrap.removeChild(wrap.firstElementChild);
    }
    const el = document.createElement('div');
    const k = kind === 'error' ? 'error' : kind === 'success' ? 'success' : 'info';
    const dur = k === 'error' ? 5200 : 3400;
    el.className = 'toast ' + k;
    el.style.setProperty('--dur', dur + 'ms');
    el.setAttribute('role', k === 'error' ? 'alert' : 'status');
    el.innerHTML =
      '<span class="toast-ico">' + (k === 'success' ? ICONS.ok : k === 'error' ? ICONS.err : ICONS.info) + '</span>' +
      '<span class="toast-text">' + esc(text) + '</span>' +
      '<button class="toast-x" type="button" aria-label="Закрыть">' + ICONS.x + '</button>' +
      '<i class="toast-bar" aria-hidden="true"></i>';

    let timer = null;
    let remaining = dur;
    let startedAt = Date.now();
    const remove = () => {
      if (timer) clearTimeout(timer);
      el.classList.add('out');
      setTimeout(() => el.remove(), 220);
    };
    const startTimer = () => {
      startedAt = Date.now();
      timer = setTimeout(remove, remaining);
    };
    el.querySelector('.toast-x').addEventListener('click', remove);
    el.addEventListener('mouseenter', () => {
      if (timer) {
        clearTimeout(timer);
        timer = null;
        remaining = Math.max(400, remaining - (Date.now() - startedAt));
      }
    });
    el.addEventListener('mouseleave', () => {
      if (!timer) startTimer();
    });
    wrap.appendChild(el);
    startTimer();
  }

  /* ==================== Фон: Жидкий обсидиан (WebGL + 2D) + файлы ==================== */

  const bgEngine = {
    gl: null,
    glCanvas: null,
    c2d: null,
    c2dCtx: null,
    videoEl: null,
    imgEl: null,
    iframeEl: null,
    veilEl: null,
    mediaEl: null,
    program: null,
    uniforms: null,
    rafId: 0,
    time: 0,
    lastTs: 0,
    px: 0.5,
    py: 0.5,
    tpx: 0.5,
    tpy: 0.5,
    activePointer: 0,
    currentUrl: '',
    currentKind: '',

    init() {
      this.glCanvas = document.getElementById('bg-gl');
      this.c2d = document.getElementById('bg-2d');
      this.videoEl = document.getElementById('bg-video');
      this.imgEl = document.getElementById('bg-img');
      this.iframeEl = document.getElementById('bg-html');
      this.veilEl = document.getElementById('bg-veil');
      this.mediaEl = document.getElementById('bg-media');

      this.initGL();
      if (!this.gl) {
        this.c2dCtx = this.c2d.getContext('2d');
      }

      window.addEventListener('resize', () => this.resize());
      window.addEventListener('pointermove', (e) => {
        this.tpx = clamp(e.clientX / Math.max(1, window.innerWidth), 0, 1);
        this.tpy = clamp(e.clientY / Math.max(1, window.innerHeight), 0, 1);
        this.activePointer = 1.0;
        this.ensureLoop();
      }, { passive: true });
      window.addEventListener('pointerleave', () => {
        this.tpx = 0.5;
        this.tpy = 0.5;
      });
      document.addEventListener('visibilitychange', () => {
        if (document.hidden) this.stopLoop();
        else this.ensureLoop();
      });

      this.resize();
      this.syncVisuals();
      this.ensureLoop();
    },

    initGL() {
      try {
        const gl = this.glCanvas.getContext('webgl', {
          alpha: false,
          antialias: false,
          depth: false,
          stencil: false,
          preserveDrawingBuffer: false,
          powerPreference: 'low-power',
        });
        if (!gl) return;

        const vsSrc = `
          attribute vec2 a_pos;
          void main() {
            gl_Position = vec4(a_pos, 0.0, 1.0);
          }
        `;
        const fsSrc = `
          precision mediump float;
          uniform vec2 u_res;
          uniform float u_time;
          uniform vec2 u_mouse;
          uniform float u_mouse_power;
          uniform vec3 u_c1;
          uniform vec3 u_c2;
          uniform float u_contrast;
          uniform float u_scale;

          float hash(vec2 p) {
            return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
          }

          float noise(vec2 p) {
            vec2 i = floor(p);
            vec2 f = fract(p);
            vec2 u = f * f * (3.0 - 2.0 * f);
            return mix(
              mix(hash(i + vec2(0.0, 0.0)), hash(i + vec2(1.0, 0.0)), u.x),
              mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x),
              u.y
            );
          }

          float fbm(vec2 p) {
            float v = 0.0;
            float a = 0.5;
            mat2 rot = mat2(0.8, 0.6, -0.6, 0.8);
            for (int i = 0; i < 4; i++) {
              v += a * noise(p);
              p = rot * p * 2.03 + vec2(1.7, 9.2);
              a *= 0.5;
            }
            return v;
          }

          void main() {
            vec2 uv = gl_FragCoord.xy / max(u_res, vec2(1.0));
            float aspect = u_res.x / max(u_res.y, 1.0);
            vec2 p = (uv - 0.5) * vec2(aspect, 1.0) * (1.8 * u_scale);

            // Мягкая текучая деформация от курсора
            vec2 m = (vec2(u_mouse.x, 1.0 - u_mouse.y) - 0.5) * vec2(aspect, 1.0) * (1.8 * u_scale);
            vec2 dm = p - m;
            float dist = length(dm);
            float pull = exp(-dist * dist * 2.2) * u_mouse_power;
            vec2 swirl = vec2(-dm.y, dm.x) * pull * 0.42 - dm * pull * 0.25;
            p += swirl;

            // Двухслойный domain-warping: жидкий карбон / обсидиан
            float t = u_time;
            vec2 q = vec2(
              fbm(p + vec2(t * 0.22, -t * 0.14)),
              fbm(p + vec2(5.2 - t * 0.18, 1.3 + t * 0.16))
            );
            vec2 r = vec2(
              fbm(p + 2.4 * q + vec2(1.7 + t * 0.15, 9.2 - t * 0.12)),
              fbm(p + 2.4 * q + vec2(8.3 - t * 0.14, 2.8 + t * 0.19))
            );
            float f = fbm(p + 2.1 * r);

            // Мягкий, быстрый градиент между двумя цветами + лёгкий блик гребней
            float flow = smoothstep(0.18, 0.86, f * 0.72 + length(q - 0.5) * 0.52);
            float ridge = pow(1.0 - abs(f - 0.52) * 2.0, 3.0);
            float mixAmt = clamp(mix(flow, ridge, 0.35) * (0.35 + u_contrast * 0.95), 0.0, 1.0);

            vec3 col = mix(u_c1, u_c2, mixAmt);
            vec3 sheen = mix(u_c2, vec3(0.86, 0.90, 0.97), 0.28);
            col += sheen * ridge * (0.045 + u_contrast * 0.11);
            col += sheen * pull * 0.075;

            // Лёгкая виньетка для глубины
            float vig = 1.0 - smoothstep(0.45, 1.35, length(uv - 0.5) * 1.45);
            col *= (0.72 + 0.28 * vig);

            gl_FragColor = vec4(clamp(col, 0.0, 1.0), 1.0);
          }
        `;

        const compile = (type, src) => {
          const s = gl.createShader(type);
          gl.shaderSource(s, src);
          gl.compileShader(s);
          if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
            gl.deleteShader(s);
            return null;
          }
          return s;
        };

        const vs = compile(gl.VERTEX_SHADER, vsSrc);
        const fs = compile(gl.FRAGMENT_SHADER, fsSrc);
        if (!vs || !fs) return;
        const prog = gl.createProgram();
        gl.attachShader(prog, vs);
        gl.attachShader(prog, fs);
        gl.linkProgram(prog);
        if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return;

        const buf = gl.createBuffer();
        gl.bindBuffer(gl.ARRAY_BUFFER, buf);
        gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
        const loc = gl.getAttribLocation(prog, 'a_pos');
        gl.enableVertexAttribArray(loc);
        gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
        gl.useProgram(prog);

        this.gl = gl;
        this.program = prog;
        this.uniforms = {
          res: gl.getUniformLocation(prog, 'u_res'),
          time: gl.getUniformLocation(prog, 'u_time'),
          mouse: gl.getUniformLocation(prog, 'u_mouse'),
          mousePower: gl.getUniformLocation(prog, 'u_mouse_power'),
          c1: gl.getUniformLocation(prog, 'u_c1'),
          c2: gl.getUniformLocation(prog, 'u_c2'),
          contrast: gl.getUniformLocation(prog, 'u_contrast'),
          scale: gl.getUniformLocation(prog, 'u_scale'),
        };
      } catch (_) {
        this.gl = null;
      }
    },

    resize() {
      const w = Math.max(1, window.innerWidth + 48);
      const h = Math.max(1, window.innerHeight + 48);
      // Половина разрешения для мягкого, сверхлёгкого жидкого шейдера
      const s = 0.55;
      const rw = Math.max(240, Math.round(w * s));
      const rh = Math.max(160, Math.round(h * s));
      if (this.gl) {
        this.glCanvas.width = rw;
        this.glCanvas.height = rh;
        this.gl.viewport(0, 0, rw, rh);
        this.drawFrame();
      } else if (this.c2d) {
        this.c2d.width = rw;
        this.c2d.height = rh;
        this.drawFrame();
      }
    },

    syncVisuals() {
      const bg = state.settings.background || DEFAULT_BG;
      document.documentElement.style.setProperty('--veil-opacity', String(clamp(Number(bg.veil) || 0, 0, 0.85)));
      document.documentElement.style.setProperty('--bg-blur', clamp(Number(bg.blur) || 0, 0, 24) + 'px');

      this.syncLogoTone();

      const file = state.settings.bgFile;
      const useCustom = bg.mode === 'custom' && file && file.exists && file.url;

      if (useCustom) {
        this.glCanvas.hidden = true;
        this.c2d.hidden = true;
        this.stopLoop();

        if (this.currentUrl !== file.url || this.currentKind !== file.kind) {
          this.currentUrl = file.url;
          this.currentKind = file.kind;
          this.videoEl.hidden = true;
          this.imgEl.hidden = true;
          this.iframeEl.hidden = true;
          this.videoEl.pause();
          this.videoEl.removeAttribute('src');
          this.imgEl.removeAttribute('src');
          this.iframeEl.removeAttribute('src');

          if (file.kind === 'video') {
            this.videoEl.src = file.url;
            this.videoEl.hidden = false;
            this.videoEl.play().catch(() => {});
          } else if (file.kind === 'image') {
            this.imgEl.src = file.url;
            this.imgEl.hidden = false;
          } else if (file.kind === 'html') {
            this.iframeEl.src = file.url;
            this.iframeEl.hidden = false;
          }
        }
      } else {
        if (this.currentUrl) {
          this.currentUrl = '';
          this.currentKind = '';
          this.videoEl.pause();
          this.videoEl.removeAttribute('src');
          this.imgEl.removeAttribute('src');
          this.iframeEl.removeAttribute('src');
        }
        this.videoEl.hidden = true;
        this.imgEl.hidden = true;
        this.iframeEl.hidden = true;
        this.glCanvas.hidden = !this.gl;
        this.c2d.hidden = !!this.gl;
        this.drawFrame();
        this.ensureLoop();
      }
    },

    syncLogoTone() {
      const bg = state.settings.background || DEFAULT_BG;
      const tone = bg.logoTone || 'auto';
      const logoEl = document.getElementById('tb-logo');
      if (logoEl) {
        logoEl.classList.toggle('is-lighten', tone === 'lighten');
      }
      if (tone === 'lighten') {
        return;
      }

      let color = 'rgba(235, 239, 246, 0.90)';
      let shadow = '0 1px 16px rgba(0, 0, 0, 0.42)';

      const isChanged = bg.mode === 'custom'
        || (normHex(bg.color1) || DEFAULT_BG.color1) !== DEFAULT_BG.color1
        || (normHex(bg.color2) || DEFAULT_BG.color2) !== DEFAULT_BG.color2;

      if (tone === 'dark' || (tone === 'auto' && isChanged)) {
        const lum = Math.max(luminance(bg.color1), luminance(bg.color2));
        if (bg.mode === 'custom' || lum > 0.35) {
          color = 'rgba(66, 72, 84, 0.88)';
          shadow = '0 1px 10px rgba(255, 255, 255, 0.08)';
        } else {
          color = 'rgba(104, 112, 126, 0.88)';
          shadow = '0 1px 14px rgba(0, 0, 0, 0.5)';
        }
      }
      document.documentElement.style.setProperty('--logo-color', color);
      document.documentElement.style.setProperty('--logo-shadow', shadow);
    },

    drawFrame() {
      const bg = state.settings.background || DEFAULT_BG;
      if (bg.mode === 'custom' && state.settings.bgFile && state.settings.bgFile.exists) return;

      const c1 = hexToRgb01(bg.color1 || DEFAULT_BG.color1);
      const c2 = hexToRgb01(bg.color2 || DEFAULT_BG.color2);
      const contrast = clamp(Number(bg.contrast != null ? bg.contrast : 0.45), 0, 1);
      const scale = clamp(Number(bg.scale != null ? bg.scale : 1.1), 0.5, 2.5);
      const mPow = bg.cursor ? clamp(Number(bg.cursorPower != null ? bg.cursorPower : 0.65), 0, 1) * this.activePointer : 0;

      if (this.gl) {
        const gl = this.gl;
        const u = this.uniforms;
        gl.uniform2f(u.res, this.glCanvas.width, this.glCanvas.height);
        gl.uniform1f(u.time, this.time);
        gl.uniform2f(u.mouse, this.px, this.py);
        gl.uniform1f(u.mousePower, mPow);
        gl.uniform3f(u.c1, c1[0], c1[1], c1[2]);
        gl.uniform3f(u.c2, c2[0], c2[1], c2[2]);
        gl.uniform1f(u.contrast, contrast);
        gl.uniform1f(u.scale, scale);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      } else if (this.c2dCtx) {
        const ctx = this.c2dCtx;
        const w = this.c2d.width;
        const h = this.c2d.height;
        const toCss = (arr, a) => `rgba(${Math.round(arr[0] * 255)}, ${Math.round(arr[1] * 255)}, ${Math.round(arr[2] * 255)}, ${a})`;
        ctx.fillStyle = toCss(c1, 1);
        ctx.fillRect(0, 0, w, h);
        const mx = (0.5 + Math.sin(this.time * 0.45) * 0.18 + (this.px - 0.5) * mPow * 0.45) * w;
        const my = (0.5 + Math.cos(this.time * 0.37) * 0.16 + (this.py - 0.5) * mPow * 0.45) * h;
        const g1 = ctx.createRadialGradient(mx, my, 0, mx, my, Math.max(w, h) * (0.55 / Math.sqrt(scale)));
        g1.addColorStop(0, toCss(c2, 0.35 + contrast * 0.48));
        g1.addColorStop(1, toCss(c1, 0));
        ctx.fillStyle = g1;
        ctx.fillRect(0, 0, w, h);

        const ox = (0.5 - Math.cos(this.time * 0.31) * 0.25) * w;
        const oy = (0.5 + Math.sin(this.time * 0.29) * 0.22) * h;
        const g2 = ctx.createRadialGradient(ox, oy, 0, ox, oy, Math.max(w, h) * 0.65);
        g2.addColorStop(0, toCss(c2, 0.22 + contrast * 0.32));
        g2.addColorStop(1, toCss(c1, 0));
        ctx.fillStyle = g2;
        ctx.fillRect(0, 0, w, h);
      }
    },

    stopLoop() {
      if (this.rafId) {
        cancelAnimationFrame(this.rafId);
        this.rafId = 0;
      }
      this.lastTs = 0;
    },

    ensureLoop() {
      if (this.rafId || document.hidden) return;
      const bg = state.settings.background || DEFAULT_BG;
      if (bg.mode === 'custom' && state.settings.bgFile && state.settings.bgFile.exists) return;
      this.lastTs = performance.now();
      const tick = (ts) => {
        const dt = Math.min(0.05, Math.max(0.001, (ts - this.lastTs) / 1000));
        this.lastTs = ts;
        const curBg = state.settings.background || DEFAULT_BG;
        if (curBg.mode === 'custom' && state.settings.bgFile && state.settings.bgFile.exists) {
          this.stopLoop();
          return;
        }
        if (curBg.alive) {
          this.time += dt * clamp(Number(curBg.speed != null ? curBg.speed : 1), 0, 3) * 0.85;
        }
        const lerp = 1 - Math.exp(-dt * 6.5);
        this.px += (this.tpx - this.px) * lerp;
        this.py += (this.tpy - this.py) * lerp;
        this.drawFrame();

        const movingPointer = Math.abs(this.tpx - this.px) > 0.0015 || Math.abs(this.tpy - this.py) > 0.0015;
        if (curBg.alive || (curBg.cursor && movingPointer)) {
          this.rafId = requestAnimationFrame(tick);
        } else {
          this.rafId = 0;
        }
      };
      this.rafId = requestAnimationFrame(tick);
    },
  };

  /* ==================== Синхронизация данных ==================== */

  function syncGlassVisuals() {
    const g = state.settings.glass || DEFAULT_GLASS;
    const finish = (g.finish === 'gloss' || g.finish === 'matte') ? g.finish : 'satin';
    const baseHex = normHex(g.tint) || DEFAULT_GLASS.tint;
    const opacity = clamp(Number(g.opacity != null ? g.opacity : DEFAULT_GLASS.opacity), 0.12, 0.92);
    const tone = clamp(Number(g.tone != null ? g.tone : 0), -1, 1);
    const blur = clamp(Number(g.blur != null ? g.blur : DEFAULT_GLASS.blur), 0, 40);

    let r = parseInt(baseHex.slice(1, 3), 16);
    let gr = parseInt(baseHex.slice(3, 5), 16);
    let b = parseInt(baseHex.slice(5, 7), 16);

    if (tone < 0) {
      const k = 1 - Math.abs(tone) * 0.88;
      r = Math.round(r * k);
      gr = Math.round(gr * k);
      b = Math.round(b * k);
    } else if (tone > 0) {
      const k = tone * 0.72;
      r = Math.round(r + (255 - r) * k);
      gr = Math.round(gr + (255 - gr) * k);
      b = Math.round(b + (255 - b) * k);
    }

    const lum = (0.2126 * r + 0.7152 * gr + 0.0722 * b) / 255;
    const isLight = lum > 0.56 && opacity > 0.44;
    document.body.classList.toggle('glass-light', isLight);

    const hr = Math.min(255, r + (isLight ? 10 : 12));
    const hg = Math.min(255, gr + (isLight ? 10 : 12));
    const hb = Math.min(255, b + (isLight ? 10 : 14));

    const modalA = clamp(opacity + 0.22, 0.28, 0.95);
    const toastA = clamp(opacity + 0.30, 0.52, 0.96);
    const hoverA = clamp(opacity + 0.09, 0.20, 0.95);

    let sat = 130;
    let sheen = 'none';
    let line = isLight ? 'rgba(15, 20, 32, 0.14)' : 'rgba(255, 255, 255, 0.09)';
    let lineStrong = isLight ? 'rgba(15, 20, 32, 0.24)' : 'rgba(255, 255, 255, 0.16)';
    let shadow = isLight
      ? '0 18px 46px rgba(0, 0, 0, 0.22), inset 0 1px 0 rgba(255, 255, 255, 0.55)'
      : '0 22px 60px rgba(0, 0, 0, 0.44), inset 0 1px 0 rgba(255, 255, 255, 0.08)';
    let shadowSm = isLight
      ? '0 10px 26px rgba(0, 0, 0, 0.18), inset 0 1px 0 rgba(255, 255, 255, 0.50)'
      : '0 10px 28px rgba(0, 0, 0, 0.32), inset 0 1px 0 rgba(255, 255, 255, 0.06)';

    if (finish === 'gloss') {
      sat = 180;
      sheen = isLight
        ? 'linear-gradient(155deg, rgba(255,255,255,0.44) 0%, rgba(255,255,255,0.12) 38%, rgba(255,255,255,0) 64%, rgba(255,255,255,0.14) 100%)'
        : 'linear-gradient(155deg, rgba(255,255,255,0.16) 0%, rgba(255,255,255,0.035) 38%, rgba(255,255,255,0) 64%, rgba(255,255,255,0.05) 100%)';
      line = isLight ? 'rgba(255, 255, 255, 0.48)' : 'rgba(255, 255, 255, 0.22)';
      lineStrong = isLight ? 'rgba(255, 255, 255, 0.72)' : 'rgba(255, 255, 255, 0.34)';
      shadow = isLight
        ? '0 22px 56px rgba(0, 0, 0, 0.26), inset 0 1px 0 rgba(255, 255, 255, 0.85), inset 0 -1px 0 rgba(15, 20, 32, 0.08)'
        : '0 24px 64px rgba(0, 0, 0, 0.48), inset 0 1px 0 rgba(255, 255, 255, 0.30), inset 0 -1px 0 rgba(255, 255, 255, 0.06)';
      shadowSm = isLight
        ? '0 12px 30px rgba(0, 0, 0, 0.22), inset 0 1px 0 rgba(255, 255, 255, 0.78)'
        : '0 12px 30px rgba(0, 0, 0, 0.38), inset 0 1px 0 rgba(255, 255, 255, 0.26)';
    } else if (finish === 'matte') {
      sat = 90;
      sheen = isLight
        ? 'linear-gradient(180deg, rgba(255,255,255,0.08) 0%, rgba(0,0,0,0.04) 100%)'
        : 'linear-gradient(180deg, rgba(255,255,255,0.028) 0%, rgba(0,0,0,0.04) 100%)';
      line = isLight ? 'rgba(15, 20, 32, 0.11)' : 'rgba(255, 255, 255, 0.065)';
      lineStrong = isLight ? 'rgba(15, 20, 32, 0.18)' : 'rgba(255, 255, 255, 0.12)';
      shadow = isLight
        ? '0 14px 36px rgba(0, 0, 0, 0.16), inset 0 0 0 1px rgba(255, 255, 255, 0.12)'
        : '0 18px 46px rgba(0, 0, 0, 0.36), inset 0 0 0 1px rgba(255, 255, 255, 0.02)';
      shadowSm = isLight
        ? '0 8px 22px rgba(0, 0, 0, 0.14)'
        : '0 8px 24px rgba(0, 0, 0, 0.28)';
    }

    const root = document.documentElement.style;
    root.setProperty('--glass', `rgba(${r}, ${gr}, ${b}, ${opacity.toFixed(3)})`);
    root.setProperty('--glass-strong', `rgba(${r}, ${gr}, ${b}, ${clamp(opacity + 0.24, 0.4, 0.96).toFixed(3)})`);
    root.setProperty('--glass-modal', `rgba(${r}, ${gr}, ${b}, ${modalA.toFixed(3)})`);
    root.setProperty('--glass-toast', `rgba(${r}, ${gr}, ${b}, ${toastA.toFixed(3)})`);
    root.setProperty('--glass-tile-hover', `rgba(${hr}, ${hg}, ${hb}, ${hoverA.toFixed(3)})`);
    root.setProperty('--glass-blur', Math.round(blur) + 'px');
    root.setProperty('--glass-sat', sat + '%');
    root.setProperty('--glass-sheen', sheen);
    root.setProperty('--line', line);
    root.setProperty('--line-strong', lineStrong);
    root.setProperty('--shadow', shadow);
    root.setProperty('--shadow-sm', shadowSm);
  }

  function applyIncomingSettings(s) {
    if (!s) return;
    state.settings.autostart = !!s.autostart;
    state.settings.closeToTray = !!s.closeToTray;
    state.settings.startMinimized = !!s.startMinimized;
    state.settings.trayAvailable = s.trayAvailable !== false;
    state.settings.settingsError = s.settingsError || null;
    if (s.background) {
      state.settings.background = Object.assign({}, DEFAULT_BG, s.background);
    }
    if (s.glass) {
      state.settings.glass = Object.assign({}, DEFAULT_GLASS, s.glass);
    }
    if (Array.isArray(s.bgPresets)) {
      state.settings.bgPresets = s.bgPresets;
    }
    state.settings.bgFile = s.bgFile || null;
    if (typeof s.gameAutoSwitch === 'boolean') {
      state.settings.gameAutoSwitch = s.gameAutoSwitch;
    }
    if (Array.isArray(s.gamePresets)) {
      state.settings.gamePresets = s.gamePresets;
    }
    if ('activeGamePreset' in s) {
      state.settings.activeGamePreset = s.activeGamePreset || null;
    }
    if ('foregroundExe' in s) {
      state.settings.foregroundExe = s.foregroundExe || null;
    }
    bgEngine.syncVisuals();
    syncGlassVisuals();
  }

  function updateCloseTooltip() {
    const btn = document.getElementById('btn-win-close');
    if (!btn) return;
    if (state.settings.closeToTray && state.settings.trayAvailable) {
      btn.title = 'Свернуть в трей';
    } else {
      btn.title = 'Закрыть';
    }
  }

  function buildDraftFromZone(z) {
    const cur = z.current || {};
    const supportedModes = (z.modes || []).filter((m) => m.supported);
    const defaultMode = (cur.mode && supportedModes.some((m) => m.id === cur.mode))
      ? cur.mode
      : (supportedModes[0] ? supportedModes[0].id : 'off');
    return {
      mode: defaultMode,
      color: normHex(cur.color) || '#7da6ff',
      color2: normHex(cur.color2) || '#4ce08a',
      period: Number(cur.period) > 0 ? Number(cur.period) : 4000,
      intensity: Number(cur.intensity) > 0 ? Number(cur.intensity) : 100,
    };
  }

  function syncDrafts() {
    state.drafts = {};
    state.baseDrafts = {};
    state.lightErr = {};
    if (!state.info || !state.info.lighting) return;
    for (const z of state.info.lighting.zones) {
      const fresh = buildDraftFromZone(z);
      state.drafts[z.index] = Object.assign({}, fresh);
      state.baseDrafts[z.index] = Object.assign({}, fresh);
    }
  }

  function syncDpiState() {
    const info = state.info;
    state.dpiErr = '';
    state.dpiStatus = 'idle';
    state.dpiStatusText = '';
    if (!info || !info.dpi) {
      state.dpiStages = [];
      return;
    }
    const curLive = Number(info.dpi.current) || 800;
    state.dpiSingleVal = curLive;
    const ds = info.dpiStages;
    if (ds && ds.supported && Array.isArray(ds.stages) && ds.stages.length > 0) {
      state.dpiStages = ds.stages.slice(0, 5).map(Number);
      state.dpiDefaultIdx = clamp(Number(ds.defaultIndex) || 0, 0, state.dpiStages.length - 1);
      state.dpiShiftIdx = clamp(Number(ds.shiftIndex) || 0, 0, state.dpiStages.length - 1);
      const match = state.dpiStages.indexOf(curLive);
      state.dpiActiveIdx = match >= 0 ? match : state.dpiDefaultIdx;
      state.dpiInputText = String(state.dpiStages[state.dpiActiveIdx]);
    } else {
      state.dpiStages = [];
      state.dpiActiveIdx = 0;
      state.dpiInputText = String(curLive);
    }
  }

  /* ==================== Анимации и скользящие индикаторы ==================== */

  const slideRects = new Map();

  function animateSlideIndicator(container, selector, key, activeEl) {
    if (!container) return;
    let ind = container.querySelector('.slide-ind');
    if (!activeEl) {
      if (ind) ind.style.opacity = '0';
      return;
    }
    if (!ind) {
      ind = document.createElement('span');
      ind.className = 'slide-ind';
      ind.setAttribute('aria-hidden', 'true');
      container.insertBefore(ind, container.firstChild);
    }
    const next = {
      x: Math.round(activeEl.offsetLeft * 10) / 10,
      y: Math.round(activeEl.offsetTop * 10) / 10,
      w: Math.round(activeEl.offsetWidth * 10) / 10,
      h: Math.round(activeEl.offsetHeight * 10) / 10,
    };
    const prev = slideRects.get(key);
    slideRects.set(key, next);

    if (next.w <= 0 || next.h <= 0) return;
    const apply = (r) => {
      ind.style.width = r.w + 'px';
      ind.style.height = r.h + 'px';
      ind.style.transform = 'translate3d(' + r.x + 'px,' + r.y + 'px,0)';
    };

    if (prev && (Math.abs(prev.x - next.x) > 0.5 || Math.abs(prev.w - next.w) > 0.5 || Math.abs(prev.y - next.y) > 0.5)) {
      ind.style.transition = 'none';
      ind.style.opacity = '1';
      apply(prev);
      void ind.offsetWidth;
      ind.style.transition = '';
      requestAnimationFrame(() => apply(next));
    } else {
      ind.style.transition = 'none';
      ind.style.opacity = '1';
      apply(next);
      requestAnimationFrame(() => { ind.style.transition = ''; });
    }
  }

  function syncSegmentedIndicators(scope) {
    const root = scope || document;
    root.querySelectorAll('.modal-tabs').forEach((c, idx) => {
      const k = c.getAttribute('data-ind-key') || ('mtabs-' + idx);
      animateSlideIndicator(c, '.modal-tab', k, c.querySelector('.modal-tab.active'));
    });
    root.querySelectorAll('.mode-seg').forEach((c, idx) => {
      const k = c.getAttribute('data-ind-key') || ('seg-' + idx);
      animateSlideIndicator(c, '.seg-btn', k, c.querySelector('.seg-btn.active'));
    });
  }

  function updateRangeFill(input) {
    if (!input || input.type !== 'range') return;
    const min = Number(input.min);
    const max = Number(input.max);
    const val = Number(input.value);
    if (!Number.isFinite(min) || !Number.isFinite(max) || max <= min) return;
    const pct = clamp(((val - min) / (max - min)) * 100, 0, 100);
    input.style.setProperty('--range-pct', pct.toFixed(2) + '%');
  }

  function syncAllRangeFills(scope) {
    const root = scope || document;
    root.querySelectorAll('input[type="range"]').forEach((inp) => {
      updateRangeFill(inp);
      if (!inp.__rghubFillBound) {
        inp.__rghubFillBound = true;
        inp.addEventListener('input', () => updateRangeFill(inp));
      }
    });
  }

  function pulseDpiNum() {
    const el = document.getElementById('dpi-big-num');
    if (!el) return;
    el.classList.remove('is-pop');
    void el.offsetWidth;
    el.classList.add('is-pop');
  }

  function goTab(next) {
    if (!next || next === state.tab) return;
    const tabs = deviceTabs();
    if (next === 'device') {
      state.viewDir = 'left';
    } else if (state.tab === 'device') {
      state.viewDir = 'up';
    } else {
      const prevIdx = tabs.findIndex((t) => t.id === state.tab);
      const nextIdx = tabs.findIndex((t) => t.id === next);
      state.viewDir = (prevIdx >= 0 && nextIdx >= 0)
        ? (nextIdx > prevIdx ? 'right' : 'left')
        : 'up';
    }
    state.tab = next;
    if (next === 'dpi' && !state.gameScan.loaded && !state.gameScan.loading) {
      scanGames(false);
    }
    render();
  }

  function cancelModalClose() {
    if (state.modalCloseTimer) {
      clearTimeout(state.modalCloseTimer);
      state.modalCloseTimer = null;
    }
  }

  function hasButtonsConfig() {
    const info = state.info;
    return !!(info && info.caps && info.caps.buttons && info.buttons && info.buttons.supported && Array.isArray(info.buttons.slots) && info.buttons.slots.length > 0);
  }

  function deviceTabs() {
    const info = state.info;
    if (!info || !info.caps) return [];
    const tabs = [];
    if (info.caps.lighting && info.lighting) tabs.push({ id: 'lighting', label: 'Подсветка', icon: ICONS.light });
    if (info.caps.dpi && info.dpi) tabs.push({ id: 'dpi', label: 'DPI', icon: ICONS.dpi });
    if (hasButtonsConfig()) tabs.push({ id: 'buttons', label: 'Кнопки', icon: ICONS.buttons });
    if (info.caps.rate && info.rate) tabs.push({ id: 'rate', label: 'Отклик', icon: ICONS.rate });
    if (info.caps.mode && info.mode) tabs.push({ id: 'mode', label: 'Профиль', icon: ICONS.mode });
    return tabs;
  }

  function firstTab() {
    const tabs = deviceTabs();
    return tabs.length ? tabs[0].id : 'device';
  }

  function applyDevicePayload(data) {
    state.devices = Array.isArray(data.devices) ? data.devices : [];
    state.selectedKey = data.selected || null;
    state.info = data.info || null;
    state.infoError = data.infoError || null;
    syncDrafts();
    syncDpiState();
    const tabs = deviceTabs();
    if (state.tab !== 'device' && !tabs.some((t) => t.id === state.tab)) {
      state.tab = 'device';
    }
  }

  async function refreshDevices() {
    state.busy = true;
    render();
    try {
      const res = await call('refresh', { keepKey: state.selectedKey });
      applyDevicePayload(res.device || {});
      if (res.settings) applyIncomingSettings(res.settings);
    } catch (e) {
      toast(e.message, 'error');
    } finally {
      state.busy = false;
      render();
    }
  }

  async function enterDevice(key) {
    if (state.selectedKey === key && state.info) {
      goTab(firstTab());
      return;
    }
    state.busy = true;
    render();
    try {
      const res = await call('select', { key });
      state.selectedKey = key;
      state.info = res.info || null;
      state.infoError = null;
      syncDrafts();
      syncDpiState();
      const targetTab = firstTab();
      state.viewDir = 'up';
      state.tab = targetTab;
      if (targetTab === 'dpi' && !state.gameScan.loaded && !state.gameScan.loading) {
        scanGames(false);
      }
    } catch (e) {
      state.infoError = e.message;
      toast(e.message, 'error');
    } finally {
      state.busy = false;
      render();
    }
  }

  /* ==================== Сохранение фона ==================== */

  function patchBackground(patch, immediateSave) {
    state.settings.background = Object.assign({}, state.settings.background, patch);
    bgEngine.syncVisuals();
    if (state.bgSaveTimer) {
      clearTimeout(state.bgSaveTimer);
      state.bgSaveTimer = null;
    }
    const doSave = () => {
      call('settings_set', { background: state.settings.background }).then((res) => {
        if (res && res.settings) {
          state.settings.settingsError = res.settings.settingsError || null;
          state.settings.bgFile = res.settings.bgFile || null;
          bgEngine.syncVisuals();
        }
      }).catch((e) => toast(e.message, 'error'));
    };
    if (immediateSave) doSave();
    else state.bgSaveTimer = setTimeout(doSave, 260);
  }

  function patchGlass(patch, immediateSave) {
    state.settings.glass = Object.assign({}, state.settings.glass, patch);
    syncGlassVisuals();
    if (state.glassSaveTimer) {
      clearTimeout(state.glassSaveTimer);
      state.glassSaveTimer = null;
    }
    const doSave = () => {
      call('settings_set', { glass: state.settings.glass }).then((res) => {
        if (res && res.settings) {
          state.settings.settingsError = res.settings.settingsError || null;
        }
      }).catch((e) => toast(e.message, 'error'));
    };
    if (immediateSave) doSave();
    else state.glassSaveTimer = setTimeout(doSave, 220);
  }

  function bgMatchesPreset(cur, p) {
    if (!cur || !p || !p.background) return false;
    const b = p.background;
    if ((cur.mode || 'obsidian') !== (b.mode || 'obsidian')) return false;
    if (cur.mode === 'custom') {
      return (cur.customPath || '') === (b.customPath || '')
        && Math.abs(Number(cur.veil) - Number(b.veil)) < 0.01
        && Math.abs(Number(cur.blur) - Number(b.blur)) < 0.5
        && (cur.logoTone || 'auto') === (b.logoTone || 'auto');
    }
    return (normHex(cur.color1) === normHex(b.color1))
      && (normHex(cur.color2) === normHex(b.color2))
      && Math.abs(Number(cur.contrast) - Number(b.contrast)) < 0.02
      && Math.abs(Number(cur.scale) - Number(b.scale)) < 0.05
      && Math.abs(Number(cur.speed) - Number(b.speed)) < 0.05
      && Math.abs(Number(cur.veil) - Number(b.veil)) < 0.01
      && Math.abs(Number(cur.blur) - Number(b.blur)) < 0.5
      && !!cur.alive === !!b.alive
      && !!cur.cursor === !!b.cursor
      && (cur.logoTone || 'auto') === (b.logoTone || 'auto');
  }

  /* ==================== Автоприменение DPI ==================== */

  function hasWritableStages() {
    return !!(state.info && state.info.dpiStages && state.info.dpiStages.supported && state.info.dpiStages.writable && state.dpiStages.length > 0);
  }

  function updateDpiStatusDom() {
    const chip = document.getElementById('dpi-status-chip');
    if (!chip) return;
    const map = {
      idle: { cls: '', text: 'Автосохранение' },
      pending: { cls: 'busy', text: 'Изменяется…' },
      saving: { cls: 'busy', text: 'Сохраняется…' },
      saved: { cls: 'ok', text: state.dpiStatusText || 'Сохранено' },
      error: { cls: 'err', text: state.dpiStatusText || 'Ошибка' },
    };
    const m = map[state.dpiStatus] || map.idle;
    chip.className = 'status-chip ' + m.cls;
    chip.innerHTML = '<i class="dot" aria-hidden="true"></i><span>' + esc(m.text) + '</span>';
  }

  function scheduleDpiSave(delayMs, activateDpiVal) {
    if (state.dpiSaveTimer) {
      clearTimeout(state.dpiSaveTimer);
      state.dpiSaveTimer = null;
    }
    state.dpiStatus = 'pending';
    updateDpiStatusDom();
    state.dpiSaveTimer = setTimeout(() => {
      state.dpiSaveTimer = null;
      executeDpiSave(activateDpiVal);
    }, delayMs);
  }

  async function executeDpiSave(activateDpiVal) {
    if (!state.selectedKey) return;
    const seq = ++state.dpiReqSeq;
    state.dpiStatus = 'saving';
    state.dpiErr = '';
    updateDpiStatusDom();

    try {
      if (hasWritableStages()) {
        const res = await call('dpi_stages_set', {
          key: state.selectedKey,
          stages: state.dpiStages.slice(),
          defaultIndex: state.dpiDefaultIdx,
          shiftIndex: state.dpiShiftIdx,
          activateDpi: activateDpiVal != null ? activateDpiVal : state.dpiStages[state.dpiActiveIdx],
        });
        if (seq !== state.dpiReqSeq) return;
        if (res.dpiStages) {
          state.info.dpiStages = res.dpiStages;
        }
        if (res.dpi) {
          state.info.dpi = res.dpi;
        }
        state.dpiStatus = 'saved';
        state.dpiStatusText = 'Сохранено';
        updateDpiStatusDom();
      } else {
        const val = state.dpiSingleVal;
        const res = await call('dpi_set', { key: state.selectedKey, dpi: val, sensor: 0 });
        if (seq !== state.dpiReqSeq) return;
        if (res.dpi) state.info.dpi = res.dpi;
        state.dpiStatus = 'saved';
        state.dpiStatusText = 'Применено';
        updateDpiStatusDom();
      }
    } catch (e) {
      if (seq !== state.dpiReqSeq) return;
      state.dpiStatus = 'error';
      state.dpiStatusText = 'Не сохранено';
      state.dpiErr = e.message;
      updateDpiStatusDom();
      const errBox = document.getElementById('dpi-err');
      if (errBox) {
        errBox.textContent = e.message;
        errBox.hidden = false;
      }
    }
  }

  async function switchLiveDpiOnly(val) {
    if (!state.selectedKey) return;
    const seq = ++state.dpiReqSeq;
    state.dpiStatus = 'saving';
    updateDpiStatusDom();
    try {
      const res = await call('dpi_set', { key: state.selectedKey, dpi: val, sensor: 0 });
      if (seq !== state.dpiReqSeq) return;
      if (res.dpi) state.info.dpi = res.dpi;
      state.dpiStatus = 'saved';
      state.dpiStatusText = fmtNum(val) + ' DPI';
      updateDpiStatusDom();
    } catch (e) {
      if (seq !== state.dpiReqSeq) return;
      state.dpiStatus = 'error';
      state.dpiStatusText = 'Ошибка';
      updateDpiStatusDom();
      toast(e.message, 'error');
    }
  }

  /* ==================== Рендер дока ==================== */

  function renderDock() {
    const el = document.getElementById('tabs');
    if (!el) return;
    const tabs = deviceTabs();
    const parts = [];

    if (state.tab === 'device' || !state.info) {
      parts.push(
        '<button class="tab active" type="button" role="tab" aria-selected="true" data-tab="device">' +
          ICONS.mouse + '<span>Устройства</span>' +
        '</button>'
      );
    } else {
      parts.push(
        '<button class="tab tab-back" type="button" data-tab="device" title="К списку устройств" aria-label="К списку устройств">' +
          ICONS.back +
        '</button>'
      );
      for (const t of tabs) {
        const active = state.tab === t.id;
        const dot = (t.id === 'lighting' && anyLightDirty())
          ? '<i class="tab-dot" aria-hidden="true"></i>'
          : (t.id === 'dpi' && state.settings.activeGamePreset)
            ? '<i class="tab-dot ok" aria-hidden="true"></i>'
            : '';
        parts.push(
          '<button class="tab' + (active ? ' active' : '') + '" type="button" role="tab" aria-selected="' + active + '" data-tab="' + t.id + '">' +
            t.icon + '<span>' + esc(t.label) + '</span>' + dot +
          '</button>'
        );
      }
    }

    el.innerHTML = parts.join('');
    el.querySelectorAll('.tab').forEach((btn) => {
      btn.addEventListener('click', () => {
        const next = btn.getAttribute('data-tab');
        if (next && next !== state.tab) goTab(next);
      });
    });

    const dockKey = (state.tab === 'device' || !state.info) ? 'dock-home' : 'dock-dev';
    animateSlideIndicator(el, '.tab', dockKey, el.querySelector('.tab.active'));
  }

  /* ==================== Экран: Устройства (Главная) ==================== */

  function renderDeviceView() {
    const devices = state.devices;
    let html = '';

    html += '<div class="section-head">' +
      '<div>' +
        '<h1 class="section-title">Устройства</h1>' +
        '<p class="section-sub">' + (devices.length ? ('Найдено: ' + devices.length) : 'Подключённые мыши Logitech') + '</p>' +
      '</div>' +
      '<div class="head-actions">' +
        '<button class="btn btn-refresh' + (state.busy ? ' is-spinning' : '') + '" type="button" id="btn-refresh"' + (state.busy ? ' disabled' : '') + '>' +
          ICONS.refresh + '<span>' + (state.busy ? 'Поиск…' : 'Обновить') + '</span>' +
        '</button>' +
      '</div>' +
    '</div>';

    if (state.infoError && devices.length) {
      html += '<div class="banner error"><span>' + esc(state.infoError) + '</span></div>';
    }

    if (!devices.length) {
      html += '<section class="card empty-card">' +
        '<div class="empty-ico">' + ICONS.mouse + '</div>' +
        '<h2>Устройства не найдены</h2>' +
        '<p>Проверьте подключение мыши или ресивера и нажмите «Обновить».</p>' +
        '<button class="btn primary" type="button" id="btn-refresh-empty"' + (state.busy ? ' disabled' : '') + '>Обновить</button>' +
      '</section>';
      return html;
    }

    html += '<div class="device-grid">';
    for (const d of devices) {
      const sel = d.key === state.selectedKey;
      const summaryLine = (sel && state.info) ? buildDeviceQuickLine(state.info) : (d.kind || 'Устройство');
      html += '<button class="dev-tile' + (sel ? ' selected' : '') + '" type="button" data-dev="' + esc(d.key) + '">' +
        '<div class="dev-top">' +
          '<span class="dev-ico">' + ICONS.mouse + '</span>' +
          '<span class="dev-conn">' + esc(d.connection || 'USB') + '</span>' +
        '</div>' +
        '<div>' +
          '<h2 class="dev-name">' + esc(d.name) + '</h2>' +
          '<div class="dev-meta">' +
            '<span>' + esc(d.vidpid || '') + '</span>' +
          '</div>' +
        '</div>' +
        '<div class="dev-foot">' +
          '<span>' + esc(summaryLine) + '</span>' +
          '<span class="dev-enter"><span>Открыть</span>' + ICONS.arrowRight + '</span>' +
        '</div>' +
      '</button>';
    }
    html += '</div>';

    return html;
  }

  function buildDeviceQuickLine(info) {
    const bits = [];
    if (info.dpi) bits.push(fmtNum(info.dpi.current) + ' DPI');
    if (info.rate) bits.push(info.rate.currentHz + ' Гц');
    if (info.mode) bits.push(info.mode.id === 'onboard' ? 'Память мыши' : 'Режим ПК');
    return bits.length ? bits.join(' · ') : 'Готово к настройке';
  }

  /* ==================== Экран: Подсветка ==================== */

  function renderLightingView() {
    const lighting = state.info && state.info.lighting;
    if (!lighting) return '<section class="card"><p class="section-sub">Подсветка не поддерживается.</p></section>';

    const zones = lighting.zones || [];
    let html = '<div class="section-head">' +
      '<div>' +
        '<h1 class="section-title">Подсветка</h1>' +
        '<p class="section-sub">Зон: ' + zones.length + '</p>' +
      '</div>' +
    '</div>';

    html += '<div class="zones-grid' + (zones.length <= 1 ? ' single' : '') + '">';
    for (const z of zones) {
      const d = state.drafts[z.index] || buildDraftFromZone(z);
      const b = state.baseDrafts[z.index] || d;
      const dirty = !draftEquals(d, b);
      const busy = !!state.lightBusy[z.index];
      const err = state.lightErr[z.index] || '';
      const modeObj = (z.modes || []).find((m) => m.id === d.mode);
      const cur = z.current || {};
      const showColor = d.mode === 'static' || d.mode === 'breathe' || d.mode === 'wave';
      const showColor2 = d.mode === 'wave';
      const showPeriod = (d.mode === 'breathe' || d.mode === 'cycle' || d.mode === 'wave') && modeObj && modeObj.unit > 0;
      const showIntensity = d.mode === 'breathe' || d.mode === 'cycle' || d.mode === 'wave';
      const swatchColor = cur.mode === 'off' ? 'transparent' : (normHex(cur.color) || d.color);

      html += '<section class="card zone-card" data-zone="' + z.index + '">' +
        '<div class="zone-head">' +
          '<div>' +
            '<h2 class="zone-title">' + esc(z.title) + '</h2>' +
            '<div class="zone-now">' +
              '<i class="zone-swatch" style="background:' + esc(swatchColor) + '"></i>' +
              '<span>' + esc(cur.text || '—') + '</span>' +
            '</div>' +
          '</div>' +
          '<span class="zone-tag">' + (z.persist ? 'В памяти' : 'До отключения') + '</span>' +
        '</div>' +

        '<div class="mode-seg" role="group" aria-label="Режим">' +
          (z.modes || []).map((m) => {
            if (!m.supported) return '';
            return '<button class="seg-btn' + (d.mode === m.id ? ' active' : '') + '" type="button" data-zmode="' + esc(m.id) + '">' + esc(m.label) + '</button>';
          }).join('') +
        '</div>';

      if (showColor) {
        html += '<div class="field">' +
          '<div class="field-row"><span>' + (showColor2 ? 'Цвет 1' : 'Цвет') + '</span></div>' +
          '<div class="color-row">' +
            '<label class="color-picker"><input type="color" data-zcolor="1" value="' + esc(d.color) + '"></label>' +
            '<input class="hex-input" type="text" maxlength="7" spellcheck="false" data-zhex="1" value="' + esc(d.color) + '">' +
            '<div class="swatches">' +
              LIGHT_SWATCHES.map((sw) => '<button class="sw" type="button" style="background:' + sw + '" data-zsw="' + sw + '" data-swslot="1" title="' + sw + '" aria-label="' + sw + '"></button>').join('') +
            '</div>' +
          '</div>' +
        '</div>';
      }

      if (showColor2) {
        html += '<div class="field">' +
          '<div class="field-row"><span>Цвет 2</span></div>' +
          '<div class="color-row">' +
            '<label class="color-picker"><input type="color" data-zcolor="2" value="' + esc(d.color2) + '"></label>' +
            '<input class="hex-input" type="text" maxlength="7" spellcheck="false" data-zhex="2" value="' + esc(d.color2) + '">' +
          '</div>' +
        '</div>';
      }

      if (showPeriod) {
        const isMs = modeObj.unit === 1;
        const pMin = isMs ? 500 : 10;
        const pMax = isMs ? 16000 : 255;
        const pStep = isMs ? 100 : 5;
        const pVal = clamp(Number(d.period) || (isMs ? 4000 : 80), pMin, pMax);
        const pText = isMs ? ((pVal / 1000).toFixed(1) + ' с') : String(pVal);
        html += '<div class="field">' +
          '<div class="field-row"><span>Период</span><span class="field-val" data-zperiod-val>' + esc(pText) + '</span></div>' +
          '<input type="range" data-zperiod min="' + pMin + '" max="' + pMax + '" step="' + pStep + '" value="' + pVal + '">' +
        '</div>';
      }

      if (showIntensity) {
        const iv = clamp(Number(d.intensity) || 100, 10, 100);
        html += '<div class="field">' +
          '<div class="field-row"><span>Яркость</span><span class="field-val" data-zint-val>' + iv + '%</span></div>' +
          '<input type="range" data-zint min="10" max="100" step="5" value="' + iv + '">' +
        '</div>';
      }

      if (err) {
        html += '<div class="field-err" data-zerr>' + esc(err) + '</div>';
      } else {
        html += '<div class="field-err" data-zerr hidden></div>';
      }

      html += '<div class="zone-foot">' +
        '<span class="zone-dirty' + (dirty ? ' on' : '') + '">' + (dirty ? 'Есть изменения' : 'Применено') + '</span>' +
        '<button class="btn primary sm" type="button" data-zapply' + (!dirty || busy ? ' disabled' : '') + '>' +
          (busy ? 'Применение…' : 'Применить') +
        '</button>' +
      '</div></section>';
    }
    html += '</div>';

    return html;
  }

  /* ==================== Экран: DPI (ступени + автоприменение) ==================== */

  function renderDpiView() {
    const dpi = state.info && state.info.dpi;
    if (!dpi) return '<section class="card"><p class="section-sub">DPI не поддерживается.</p></section>';

    const ds = state.info.dpiStages;
    const useStages = hasWritableStages();
    const bounds = dpiBounds();
    const activeVal = useStages ? state.dpiStages[state.dpiActiveIdx] : state.dpiSingleVal;
    const profileNote = (ds && ds.supported)
      ? (ds.writable
          ? ('Профиль ' + ds.profileIndex + (ds.usesFactory ? ' (будет сохранён в память)' : '') + ' · кнопки DPI на мыши переключают ступени')
          : (ds.note || 'Только живой DPI'))
      : ('Диапазон ' + fmtNum(bounds.min) + '–' + fmtNum(bounds.max) + ', шаг ' + bounds.step);

    const statusMap = {
      idle: { cls: '', text: 'Автосохранение' },
      pending: { cls: 'busy', text: 'Изменяется…' },
      saving: { cls: 'busy', text: 'Сохраняется…' },
      saved: { cls: 'ok', text: state.dpiStatusText || 'Сохранено' },
      error: { cls: 'err', text: state.dpiStatusText || 'Ошибка' },
    };
    const st = statusMap[state.dpiStatus] || statusMap.idle;

    const activePreset = state.settings.activeGamePreset
      ? (state.settings.gamePresets || []).find((p) => p.id === state.settings.activeGamePreset)
      : null;

    let html = '<div class="section-head">' +
      '<div>' +
        '<h1 class="section-title">DPI</h1>' +
        '<p class="section-sub">' + esc(profileNote) + '</p>' +
      '</div>' +
      '<div class="head-actions">' +
        (activePreset
          ? '<button class="status-chip ok" type="button" id="btn-dpi-goto-game" title="Открыть пресеты игр"><i class="dot" aria-hidden="true"></i><span>' + esc(activePreset.name) + '</span></button>'
          : '') +
        '<span class="status-chip ' + st.cls + '" id="dpi-status-chip"><i class="dot" aria-hidden="true"></i><span>' + esc(st.text) + '</span></span>' +
      '</div>' +
    '</div>';

    html += '<section class="card">';

    if (useStages) {
      html += '<div class="stages-bar" id="stages-bar">';
      state.dpiStages.forEach((val, idx) => {
        const isActive = idx === state.dpiActiveIdx;
        const isDef = idx === state.dpiDefaultIdx;
        const isShift = idx === state.dpiShiftIdx;
        const canDel = state.dpiStages.length > 1;
        html += '<div class="stage-pill' + (isActive ? ' active' : '') + '" role="button" tabindex="0" data-stage="' + idx + '">' +
          '<div class="stage-top">' +
            '<span class="stage-idx">#' + (idx + 1) + '</span>' +
            (canDel ? '<button class="stage-del" type="button" data-stage-del="' + idx + '" title="Удалить ступень" aria-label="Удалить ступень ' + (idx + 1) + '">' + ICONS.x + '</button>' : '') +
          '</div>' +
          '<div class="stage-val">' + fmtNum(val) + '</div>' +
          '<div class="stage-badges">' +
            (isDef ? '<span class="mini-badge def">по ум.</span>' : '') +
            (isShift ? '<span class="mini-badge shift">снайпер</span>' : '') +
          '</div>' +
        '</div>';
      });
      if (state.dpiStages.length < 5) {
        html += '<button class="stage-add" type="button" id="btn-stage-add" title="Добавить ступень">' +
          ICONS.plus + '<span>Ещё</span>' +
        '</button>';
      }
      html += '</div>';
    }

    html += '<div class="dpi-editor"' + (useStages ? '' : ' style="border-top:0;padding-top:0;margin-top:0"') + '>' +
      '<div class="dpi-hero-row">' +
        '<div class="dpi-big">' +
          '<span class="dpi-num" id="dpi-big-num">' + fmtNum(activeVal) + '</span>' +
          '<span class="dpi-unit">DPI</span>' +
        '</div>' +
        '<div class="dpi-input-wrap">' +
          '<input class="dpi-input" id="dpi-input" type="number" min="' + bounds.min + '" max="' + bounds.max + '" step="' + bounds.step + '" value="' + esc(state.dpiInputText) + '" aria-label="Точное значение DPI">' +
        '</div>' +
      '</div>' +

      '<div class="field">' +
        '<input type="range" id="dpi-range" min="' + bounds.min + '" max="' + bounds.max + '" step="' + bounds.step + '" value="' + activeVal + '" aria-label="Ползунок DPI">' +
        '<div class="field-row"><span>' + fmtNum(bounds.min) + '</span><span>' + fmtNum(bounds.max) + '</span></div>' +
      '</div>' +

      '<div class="presets">' +
        DPI_PRESETS.filter((v) => v >= bounds.min && v <= bounds.max && (!bounds.list.length || bounds.list.includes(v)))
          .map((v) => '<button class="preset-btn' + (v === activeVal ? ' active' : '') + '" type="button" data-preset="' + v + '">' + fmtNum(v) + '</button>')
          .join('') +
      '</div>';

    if (useStages) {
      const isDef = state.dpiActiveIdx === state.dpiDefaultIdx;
      const isShift = state.dpiActiveIdx === state.dpiShiftIdx;
      html += '<div class="stage-role-row">' +
        '<button class="chip-toggle' + (isDef ? ' on-def' : '') + '" type="button" id="btn-set-def">По умолчанию</button>' +
        '<button class="chip-toggle' + (isShift ? ' on-shift' : '') + '" type="button" id="btn-set-shift">Снайпер (DPI-shift)</button>' +
      '</div>';
    }

    html += '<div class="field-err" id="dpi-err"' + (state.dpiErr ? '' : ' hidden') + '>' + esc(state.dpiErr) + '</div>' +
      '<div class="dpi-meta">' +
        '<span>Шаг сенсора: ' + bounds.step + '</span>' +
        '<span>Ступеней: ' + (useStages ? (state.dpiStages.length + ' / 5') : '1') + '</span>' +
      '</div>' +
    '</div></section>';

    html += '<div id="dpi-games-section" class="dpi-games-wrap">' + renderGamesSection() + '</div>';

    return html;
  }

  /* ==================== Экран: Отклик ==================== */

  function renderRateView() {
    const rate = state.info && state.info.rate;
    if (!rate) return '<section class="card"><p class="section-sub">Частота опроса не поддерживается.</p></section>';

    let html = '<div class="section-head">' +
      '<div>' +
        '<h1 class="section-title">Отклик</h1>' +
        '<p class="section-sub">Сейчас: ' + rate.currentHz + ' Гц</p>' +
      '</div>' +
    '</div>';

    html += '<section class="card"><div class="opt-grid">';
    for (const item of (rate.supported || [])) {
      const active = item.hz === rate.currentHz;
      const ms = (1000 / item.hz).toFixed(item.hz >= 500 ? 0 : 0);
      html += '<button class="opt-card' + (active ? ' active' : '') + '" type="button" data-rate="' + item.hz + '"' + (state.busy ? ' disabled' : '') + '>' +
        '<span class="opt-val">' + item.hz + ' Гц</span>' +
        '<span class="opt-sub">' + ms + ' мс' + (active ? ' · активна' : '') + '</span>' +
      '</button>';
    }
    html += '</div></section>';
    return html;
  }

  /* ==================== Экран: Профиль ==================== */

  function renderModeView() {
    const mode = state.info && state.info.mode;
    if (!mode) return '<section class="card"><p class="section-sub">Режим профилей не поддерживается.</p></section>';

    const options = [
      { id: 'onboard', title: 'Встроенная память', sub: 'Профили и ступени DPI хранятся в самой мыши.' },
      { id: 'host',    title: 'Режим программы',   sub: 'Параметры задаются софтом до переподключения.' },
    ];

    let html = '<div class="section-head">' +
      '<div>' +
        '<h1 class="section-title">Профиль</h1>' +
        '<p class="section-sub">' + (mode.id === 'onboard' ? 'Активен встроенный профиль' : 'Активен режим программы') + '</p>' +
      '</div>' +
    '</div>';

    html += '<section class="card"><div class="opt-grid two">';
    for (const o of options) {
      const active = mode.id === o.id;
      html += '<button class="opt-card' + (active ? ' active' : '') + '" type="button" data-mode="' + o.id + '"' + (state.busy ? ' disabled' : '') + '>' +
        '<span class="opt-title">' + esc(o.title) + '</span>' +
        '<span class="opt-sub">' + esc(o.sub) + '</span>' +
      '</button>';
    }
    html += '</div></section>';
    return html;
  }

  /* ==================== Основной рендер ==================== */

  function render() {
    renderDock();
    const view = document.getElementById('view');
    if (!view) return;

    const viewChanged = state.lastRenderedTab !== state.tab;
    state.lastRenderedTab = state.tab;

    if (state.tab === 'device' || !state.info) {
      view.innerHTML = renderDeviceView();
      bindDeviceView();
    } else if (state.tab === 'lighting') {
      view.innerHTML = renderLightingView();
      bindLightingView();
    } else if (state.tab === 'dpi') {
      view.innerHTML = renderDpiView();
      bindDpiView();
      const goGame = document.getElementById('btn-dpi-goto-game');
      if (goGame) {
        goGame.addEventListener('click', () => {
          const sec = document.getElementById('dpi-games-section');
          if (sec) sec.scrollIntoView({ behavior: 'smooth', block: 'start' });
        });
      }
    } else if (state.tab === 'buttons') {
      view.innerHTML = renderButtonsView();
      bindButtonsView();
    } else if (state.tab === 'rate') {
      view.innerHTML = renderRateView();
      bindRateView();
    } else if (state.tab === 'mode') {
      view.innerHTML = renderModeView();
      bindModeView();
    }

    syncAllRangeFills(view);
    syncSegmentedIndicators(view);

    if (viewChanged) {
      view.classList.remove('enter-right', 'enter-left', 'enter-up', 'enter-fade');
      void view.offsetWidth;
      view.classList.add('enter-' + (state.viewDir || 'up'));
      const items = view.querySelectorAll('.dev-tile, .zone-card, .btn-row, .game-row, .opt-card, .stage-pill');
      items.forEach((el, i) => {
        el.style.setProperty('--stagger', Math.min(i, 10) * 32 + 'ms');
      });
    } else {
      view.classList.remove('enter-right', 'enter-left', 'enter-up', 'enter-fade');
    }
  }

  function bindDeviceView() {
    const r1 = document.getElementById('btn-refresh');
    if (r1) r1.addEventListener('click', refreshDevices);
    const r2 = document.getElementById('btn-refresh-empty');
    if (r2) r2.addEventListener('click', refreshDevices);
    document.querySelectorAll('[data-dev]').forEach((btn) => {
      btn.addEventListener('click', () => enterDevice(btn.getAttribute('data-dev')));
    });
  }

  function bindLightingView() {
    document.querySelectorAll('[data-zone]').forEach((card) => {
      const zi = Number(card.getAttribute('data-zone'));
      const zone = state.info.lighting.zones.find((z) => z.index === zi);
      if (!zone) return;
      const d = state.drafts[zi];

      card.querySelectorAll('[data-zmode]').forEach((btn) => {
        btn.addEventListener('click', () => {
          d.mode = btn.getAttribute('data-zmode');
          state.lightErr[zi] = '';
          render();
        });
      });

      const bindColorSlot = (slot) => {
        const key = slot === '2' ? 'color2' : 'color';
        const picker = card.querySelector('[data-zcolor="' + slot + '"]');
        const hexIn = card.querySelector('[data-zhex="' + slot + '"]');
        if (picker) {
          picker.addEventListener('input', () => {
            d[key] = picker.value.toLowerCase();
            if (hexIn) {
              hexIn.value = d[key];
              hexIn.classList.remove('invalid');
            }
            updateZoneDirtyDom(card, zi);
          });
        }
        if (hexIn) {
          hexIn.addEventListener('input', () => {
            const norm = normHex(hexIn.value);
            if (norm) {
              d[key] = norm;
              if (picker) picker.value = norm;
              hexIn.classList.remove('invalid');
              const errEl = card.querySelector('[data-zerr]');
              if (errEl) { errEl.textContent = ''; errEl.hidden = true; }
              state.lightErr[zi] = '';
              updateZoneDirtyDom(card, zi);
            } else {
              hexIn.classList.add('invalid');
              const errEl = card.querySelector('[data-zerr]');
              if (errEl) { errEl.textContent = 'Формат цвета: #rrggbb'; errEl.hidden = false; }
              updateZoneDirtyDom(card, zi, true);
            }
          });
        }
      };
      bindColorSlot('1');
      bindColorSlot('2');

      card.querySelectorAll('[data-zsw]').forEach((btn) => {
        btn.addEventListener('click', () => {
          const c = btn.getAttribute('data-zsw');
          d.color = c;
          const picker = card.querySelector('[data-zcolor="1"]');
          const hexIn = card.querySelector('[data-zhex="1"]');
          if (picker) picker.value = c;
          if (hexIn) { hexIn.value = c; hexIn.classList.remove('invalid'); }
          state.lightErr[zi] = '';
          updateZoneDirtyDom(card, zi);
        });
      });

      const periodRange = card.querySelector('[data-zperiod]');
      const periodVal = card.querySelector('[data-zperiod-val]');
      if (periodRange) {
        const modeObj = (zone.modes || []).find((m) => m.id === d.mode);
        const isMs = modeObj && modeObj.unit === 1;
        periodRange.addEventListener('input', () => {
          d.period = Number(periodRange.value);
          if (periodVal) periodVal.textContent = isMs ? ((d.period / 1000).toFixed(1) + ' с') : String(d.period);
          updateZoneDirtyDom(card, zi);
        });
      }

      const intRange = card.querySelector('[data-zint]');
      const intVal = card.querySelector('[data-zint-val]');
      if (intRange) {
        intRange.addEventListener('input', () => {
          d.intensity = Number(intRange.value);
          if (intVal) intVal.textContent = d.intensity + '%';
          updateZoneDirtyDom(card, zi);
        });
      }

      const applyBtn = card.querySelector('[data-zapply]');
      if (applyBtn) {
        applyBtn.addEventListener('click', async () => {
          state.lightBusy[zi] = true;
          state.lightErr[zi] = '';
          render();
          try {
            const payload = {
              key: state.selectedKey,
              zone: zi,
              mode: d.mode,
              color: d.color,
              color2: d.color2,
              period: d.period,
              intensity: d.intensity,
            };
            const res = await call('light_set', payload);
            if (res.lighting) state.info.lighting = res.lighting;
            if (res.mode) state.info.mode = res.mode;
            const fresh = buildDraftFromZone(state.info.lighting.zones.find((x) => x.index === zi));
            state.drafts[zi] = Object.assign({}, fresh);
            state.baseDrafts[zi] = Object.assign({}, fresh);
            toast(res.message || 'Подсветка обновлена', 'success');
          } catch (e) {
            state.lightErr[zi] = e.message;
            toast(e.message, 'error');
          } finally {
            state.lightBusy[zi] = false;
            render();
          }
        });
      }
    });
  }

  function updateZoneDirtyDom(card, zi, forceInvalid) {
    const dirty = !draftEquals(state.drafts[zi], state.baseDrafts[zi]);
    const label = card.querySelector('.zone-dirty');
    const btn = card.querySelector('[data-zapply]');
    if (label) {
      label.textContent = dirty ? 'Есть изменения' : 'Применено';
      label.classList.toggle('on', dirty);
    }
    if (btn) btn.disabled = !dirty || !!forceInvalid || !!state.lightBusy[zi];
    renderDock();
  }

  function bindDpiView() {
    const useStages = hasWritableStages();
    const bounds = dpiBounds();
    const bigNum = document.getElementById('dpi-big-num');
    const range = document.getElementById('dpi-range');
    const input = document.getElementById('dpi-input');
    const errEl = document.getElementById('dpi-err');

    const syncLocalValueDom = (val) => {
      if (bigNum) bigNum.textContent = fmtNum(val);
      if (range) {
        range.value = String(val);
        updateRangeFill(range);
      }
      if (input) {
        input.value = String(val);
        input.classList.remove('invalid');
      }
      if (errEl) { errEl.textContent = ''; errEl.hidden = true; }
      state.dpiInputText = String(val);
      state.dpiErr = '';
      if (useStages) {
        const pillVal = document.querySelector('[data-stage="' + state.dpiActiveIdx + '"] .stage-val');
        if (pillVal) pillVal.textContent = fmtNum(val);
      }
      document.querySelectorAll('[data-preset]').forEach((b) => {
        b.classList.toggle('active', Number(b.getAttribute('data-preset')) === val);
      });
    };

    if (useStages) {
      document.querySelectorAll('[data-stage]').forEach((pill) => {
        const activate = () => {
          const idx = Number(pill.getAttribute('data-stage'));
          if (idx === state.dpiActiveIdx) return;
          state.dpiActiveIdx = idx;
          state.dpiInputText = String(state.dpiStages[idx]);
          render();
          pulseDpiNum();
          switchLiveDpiOnly(state.dpiStages[idx]);
        };
        pill.addEventListener('click', (e) => {
          if (e.target.closest('[data-stage-del]')) return;
          activate();
        });
        pill.addEventListener('keydown', (e) => {
          if (e.target.closest('[data-stage-del]')) return;
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            activate();
          }
        });
      });

      document.querySelectorAll('[data-stage-del]').forEach((btn) => {
        btn.addEventListener('click', (e) => {
          e.stopPropagation();
          if (state.dpiStages.length <= 1) return;
          const idx = Number(btn.getAttribute('data-stage-del'));
          state.dpiStages.splice(idx, 1);
          if (state.dpiDefaultIdx >= state.dpiStages.length) state.dpiDefaultIdx = state.dpiStages.length - 1;
          else if (idx < state.dpiDefaultIdx) state.dpiDefaultIdx--;
          if (state.dpiShiftIdx >= state.dpiStages.length) state.dpiShiftIdx = state.dpiStages.length - 1;
          else if (idx < state.dpiShiftIdx) state.dpiShiftIdx--;
          if (state.dpiActiveIdx >= state.dpiStages.length) state.dpiActiveIdx = state.dpiStages.length - 1;
          state.dpiInputText = String(state.dpiStages[state.dpiActiveIdx]);
          render();
          scheduleDpiSave(120, state.dpiStages[state.dpiActiveIdx]);
        });
      });

      const addBtn = document.getElementById('btn-stage-add');
      if (addBtn) {
        addBtn.addEventListener('click', () => {
          if (state.dpiStages.length >= 5) return;
          const last = state.dpiStages[state.dpiStages.length - 1] || 1200;
          const next = snapToDpiList(last < 3200 ? last + 800 : Math.min(bounds.max, last + 1600));
          state.dpiStages.push(next);
          state.dpiActiveIdx = state.dpiStages.length - 1;
          state.dpiInputText = String(next);
          render();
          scheduleDpiSave(120, next);
        });
      }

      const defBtn = document.getElementById('btn-set-def');
      if (defBtn) {
        defBtn.addEventListener('click', () => {
          if (state.dpiDefaultIdx === state.dpiActiveIdx) return;
          state.dpiDefaultIdx = state.dpiActiveIdx;
          render();
          scheduleDpiSave(100, state.dpiStages[state.dpiActiveIdx]);
        });
      }

      const shiftBtn = document.getElementById('btn-set-shift');
      if (shiftBtn) {
        shiftBtn.addEventListener('click', () => {
          if (state.dpiShiftIdx === state.dpiActiveIdx) return;
          state.dpiShiftIdx = state.dpiActiveIdx;
          render();
          scheduleDpiSave(100, state.dpiStages[state.dpiActiveIdx]);
        });
      }
    }

    if (range) {
      range.addEventListener('input', () => {
        const v = snapToDpiList(Number(range.value));
        if (useStages) state.dpiStages[state.dpiActiveIdx] = v;
        else state.dpiSingleVal = v;
        syncLocalValueDom(v);
        scheduleDpiSave(300, v);
      });
    }

    if (input) {
      input.addEventListener('input', () => {
        state.dpiInputText = input.value;
        const n = Number(input.value);
        if (!input.value.trim() || !Number.isFinite(n) || !Number.isInteger(n)) {
          input.classList.add('invalid');
          if (errEl) { errEl.textContent = 'Введите целое число DPI'; errEl.hidden = false; }
          return;
        }
        const list = bounds.list;
        const valid = list.length ? list.includes(n) : (n >= bounds.min && n <= bounds.max);
        if (!valid) {
          input.classList.add('invalid');
          const near = nearestDpi(n, list);
          const msg = near.length ? ('Ближайшие допустимые: ' + near.join(' и ')) : ('Диапазон ' + bounds.min + '–' + bounds.max);
          if (errEl) { errEl.textContent = msg; errEl.hidden = false; }
          return;
        }
        if (useStages) state.dpiStages[state.dpiActiveIdx] = n;
        else state.dpiSingleVal = n;
        syncLocalValueDom(n);
        scheduleDpiSave(360, n);
      });
    }

    document.querySelectorAll('[data-preset]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const v = Number(btn.getAttribute('data-preset'));
        if (useStages) state.dpiStages[state.dpiActiveIdx] = v;
        else state.dpiSingleVal = v;
        syncLocalValueDom(v);
        pulseDpiNum();
        scheduleDpiSave(100, v);
      });
    });

    bindGamesSection();
  }

  function bindRateView() {
    document.querySelectorAll('[data-rate]').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const hz = Number(btn.getAttribute('data-rate'));
        if (state.info.rate && hz === state.info.rate.currentHz) return;
        state.busy = true;
        render();
        try {
          const res = await call('rate_set', { key: state.selectedKey, hz });
          if (res.rate) state.info.rate = res.rate;
          if (res.mode) state.info.mode = res.mode;
          toast(res.message || ('Частота: ' + hz + ' Гц'), 'success');
        } catch (e) {
          toast(e.message, 'error');
        } finally {
          state.busy = false;
          render();
        }
      });
    });
  }

  function bindModeView() {
    document.querySelectorAll('[data-mode]').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const mode = btn.getAttribute('data-mode');
        if (state.info.mode && mode === state.info.mode.id) return;
        state.busy = true;
        render();
        try {
          const res = await call('mode_set', { key: state.selectedKey, mode });
          if (res.info) {
            state.info = res.info;
            syncDrafts();
            syncDpiState();
          }
          toast(res.message || 'Режим переключён', 'success');
        } catch (e) {
          toast(e.message, 'error');
        } finally {
          state.busy = false;
          render();
        }
      });
    });
  }

  /* ==================== Экран: Кнопки мыши (0x8100 + 0x8110 host) ==================== */

  const JS_CODE_TO_HID = {
    KeyA: 0x04, KeyB: 0x05, KeyC: 0x06, KeyD: 0x07, KeyE: 0x08, KeyF: 0x09, KeyG: 0x0A, KeyH: 0x0B,
    KeyI: 0x0C, KeyJ: 0x0D, KeyK: 0x0E, KeyL: 0x0F, KeyM: 0x10, KeyN: 0x11, KeyO: 0x12, KeyP: 0x13,
    KeyQ: 0x14, KeyR: 0x15, KeyS: 0x16, KeyT: 0x17, KeyU: 0x18, KeyV: 0x19, KeyW: 0x1A, KeyX: 0x1B,
    KeyY: 0x1C, KeyZ: 0x1D,
    Digit1: 0x1E, Digit2: 0x1F, Digit3: 0x20, Digit4: 0x21, Digit5: 0x22,
    Digit6: 0x23, Digit7: 0x24, Digit8: 0x25, Digit9: 0x26, Digit0: 0x27,
    Enter: 0x28, Escape: 0x29, Backspace: 0x2A, Tab: 0x2B, Space: 0x2C,
    Minus: 0x2D, Equal: 0x2E, BracketLeft: 0x2F, BracketRight: 0x30, Backslash: 0x31,
    Semicolon: 0x33, Quote: 0x34, Backquote: 0x35, Comma: 0x36, Period: 0x37, Slash: 0x38,
    CapsLock: 0x39,
    F1: 0x3A, F2: 0x3B, F3: 0x3C, F4: 0x3D, F5: 0x3E, F6: 0x3F,
    F7: 0x40, F8: 0x41, F9: 0x42, F10: 0x43, F11: 0x44, F12: 0x45,
    PrintScreen: 0x46, ScrollLock: 0x47, Pause: 0x48,
    Insert: 0x49, Home: 0x4A, PageUp: 0x4B, Delete: 0x4C, End: 0x4D, PageDown: 0x4E,
    ArrowRight: 0x4F, ArrowLeft: 0x50, ArrowDown: 0x51, ArrowUp: 0x52,
    NumLock: 0x53, NumpadDivide: 0x54, NumpadMultiply: 0x55, NumpadSubtract: 0x56, NumpadAdd: 0x57,
    NumpadEnter: 0x58, Numpad1: 0x59, Numpad2: 0x5A, Numpad3: 0x5B, Numpad4: 0x5C, Numpad5: 0x5D,
    Numpad6: 0x5E, Numpad7: 0x5F, Numpad8: 0x60, Numpad9: 0x61, Numpad0: 0x62, NumpadDecimal: 0x63,
    F13: 0x68, F14: 0x69, F15: 0x6A, F16: 0x6B, F17: 0x6C, F18: 0x6D,
    F19: 0x6E, F20: 0x6F, F21: 0x70, F22: 0x71, F23: 0x72, F24: 0x73,
    ControlLeft: 0xE0, ShiftLeft: 0xE1, AltLeft: 0xE2, MetaLeft: 0xE3,
    ControlRight: 0xE4, ShiftRight: 0xE5, AltRight: 0xE6, MetaRight: 0xE7,
  };

  const HID_KEY_LABELS = {
    0x04: 'A', 0x05: 'B', 0x06: 'C', 0x07: 'D', 0x08: 'E', 0x09: 'F', 0x0A: 'G', 0x0B: 'H',
    0x0C: 'I', 0x0D: 'J', 0x0E: 'K', 0x0F: 'L', 0x10: 'M', 0x11: 'N', 0x12: 'O', 0x13: 'P',
    0x14: 'Q', 0x15: 'R', 0x16: 'S', 0x17: 'T', 0x18: 'U', 0x19: 'V', 0x1A: 'W', 0x1B: 'X',
    0x1C: 'Y', 0x1D: 'Z',
    0x1E: '1', 0x1F: '2', 0x20: '3', 0x21: '4', 0x22: '5',
    0x23: '6', 0x24: '7', 0x25: '8', 0x26: '9', 0x27: '0',
    0x28: 'Enter', 0x29: 'Esc', 0x2A: 'Backspace', 0x2B: 'Tab', 0x2C: 'Space',
    0x2D: '-', 0x2E: '=', 0x2F: '[', 0x30: ']', 0x31: '\\',
    0x33: ';', 0x34: "'", 0x35: '`', 0x36: ',', 0x37: '.', 0x38: '/',
    0x39: 'CapsLock',
    0x3A: 'F1', 0x3B: 'F2', 0x3C: 'F3', 0x3D: 'F4', 0x3E: 'F5', 0x3F: 'F6',
    0x40: 'F7', 0x41: 'F8', 0x42: 'F9', 0x43: 'F10', 0x44: 'F11', 0x45: 'F12',
    0x46: 'PrtSc', 0x47: 'ScrLk', 0x48: 'Pause',
    0x49: 'Ins', 0x4A: 'Home', 0x4B: 'PgUp', 0x4C: 'Del', 0x4D: 'End', 0x4E: 'PgDn',
    0x4F: '→', 0x50: '←', 0x51: '↓', 0x52: '↑',
    0x53: 'NumLk', 0x54: 'Num /', 0x55: 'Num *', 0x56: 'Num −', 0x57: 'Num +',
    0x58: 'Num Enter', 0x59: 'Num 1', 0x5A: 'Num 2', 0x5B: 'Num 3', 0x5C: 'Num 4',
    0x5D: 'Num 5', 0x5E: 'Num 6', 0x5F: 'Num 7', 0x60: 'Num 8', 0x61: 'Num 9',
    0x62: 'Num 0', 0x63: 'Num .',
    0x68: 'F13', 0x69: 'F14', 0x6A: 'F15', 0x6B: 'F16', 0x6C: 'F17', 0x6D: 'F18',
    0x6E: 'F19', 0x6F: 'F20', 0x70: 'F21', 0x71: 'F22', 0x72: 'F23', 0x73: 'F24',
    0xE0: 'LCtrl', 0xE1: 'LShift', 0xE2: 'LAlt', 0xE3: 'LWin',
    0xE4: 'RCtrl', 0xE5: 'RShift', 0xE6: 'RAlt', 0xE7: 'RWin',
  };

  const MOUSE_ACTION_PRESETS = [
    { mask: 0x0001, label: 'ЛКМ' },
    { mask: 0x0002, label: 'ПКМ' },
    { mask: 0x0004, label: 'СКМ (колесо)' },
    { mask: 0x0008, label: 'Назад (M4)' },
    { mask: 0x0010, label: 'Вперёд (M5)' },
  ];

  const CONSUMER_ACTION_PRESETS = [
    { usage: 0x00CD, label: 'Плей / Пауза' },
    { usage: 0x00B5, label: 'Следующий' },
    { usage: 0x00B6, label: 'Предыдущий' },
    { usage: 0x00E9, label: 'Громкость +' },
    { usage: 0x00EA, label: 'Громкость −' },
    { usage: 0x00E2, label: 'Без звука' },
    { usage: 0x00B7, label: 'Стоп' },
  ];

  const SPECIAL_ACTION_PRESETS = [
    { code: 0x07, label: 'DPI Shift (снайпер)' },
    { code: 0x03, label: 'DPI +' },
    { code: 0x04, label: 'DPI −' },
    { code: 0x05, label: 'Цикл DPI' },
    { code: 0x06, label: 'Сброс DPI' },
    { code: 0x0A, label: 'Смена профиля' },
    { code: 0x01, label: 'Прокрутка влево' },
    { code: 0x02, label: 'Прокрутка вправо' },
  ];

  const QUICK_KEY_PRESETS = [
    { usage: 0x0B, label: 'H' },
    { usage: 0x09, label: 'F' },
    { usage: 0x08, label: 'E' },
    { usage: 0x14, label: 'Q' },
    { usage: 0x06, label: 'C' },
    { usage: 0x19, label: 'V' },
    { usage: 0x10, label: 'M' },
    { usage: 0x2C, label: 'Space' },
    { usage: 0x2B, label: 'Tab' },
  ];

  function modBitsList(mods) {
    const out = [];
    if (mods & 0x01) out.push('Ctrl');
    if (mods & 0x02) out.push('Shift');
    if (mods & 0x04) out.push('Alt');
    if (mods & 0x08) out.push('Win');
    if (mods & 0x10) out.push('RCtrl');
    if (mods & 0x20) out.push('RShift');
    if (mods & 0x40) out.push('RAlt');
    if (mods & 0x80) out.push('RWin');
    return out;
  }

  function formatHidKeyLabel(usage) {
    return HID_KEY_LABELS[usage] || ('0x' + Number(usage || 0).toString(16).toUpperCase().padStart(2, '0'));
  }

  function describeBinding(b) {
    if (!b || !b.kind) return { text: 'Не задано', kind: 'raw', keys: [] };
    if (b.kind === 'disabled') return { text: 'Отключена', kind: 'disabled', keys: [] };
    if (b.kind === 'mouse') {
      const m = Number(b.mask) || 0;
      const found = MOUSE_ACTION_PRESETS.find((p) => p.mask === m);
      if (found) return { text: found.label, kind: 'mouse', keys: [] };
      return { text: 'Мышь 0x' + m.toString(16).toUpperCase(), kind: 'mouse', keys: [] };
    }
    if (b.kind === 'key') {
      const mods = Number(b.modifiers) || 0;
      const usage = Number(b.usage) || 0;
      const parts = modBitsList(mods);
      if (usage) parts.push(formatHidKeyLabel(usage));
      return { text: parts.join(' + ') || 'Клавиша', kind: 'key', keys: parts };
    }
    if (b.kind === 'consumer') {
      const u = Number(b.usage) || 0;
      const found = CONSUMER_ACTION_PRESETS.find((p) => p.usage === u);
      return { text: found ? found.label : ('Медиа 0x' + u.toString(16).toUpperCase()), kind: 'consumer', keys: [] };
    }
    if (b.kind === 'special') {
      const c = Number(b.code) || 0;
      const found = SPECIAL_ACTION_PRESETS.find((p) => p.code === c);
      return { text: found ? found.label : ('Спец 0x' + c.toString(16).toUpperCase()), kind: 'special', keys: [] };
    }
    return { text: 'Системная', kind: 'raw', keys: [] };
  }

  function slotBadgeCode(label, slot) {
    const m = String(label || '').match(/\b(G\d+|M\d+)\b/i);
    if (m) return m[1].toUpperCase();
    if (/^ЛКМ/i.test(label)) return 'L';
    if (/^ПКМ/i.test(label)) return 'R';
    if (/^СКМ/i.test(label)) return 'M';
    if (/влево/i.test(label)) return '←';
    if (/вправо/i.test(label)) return '→';
    return String(slot + 1);
  }

  function cloneBinding(b) {
    if (!b || !b.kind) return { kind: 'disabled' };
    if (b.kind === 'mouse') return { kind: 'mouse', mask: Number(b.mask) || 1 };
    if (b.kind === 'key') return { kind: 'key', modifiers: Number(b.modifiers) || 0, usage: Number(b.usage) || 0x0B };
    if (b.kind === 'consumer') return { kind: 'consumer', usage: Number(b.usage) || 0x00CD };
    if (b.kind === 'special') return { kind: 'special', code: Number(b.code) || 0x07, rsv: Number(b.rsv) || 0xFF, data: Number(b.data) || 0xFF };
    if (b.kind === 'disabled') return { kind: 'disabled' };
    return { kind: 'disabled' };
  }

  function renderBindingPill(b) {
    const d = describeBinding(b);
    if (d.kind === 'key' && d.keys.length) {
      return '<span class="key-combo">' + d.keys.map((k) => '<kbd class="keycap">' + esc(k) + '</kbd>').join('<span class="key-plus">+</span>') + '</span>';
    }
    return '<span class="btn-bind-pill kind-' + esc(d.kind) + '">' + esc(d.text) + '</span>';
  }

  function renderButtonsView() {
    const cfg = state.info && state.info.buttons;
    if (!cfg || !cfg.supported || !Array.isArray(cfg.slots)) {
      return '<section class="card"><p class="section-sub">Переназначение кнопок не поддерживается.</p></section>';
    }
    const isHost = state.info && state.info.mode && state.info.mode.id === 'host';
    const subParts = ['Профиль ' + (cfg.profileIndex || 1)];
    if (cfg.usesFactory) subParts.push('будет сохранён в память');
    subParts.push(isHost ? 'клавиши на спец-кнопках работают через RGHub' : 'сохраняется в память мыши');

    let html = '<div class="section-head">' +
      '<div>' +
        '<h1 class="section-title">Кнопки</h1>' +
        '<p class="section-sub">' + esc(subParts.join(' · ')) + '</p>' +
      '</div>' +
      '<div class="head-actions">' +
        '<span class="status-chip"><i class="dot" aria-hidden="true"></i><span>' + cfg.slots.length + ' кнопок</span></span>' +
      '</div>' +
    '</div>';

    if (cfg.note) {
      html += '<div class="banner warn"><span>' + esc(cfg.note) + '</span></div>';
    }

    html += '<section class="card btn-list-card"><div class="btn-map-list">';
    cfg.slots.forEach((s) => {
      const code = slotBadgeCode(s.label, s.slot);
      const modified = !s.isDefault;
      const busy = state.btnBusySlot === s.slot;
      const canEdit = cfg.writable !== false && !busy;
      html += '<div class="btn-row' + (modified ? ' is-mod' : '') + (busy ? ' is-busy' : '') + '" role="button" tabindex="0" data-btn-slot="' + s.slot + '">' +
        '<div class="btn-row-left">' +
          '<span class="btn-slot-badge' + (modified ? ' is-mod' : '') + '">' + esc(code) + '</span>' +
          '<div class="btn-row-meta">' +
            '<span class="btn-row-label">' + esc(s.label) + (modified ? '<i class="mod-dot" title="Изменена" aria-hidden="true"></i>' : '') + '</span>' +
            (modified && s.factory
              ? '<span class="btn-row-sub">По умолчанию: ' + esc(describeBinding(s.factory).text) + '</span>'
              : '') +
          '</div>' +
        '</div>' +
        '<div class="btn-row-right">' +
          renderBindingPill(s.binding) +
          (modified && s.factory && canEdit
            ? '<button class="game-icon-btn" type="button" data-btn-reset="' + s.slot + '" title="Вернуть заводское действие" aria-label="Сбросить ' + esc(s.label) + '">' + ICONS.reset + '</button>'
            : '') +
          '<button class="game-icon-btn" type="button" data-btn-edit="' + s.slot + '" title="Переназначить" aria-label="Изменить ' + esc(s.label) + '"' + (canEdit ? '' : ' disabled') + '>' + ICONS.edit + '</button>' +
        '</div>' +
      '</div>';
    });
    html += '</div></section>';
    return html;
  }

  function bindButtonsView() {
    document.querySelectorAll('[data-btn-slot]').forEach((row) => {
      const slot = Number(row.getAttribute('data-btn-slot'));
      const open = () => {
        if (state.btnBusySlot !== null) return;
        const cfg = state.info && state.info.buttons;
        if (cfg && cfg.writable === false) return;
        openButtonEditor(slot);
      };
      row.addEventListener('click', (e) => {
        if (e.target.closest('[data-btn-reset]')) return;
        open();
      });
      row.addEventListener('keydown', (e) => {
        if (e.target.closest('[data-btn-reset]')) return;
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          open();
        }
      });
    });

    document.querySelectorAll('[data-btn-reset]').forEach((btn) => {
      btn.addEventListener('click', async (e) => {
        e.stopPropagation();
        const slot = Number(btn.getAttribute('data-btn-reset'));
        await resetButtonSlot(slot);
      });
    });
  }

  function applyButtonResponse(res) {
    if (res && res.buttons && state.info) state.info.buttons = res.buttons;
    if (res && res.dpiStages && state.info) {
      state.info.dpiStages = res.dpiStages;
      syncDpiState();
    }
    if (res && res.mode && state.info) state.info.mode = res.mode;
  }

  async function resetButtonSlot(slot) {
    if (!state.selectedKey) return;
    state.btnBusySlot = slot;
    render();
    try {
      const res = await call('button_reset', { key: state.selectedKey, slot });
      applyButtonResponse(res);
      toast(res.message || 'Кнопка сброшена', 'success');
    } catch (e) {
      toast(e.message, 'error');
    } finally {
      state.btnBusySlot = null;
      render();
    }
  }

  let activeBtnKeyHandler = null;
  function detachBtnKeyCapture() {
    if (activeBtnKeyHandler) {
      window.removeEventListener('keydown', activeBtnKeyHandler, true);
      activeBtnKeyHandler = null;
    }
    state.btnCapturing = false;
  }

  function openButtonEditor(slot) {
    const cfg = state.info && state.info.buttons;
    if (!cfg || !Array.isArray(cfg.slots)) return;
    const item = cfg.slots.find((x) => x.slot === slot);
    if (!item) return;
    cancelModalClose();
    detachBtnKeyCapture();
    state.modalOpen = true;
    state.modalKind = 'button_editor';
    state.btnEditorSlot = slot;
    state.btnEditorBinding = cloneBinding(item.binding);
    state.btnCapturing = item.binding && item.binding.kind === 'key';
    state.btnCapturedFlash = false;
    renderButtonEditorModal();
  }

  function renderButtonEditorModal() {
    const root = document.getElementById('modal-root');
    if (!root || !state.modalOpen || state.modalKind !== 'button_editor') return;
    const cfg = state.info && state.info.buttons;
    const item = cfg && Array.isArray(cfg.slots) ? cfg.slots.find((x) => x.slot === state.btnEditorSlot) : null;
    if (!item) { closeModal(); return; }
    const b = state.btnEditorBinding || { kind: 'disabled' };
    const canReset = !!(item.factory && !item.isDefault);

    let panelHtml = '';
    if (b.kind === 'key') {
      const mods = Number(b.modifiers) || 0;
      const usage = Number(b.usage) || 0;
      const comboParts = modBitsList(mods);
      if (usage) comboParts.push(formatHidKeyLabel(usage));
      panelHtml =
        '<div class="key-capture-box' + (state.btnCapturing ? ' is-listening' : '') + (state.btnCapturedFlash ? ' is-flash' : '') + '" id="btn-key-capture" role="button" tabindex="0">' +
          '<div class="key-capture-top">' + ICONS.kbd + '<span>' + (state.btnCapturing ? 'Нажмите любую клавишу на клавиатуре… (Esc — отмена)' : 'Нажмите здесь, чтобы записать клавишу') + '</span></div>' +
          '<div class="key-capture-preview">' +
            (comboParts.length
              ? comboParts.map((k) => '<kbd class="keycap lg">' + esc(k) + '</kbd>').join('<span class="key-plus">+</span>')
              : '<span class="key-capture-empty">—</span>') +
          '</div>' +
        '</div>' +
        '<div class="set-row" style="margin-top:4px">' +
          '<span class="set-label game-ed-label">Модиф.</span>' +
          '<div class="key-mod-row">' +
            [[0x01, 'Ctrl'], [0x02, 'Shift'], [0x04, 'Alt'], [0x08, 'Win']].map(([bit, lbl]) =>
              '<button class="chip-toggle' + ((mods & bit) ? ' on-def' : '') + '" type="button" data-bmod="' + bit + '">' + lbl + '</button>'
            ).join('') +
          '</div>' +
        '</div>' +
        '<div class="set-row">' +
          '<span class="set-label game-ed-label">Частые</span>' +
          '<div class="key-mod-row">' +
            QUICK_KEY_PRESETS.map((p) =>
              '<button class="preset-btn key-quick' + (usage === p.usage ? ' active' : '') + '" type="button" data-bquick-key="' + p.usage + '">' + esc(p.label) + '</button>'
            ).join('') +
          '</div>' +
        '</div>';
    } else if (b.kind === 'mouse') {
      panelHtml = '<div class="btn-opt-grid">' +
        MOUSE_ACTION_PRESETS.map((p) =>
          '<button class="btn-choice' + (Number(b.mask) === p.mask ? ' active' : '') + '" type="button" data-bmouse="' + p.mask + '">' + esc(p.label) + '</button>'
        ).join('') +
      '</div>';
    } else if (b.kind === 'consumer') {
      panelHtml = '<div class="btn-opt-grid">' +
        CONSUMER_ACTION_PRESETS.map((p) =>
          '<button class="btn-choice' + (Number(b.usage) === p.usage ? ' active' : '') + '" type="button" data-bcons="' + p.usage + '">' + esc(p.label) + '</button>'
        ).join('') +
      '</div>';
    } else if (b.kind === 'special') {
      panelHtml = '<div class="btn-opt-grid">' +
        SPECIAL_ACTION_PRESETS.map((p) =>
          '<button class="btn-choice' + (Number(b.code) === p.code ? ' active' : '') + '" type="button" data-bspec="' + p.code + '">' + esc(p.label) + '</button>'
        ).join('') +
      '</div>';
    } else {
      panelHtml = '<p class="btn-disabled-note">Кнопка не будет отправлять никаких нажатий. Вернуть её в любой момент можно здесь или кнопкой сброса.</p>';
    }

    const kindSeg = [
      ['key', 'Клавиша'],
      ['mouse', 'Мышь'],
      ['consumer', 'Медиа'],
      ['special', 'DPI / спец'],
      ['disabled', 'Выкл'],
    ];

    const prevKind = root.querySelector('.modal-backdrop')?.getAttribute('data-modal-kind');
    const keepClass = prevKind === 'button_editor' ? ' no-enter' : '';
    root.innerHTML =
      '<div class="modal-backdrop' + keepClass + '" id="modal-backdrop" data-modal-kind="button_editor">' +
        '<div class="modal" role="dialog" aria-modal="true" aria-label="Назначение кнопки">' +
          '<div class="modal-head">' +
            '<h2>' + esc(item.label) + '</h2>' +
            '<div style="flex:1"></div>' +
            '<button class="modal-close" type="button" id="modal-close" aria-label="Закрыть">' + ICONS.x + '</button>' +
          '</div>' +
          '<div class="modal-body">' +
            '<div class="mode-seg compact" data-ind-key="btn-kind-seg">' +
              kindSeg.map(([k, lbl]) =>
                '<button class="seg-btn' + (b.kind === k ? ' active' : '') + '" type="button" data-bkind="' + k + '">' + esc(lbl) + '</button>'
              ).join('') +
            '</div>' +
            '<div class="set-group btn-ed-panel">' + panelHtml + '</div>' +
          '</div>' +
          '<div class="modal-foot">' +
            (canReset
              ? '<button class="btn ghost sm" type="button" id="btn-be-reset">Заводская</button>'
              : '<button class="btn ghost sm" type="button" id="btn-be-cancel">Отмена</button>') +
            '<button class="btn primary sm" type="button" id="btn-be-save">Сохранить</button>' +
          '</div>' +
        '</div>' +
      '</div>';

    syncSegmentedIndicators(root);

    const backdrop = document.getElementById('modal-backdrop');
    if (backdrop) backdrop.addEventListener('click', (e) => { if (e.target === backdrop) closeModal(); });
    const closeBtn = document.getElementById('modal-close');
    if (closeBtn) closeBtn.addEventListener('click', closeModal);
    const cancelBtn = document.getElementById('btn-be-cancel');
    if (cancelBtn) cancelBtn.addEventListener('click', closeModal);

    const resetBtn = document.getElementById('btn-be-reset');
    if (resetBtn) {
      resetBtn.addEventListener('click', async () => {
        const slot = state.btnEditorSlot;
        closeModal();
        await resetButtonSlot(slot);
      });
    }

    document.querySelectorAll('[data-bkind]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const k = btn.getAttribute('data-bkind');
        if (k === b.kind) return;
        detachBtnKeyCapture();
        if (k === 'key') {
          state.btnEditorBinding = { kind: 'key', modifiers: 0, usage: 0x0B };
          state.btnCapturing = true;
        } else if (k === 'mouse') {
          state.btnEditorBinding = { kind: 'mouse', mask: 0x0001 };
        } else if (k === 'consumer') {
          state.btnEditorBinding = { kind: 'consumer', usage: 0x00CD };
        } else if (k === 'special') {
          state.btnEditorBinding = { kind: 'special', code: 0x07, rsv: 0xFF, data: 0xFF };
        } else {
          state.btnEditorBinding = { kind: 'disabled' };
        }
        renderButtonEditorModal();
      });
    });

    if (b.kind === 'key') {
      const capBox = document.getElementById('btn-key-capture');
      if (capBox) {
        capBox.addEventListener('click', () => {
          state.btnCapturing = !state.btnCapturing;
          if (!state.btnCapturing) detachBtnKeyCapture();
          renderButtonEditorModal();
        });
      }
      document.querySelectorAll('[data-bmod]').forEach((btn) => {
        btn.addEventListener('click', () => {
          const bit = Number(btn.getAttribute('data-bmod'));
          state.btnEditorBinding.modifiers = (Number(state.btnEditorBinding.modifiers) || 0) ^ bit;
          renderButtonEditorModal();
        });
      });
      document.querySelectorAll('[data-bquick-key]').forEach((btn) => {
        btn.addEventListener('click', () => {
          state.btnEditorBinding.usage = Number(btn.getAttribute('data-bquick-key'));
          state.btnCapturing = false;
          detachBtnKeyCapture();
          state.btnCapturedFlash = true;
          renderButtonEditorModal();
          setTimeout(() => { state.btnCapturedFlash = false; }, 380);
        });
      });

      if (state.btnCapturing) {
        if (activeBtnKeyHandler) window.removeEventListener('keydown', activeBtnKeyHandler, true);
        activeBtnKeyHandler = (e) => {
          if (!state.modalOpen || state.modalKind !== 'button_editor' || !state.btnCapturing) {
            detachBtnKeyCapture();
            return;
          }
          e.preventDefault();
          e.stopPropagation();
          if (e.code === 'Escape') {
            detachBtnKeyCapture();
            renderButtonEditorModal();
            return;
          }
          const isPureMod = /^Control|Shift|Alt|Meta/.test(e.code);
          const usage = JS_CODE_TO_HID[e.code];
          if (!usage) return;
          if (isPureMod) {
            state.btnEditorBinding.modifiers = 0;
            state.btnEditorBinding.usage = usage;
          } else {
            let mods = 0;
            if (e.ctrlKey) mods |= 0x01;
            if (e.shiftKey) mods |= 0x02;
            if (e.altKey) mods |= 0x04;
            if (e.metaKey) mods |= 0x08;
            state.btnEditorBinding.modifiers = mods;
            state.btnEditorBinding.usage = usage;
          }
          detachBtnKeyCapture();
          state.btnCapturedFlash = true;
          renderButtonEditorModal();
          setTimeout(() => { state.btnCapturedFlash = false; }, 380);
        };
        window.addEventListener('keydown', activeBtnKeyHandler, true);
      } else {
        detachBtnKeyCapture();
      }
    } else {
      detachBtnKeyCapture();
    }

    document.querySelectorAll('[data-bmouse]').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.btnEditorBinding = { kind: 'mouse', mask: Number(btn.getAttribute('data-bmouse')) };
        renderButtonEditorModal();
      });
    });
    document.querySelectorAll('[data-bcons]').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.btnEditorBinding = { kind: 'consumer', usage: Number(btn.getAttribute('data-bcons')) };
        renderButtonEditorModal();
      });
    });
    document.querySelectorAll('[data-bspec]').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.btnEditorBinding = { kind: 'special', code: Number(btn.getAttribute('data-bspec')), rsv: 0xFF, data: 0xFF };
        renderButtonEditorModal();
      });
    });

    const saveBtn = document.getElementById('btn-be-save');
    if (saveBtn) {
      saveBtn.addEventListener('click', async () => {
        if (!state.selectedKey) return;
        const slot = state.btnEditorSlot;
        const binding = state.btnEditorBinding;
        if (binding.kind === 'key' && !binding.usage) {
          toast('Сначала нажмите клавишу на клавиатуре', 'error');
          return;
        }
        saveBtn.disabled = true;
        detachBtnKeyCapture();
        try {
          const res = await call('button_set', { key: state.selectedKey, slot, binding });
          applyButtonResponse(res);
          closeModal();
          renderDock();
          render();
          toast(res.message || 'Кнопка сохранена', 'success');
        } catch (e) {
          saveBtn.disabled = false;
          toast(e.message, 'error');
        }
      });
    }
  }

  /* ==================== Секция игр внутри вкладки DPI ==================== */

  function refreshGamesSectionDom() {
    const el = document.getElementById('dpi-games-section');
    if (!el || state.tab !== 'dpi') return;
    el.innerHTML = renderGamesSection();
    bindGamesSection();
  }

  async function scanGames(showErrors) {
    state.gameScan.loading = true;
    if (state.modalOpen && state.modalKind === 'game_picker') renderGamePickerModal();
    try {
      const res = await call('games_scan');
      state.gameScan.runningVerified = Array.isArray(res.runningVerified) ? res.runningVerified : [];
      state.gameScan.processes = Array.isArray(res.processes) ? res.processes : [];
      state.gameScan.catalog = Array.isArray(res.catalog) ? res.catalog : [];
      state.gameScan.loaded = true;
      if ('activeId' in res) state.settings.activeGamePreset = res.activeId || null;
      if ('foregroundExe' in res) state.settings.foregroundExe = res.foregroundExe || null;
    } catch (e) {
      if (showErrors) toast(e.message, 'error');
    } finally {
      state.gameScan.loading = false;
      if (state.modalOpen && state.modalKind === 'game_picker') renderGamePickerModal();
      if (state.tab === 'dpi') refreshGamesSectionDom();
    }
  }

  function currentMouseDpiForPreset() {
    if (state.info && state.info.dpi && Number(state.info.dpi.current) > 0) {
      return Number(state.info.dpi.current);
    }
    return 800;
  }

  function supportedRates() {
    const raw = state.info && state.info.rate && state.info.rate.supported;
    if (!Array.isArray(raw) || !raw.length) return [125, 250, 500, 1000];
    const seen = new Set();
    const out = [];
    for (const item of raw) {
      const hz = Number(item && typeof item === 'object' ? item.hz : item);
      if (Number.isFinite(hz) && hz > 0 && !seen.has(hz)) {
        seen.add(hz);
        out.push(hz);
      }
    }
    if (!out.length) return [125, 250, 500, 1000];
    out.sort((a, b) => a - b);
    return out;
  }

  function renderGamesSection() {
    const presets = Array.isArray(state.settings.gamePresets) ? state.settings.gamePresets : [];
    const activeId = state.settings.activeGamePreset;
    const autoOn = !!state.settings.gameAutoSwitch;
    const activePreset = activeId ? presets.find((p) => p.id === activeId) : null;
    const running = Array.isArray(state.gameScan.runningVerified) ? state.gameScan.runningVerified : [];
    const missingRunning = running.filter((g) => !presets.some((p) => p.exe === g.exe));

    let subText = 'Автопереключение DPI по активному окну';
    if (!autoOn) {
      subText = 'Автопереключение выключено';
    } else if (activePreset) {
      subText = 'Активно: ' + activePreset.name + ' · ' + fmtNum(activePreset.dpi) + ' DPI';
    } else if (presets.length) {
      subText = 'Включаются при фокусе окна игры';
    }

    let html = '<div class="section-head sub-section-head">' +
      '<div>' +
        '<h2 class="section-title sub-title">Игры</h2>' +
        '<p class="section-sub">' + esc(subText) + '</p>' +
      '</div>' +
      '<div class="head-actions">' +
        '<label class="toggle-chip" style="display:inline-flex;align-items:center;gap:8px;cursor:pointer;font-size:12px;color:var(--text-dim);">' +
          '<span>Авто</span>' +
          '<button class="switch' + (autoOn ? ' on' : '') + '" type="button" id="sw-game-auto" aria-label="Автопереключение по окну"></button>' +
        '</label>' +
        '<button class="btn primary sm" type="button" id="btn-game-add">' +
          ICONS.plus + '<span>Добавить</span>' +
        '</button>' +
      '</div>' +
    '</div>';

    if (!presets.length) {
      html += '<section class="card game-empty compact">' +
        '<p>Выберите игру или любой процесс: при переключении на её окно RGHub автоматически применит нужный DPI и частоту опроса.</p>';
      if (missingRunning.length) {
        html += '<div class="game-quick-chips">';
        missingRunning.slice(0, 6).forEach((g) => {
          html += '<button class="game-quick-chip" type="button" data-quick-exe="' + esc(g.exe) + '" data-quick-name="' + esc(g.name) + '" data-quick-ver="1">' +
            '<i class="ver-dot verified" aria-hidden="true"></i><span>' + esc(g.name) + '</span>' +
          '</button>';
        });
        html += '</div>';
      }
      html += '</section>';
      return html;
    }

    if (missingRunning.length) {
      html += '<div class="game-quick-chips" style="justify-content:flex-start;margin-bottom:8px">' +
        '<span style="font-size:11.5px;color:var(--text-soft);margin-right:2px">Запущено:</span>';
      missingRunning.slice(0, 5).forEach((g) => {
        html += '<button class="game-quick-chip" type="button" data-quick-exe="' + esc(g.exe) + '" data-quick-name="' + esc(g.name) + '" data-quick-ver="1">' +
          ICONS.plus + '<span>' + esc(g.name) + '</span>' +
        '</button>';
      });
      html += '</div>';
    }

    html += '<section class="card" style="padding:12px"><div class="game-list">';
    presets.forEach((p) => {
      const isAct = activeId === p.id;
      const isOff = !p.enabled;
      const stageCount = Array.isArray(p.stages) ? p.stages.length : 0;
      html += '<div class="game-row' + (isAct ? ' is-active' : '') + (isOff ? ' is-off' : '') + '">' +
        '<div class="game-row-main">' +
          '<i class="ver-dot' + (p.verified ? ' verified' : '') + '" title="' + (p.verified ? 'Верифицированная игра' : 'Процесс добавлен вручную') + '" aria-hidden="true"></i>' +
          '<div class="game-info">' +
            '<div class="game-title-line">' +
              '<span class="game-name">' + esc(p.name) + '</span>' +
              (isAct ? '<span class="game-active-pill">активна</span>' : '') +
            '</div>' +
            '<span class="game-exe">' + esc(p.exe) + '</span>' +
          '</div>' +
        '</div>' +
        '<div class="game-stats">' +
          '<span class="game-stat">' + fmtNum(p.dpi) + ' DPI</span>' +
          (p.rateHz ? '<span class="game-stat dim">' + esc(p.rateHz) + ' Гц</span>' : '') +
          (stageCount ? '<span class="game-stat dim">' + stageCount + ' ступ.</span>' : '') +
        '</div>' +
        '<div class="game-actions">' +
          (isAct
            ? '<button class="btn ghost sm" type="button" data-game-restore="1" title="Вернуть обычный DPI">Сброс</button>'
            : '<button class="game-icon-btn" type="button" data-game-apply="' + esc(p.id) + '" title="Проверить пресет сейчас" aria-label="Применить ' + esc(p.name) + '">' + ICONS.play + '</button>') +
          '<button class="game-icon-btn" type="button" data-game-edit="' + esc(p.id) + '" title="Изменить пресет" aria-label="Изменить ' + esc(p.name) + '">' + ICONS.edit + '</button>' +
          '<button class="game-icon-btn del" type="button" data-game-del="' + esc(p.id) + '" title="Удалить пресет" aria-label="Удалить ' + esc(p.name) + '">' + ICONS.x + '</button>' +
          '<button class="switch' + (p.enabled ? ' on' : '') + '" type="button" data-game-toggle="' + esc(p.id) + '" aria-label="Включить автопереключение для ' + esc(p.name) + '"></button>' +
        '</div>' +
      '</div>';
    });
    html += '</div></section>';

    return html;
  }

  function bindGamesSection() {
    const swAuto = document.getElementById('sw-game-auto');
    if (swAuto) {
      swAuto.addEventListener('click', async () => {
        try {
          const res = await call('settings_set', { gameAutoSwitch: !state.settings.gameAutoSwitch });
          if (res && res.settings) applyIncomingSettings(res.settings);
          renderDock();
          render();
        } catch (e) {
          toast(e.message, 'error');
        }
      });
    }

    const openPickerBtn = document.getElementById('btn-game-add');
    if (openPickerBtn) openPickerBtn.addEventListener('click', () => openGamePicker('running'));
    const openPickerEmpty = document.getElementById('btn-game-add-empty');
    if (openPickerEmpty) openPickerEmpty.addEventListener('click', () => openGamePicker('running'));

    document.querySelectorAll('[data-quick-exe]').forEach((b) => {
      b.addEventListener('click', () => {
        openGameEditor({
          id: '',
          name: b.getAttribute('data-quick-name') || '',
          exe: b.getAttribute('data-quick-exe') || '',
          verified: b.getAttribute('data-quick-ver') === '1',
          dpi: currentMouseDpiForPreset(),
          rateHz: null,
          stages: [],
          defaultIndex: 0,
          shiftIndex: 0,
          enabled: true,
        });
      });
    });

    document.querySelectorAll('[data-game-apply]').forEach((b) => {
      b.addEventListener('click', async () => {
        const id = b.getAttribute('data-game-apply');
        try {
          const res = await call('game_preset_apply', { id });
          if (res && res.settings) applyIncomingSettings(res.settings);
          if (res && res.rate && state.info) state.info.rate = res.rate;
          if (res && res.mode && state.info) state.info.mode = res.mode;
          if (res && res.dpi && state.info && state.info.dpi) state.info.dpi.current = Number(res.dpi);
          renderDock();
          render();
        } catch (e) {
          toast(e.message, 'error');
        }
      });
    });

    document.querySelectorAll('[data-game-restore]').forEach((b) => {
      b.addEventListener('click', async () => {
        try {
          const res = await call('game_preset_restore');
          if (res && res.settings) applyIncomingSettings(res.settings);
          renderDock();
          render();
        } catch (e) {
          toast(e.message, 'error');
        }
      });
    });

    document.querySelectorAll('[data-game-edit]').forEach((b) => {
      b.addEventListener('click', () => {
        const id = b.getAttribute('data-game-edit');
        const p = (state.settings.gamePresets || []).find((x) => x.id === id);
        if (!p) return;
        openGameEditor({
          id: p.id,
          name: p.name,
          exe: p.exe,
          verified: !!p.verified,
          dpi: Number(p.dpi) || currentMouseDpiForPreset(),
          rateHz: p.rateHz ? Number(p.rateHz) : null,
          stages: Array.isArray(p.stages) ? p.stages.slice() : [],
          defaultIndex: Number(p.defaultIndex) || 0,
          shiftIndex: Number(p.shiftIndex) || 0,
          enabled: p.enabled !== false,
        });
      });
    });

    document.querySelectorAll('[data-game-del]').forEach((b) => {
      b.addEventListener('click', async () => {
        const id = b.getAttribute('data-game-del');
        try {
          const res = await call('game_preset_delete', { id });
          if (res && res.settings) applyIncomingSettings(res.settings);
          renderDock();
          render();
        } catch (e) {
          toast(e.message, 'error');
        }
      });
    });

    document.querySelectorAll('[data-game-toggle]').forEach((b) => {
      b.addEventListener('click', async () => {
        const id = b.getAttribute('data-game-toggle');
        const p = (state.settings.gamePresets || []).find((x) => x.id === id);
        if (!p) return;
        try {
          const res = await call('game_preset_toggle', { id, enabled: !p.enabled });
          if (res && res.settings) applyIncomingSettings(res.settings);
          renderDock();
          render();
        } catch (e) {
          toast(e.message, 'error');
        }
      });
    });
  }

  function openGamePicker(tab) {
    cancelModalClose();
    detachBtnKeyCapture();
    state.modalOpen = true;
    state.modalKind = 'game_picker';
    state.gamePickerTab = tab || 'running';
    state.gamePickerQuery = '';
    renderGamePickerModal();
    scanGames(true);
  }

  function openGameEditor(draft) {
    cancelModalClose();
    detachBtnKeyCapture();
    state.modalOpen = true;
    state.modalKind = 'game_editor';
    state.gameEditorDraft = Object.assign({
      id: '',
      name: '',
      exe: '',
      verified: false,
      dpi: currentMouseDpiForPreset(),
      rateHz: null,
      stages: [],
      defaultIndex: 0,
      shiftIndex: 0,
      enabled: true,
    }, draft);
    renderGameEditorModal();
  }

  function filterPickerList(items) {
    const q = (state.gamePickerQuery || '').trim().toLowerCase();
    if (!q) return items;
    return items.filter((it) => {
      return String(it.name || '').toLowerCase().includes(q)
        || String(it.exe || '').toLowerCase().includes(q)
        || String(it.title || '').toLowerCase().includes(q)
        || String(it.category || '').toLowerCase().includes(q);
    });
  }

  function renderGamePickerModal() {
    const root = document.getElementById('modal-root');
    if (!root || !state.modalOpen || state.modalKind !== 'game_picker') return;

    const tab = state.gamePickerTab;
    const rawList = tab === 'running'
      ? state.gameScan.runningVerified
      : tab === 'all'
        ? state.gameScan.processes
        : state.gameScan.catalog;
    const items = filterPickerList(rawList || []);

    let listHtml = '';
    if (state.gameScan.loading && !state.gameScan.loaded) {
      listHtml = '<div class="proc-empty"><span>Сканирование запущенных процессов…</span></div>';
    } else if (!items.length) {
      if (tab === 'running' && !state.gamePickerQuery.trim()) {
        listHtml = '<div class="proc-empty">' +
          '<span>Верифицированные игры сейчас не запущены.</span>' +
          '<div class="head-actions">' +
            '<button class="btn primary sm" type="button" id="btn-pk-show-all">Все процессы</button>' +
            '<button class="btn ghost sm" type="button" id="btn-pk-show-cat">Каталог игр</button>' +
          '</div>' +
        '</div>';
      } else {
        listHtml = '<div class="proc-empty"><span>Ничего не найдено по запросу «' + esc(state.gamePickerQuery) + '».</span></div>';
      }
    } else {
      items.forEach((it) => {
        const sub = (it.title && it.title !== it.name)
          ? (it.exe + ' · ' + it.title)
          : it.exe;
        listHtml += '<button class="proc-item" type="button" data-pick-exe="' + esc(it.exe) + '" data-pick-name="' + esc(it.name) + '" data-pick-ver="' + (it.verified ? '1' : '0') + '">' +
          '<div class="proc-left">' +
            '<i class="ver-dot' + (it.verified ? ' verified' : '') + '" aria-hidden="true"></i>' +
            '<div class="proc-texts">' +
              '<span class="proc-name">' + esc(it.name) + '</span>' +
              '<span class="proc-sub">' + esc(sub) + '</span>' +
            '</div>' +
          '</div>' +
          '<span class="proc-cat">' + esc(it.category || (it.verified ? 'Игра' : 'Процесс')) + '</span>' +
        '</button>';
      });
    }

    const prevKind = root.querySelector('.modal-backdrop')?.getAttribute('data-modal-kind');
    const keepClass = prevKind === 'game_picker' ? ' no-enter' : '';
    const runCount = (state.gameScan.runningVerified || []).length;
    root.innerHTML =
      '<div class="modal-backdrop' + keepClass + '" id="modal-backdrop" data-modal-kind="game_picker">' +
        '<div class="modal" role="dialog" aria-modal="true" aria-label="Добавить игру">' +
          '<div class="modal-head">' +
            '<h2>Добавить игру</h2>' +
            '<div class="modal-tabs" data-ind-key="gp-tabs">' +
              '<button class="modal-tab' + (tab === 'running' ? ' active' : '') + '" type="button" data-gptab="running">Запущенные' + (runCount ? ' (' + runCount + ')' : '') + '</button>' +
              '<button class="modal-tab' + (tab === 'all' ? ' active' : '') + '" type="button" data-gptab="all">Процессы</button>' +
              '<button class="modal-tab' + (tab === 'catalog' ? ' active' : '') + '" type="button" data-gptab="catalog">Каталог</button>' +
            '</div>' +
            '<button class="modal-close" type="button" id="modal-close" aria-label="Закрыть">' + ICONS.x + '</button>' +
          '</div>' +
          '<div class="modal-body' + (keepClass ? ' tab-swap' : '') + '">' +
            '<div class="game-picker-bar">' +
              '<input class="game-search" id="gp-search" type="text" placeholder="Поиск по названию или .exe…" value="' + esc(state.gamePickerQuery) + '" autocomplete="off">' +
              '<button class="btn ghost sm btn-refresh' + (state.gameScan.loading ? ' is-spinning' : '') + '" type="button" id="btn-gp-refresh" title="Обновить список процессов">' + ICONS.refresh + '</button>' +
            '</div>' +
            '<div class="proc-list" id="gp-list">' + listHtml + '</div>' +
          '</div>' +
          '<div class="modal-foot">' +
            '<button class="btn ghost sm" type="button" id="btn-gp-manual">Ввести .exe вручную</button>' +
            '<button class="btn sm" type="button" id="modal-done">Закрыть</button>' +
          '</div>' +
        '</div>' +
      '</div>';

    syncSegmentedIndicators(root);

    const backdrop = document.getElementById('modal-backdrop');
    if (backdrop) backdrop.addEventListener('click', (e) => { if (e.target === backdrop) closeModal(); });
    const closeBtn = document.getElementById('modal-close');
    if (closeBtn) closeBtn.addEventListener('click', closeModal);
    const doneBtn = document.getElementById('modal-done');
    if (doneBtn) doneBtn.addEventListener('click', closeModal);

    document.querySelectorAll('[data-gptab]').forEach((b) => {
      b.addEventListener('click', () => {
        state.gamePickerTab = b.getAttribute('data-gptab');
        renderGamePickerModal();
      });
    });

    const refBtn = document.getElementById('btn-gp-refresh');
    if (refBtn) refBtn.addEventListener('click', () => scanGames(true));

    const showAll = document.getElementById('btn-pk-show-all');
    if (showAll) showAll.addEventListener('click', () => { state.gamePickerTab = 'all'; renderGamePickerModal(); });
    const showCat = document.getElementById('btn-pk-show-cat');
    if (showCat) showCat.addEventListener('click', () => { state.gamePickerTab = 'catalog'; renderGamePickerModal(); });

    const manualBtn = document.getElementById('btn-gp-manual');
    if (manualBtn) {
      manualBtn.addEventListener('click', () => {
        openGameEditor({
          id: '',
          name: '',
          exe: '',
          verified: false,
          dpi: currentMouseDpiForPreset(),
          rateHz: null,
          stages: [],
          defaultIndex: 0,
          shiftIndex: 0,
          enabled: true,
        });
      });
    }

    const bindPickItems = () => {
      document.querySelectorAll('[data-pick-exe]').forEach((b) => {
        b.addEventListener('click', () => {
          openGameEditor({
            id: '',
            name: b.getAttribute('data-pick-name') || '',
            exe: b.getAttribute('data-pick-exe') || '',
            verified: b.getAttribute('data-pick-ver') === '1',
            dpi: currentMouseDpiForPreset(),
            rateHz: null,
            stages: [],
            defaultIndex: 0,
            shiftIndex: 0,
            enabled: true,
          });
        });
      });
    };
    bindPickItems();

    const searchInp = document.getElementById('gp-search');
    if (searchInp) {
      searchInp.addEventListener('input', () => {
        state.gamePickerQuery = searchInp.value;
        const pos = searchInp.selectionStart;
        renderGamePickerModal();
        const nextInp = document.getElementById('gp-search');
        if (nextInp) {
          nextInp.focus();
          try { nextInp.setSelectionRange(pos, pos); } catch (_) {}
        }
      });
    }
  }

  function renderGameEditorModal() {
    const root = document.getElementById('modal-root');
    const d = state.gameEditorDraft;
    if (!root || !state.modalOpen || state.modalKind !== 'game_editor' || !d) return;

    const bounds = dpiBounds();
    const rates = supportedRates();
    const curStages = Array.isArray(d.stages) ? d.stages : [];
    const mouseHasStages = Array.isArray(state.dpiStages) && state.dpiStages.length > 0;

    let stageHtml = '';
    curStages.forEach((val, idx) => {
      stageHtml += '<span class="gstage-chip">' +
        '<input type="number" min="' + bounds.min + '" max="' + bounds.max + '" step="' + bounds.step + '" value="' + esc(val) + '" data-gs-idx="' + idx + '" aria-label="Ступень ' + (idx + 1) + '">' +
        '<button class="gstage-del" type="button" data-gs-del="' + idx + '" aria-label="Убрать ступень">' + ICONS.x + '</button>' +
      '</span>';
    });

    const prevKind = root.querySelector('.modal-backdrop')?.getAttribute('data-modal-kind');
    const keepClass = prevKind === 'game_editor' ? ' no-enter' : '';
    root.innerHTML =
      '<div class="modal-backdrop' + keepClass + '" id="modal-backdrop" data-modal-kind="game_editor">' +
        '<div class="modal" role="dialog" aria-modal="true" aria-label="Настройка пресета игры">' +
          '<div class="modal-head">' +
            '<h2>' + (d.id ? 'Изменить пресет' : 'Новый пресет') + '</h2>' +
            '<div style="flex:1"></div>' +
            '<button class="modal-close" type="button" id="modal-close" aria-label="Закрыть">' + ICONS.x + '</button>' +
          '</div>' +
          '<div class="modal-body">' +
            '<div class="set-group">' +
              '<div class="set-row">' +
                '<span class="set-label game-ed-label">Название</span>' +
                '<input class="game-form-input" id="ge-name" type="text" maxlength="48" placeholder="Apex Legends" value="' + esc(d.name) + '">' +
              '</div>' +
              '<div class="set-row">' +
                '<span class="set-label game-ed-label">Процесс</span>' +
                '<input class="game-form-input" id="ge-exe" type="text" maxlength="80" placeholder="r5apex.exe" value="' + esc(d.exe) + '">' +
              '</div>' +
            '</div>' +

            '<div class="set-group">' +
              '<div class="field">' +
                '<div class="field-row"><span>DPI в игре</span><strong id="ge-dpi-val">' + fmtNum(d.dpi) + '</strong></div>' +
                '<input type="range" id="ge-dpi-range" min="' + bounds.min + '" max="' + Math.min(bounds.max, 6400) + '" step="' + bounds.step + '" value="' + clamp(Number(d.dpi) || 800, bounds.min, Math.min(bounds.max, 6400)) + '">' +
              '</div>' +
              '<div class="set-row">' +
                '<span class="set-label game-ed-label">Точно</span>' +
                '<div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;flex:1">' +
                  '<input class="game-form-input num-sm" id="ge-dpi-num" type="number" min="' + bounds.min + '" max="' + bounds.max + '" step="' + bounds.step + '" value="' + esc(d.dpi) + '">' +
                  [400, 800, 1200, 1600, 3200].filter((v) => v >= bounds.min && v <= bounds.max).map((v) =>
                    '<button class="preset-btn' + (Number(d.dpi) === v ? ' active' : '') + '" type="button" style="height:28px;padding:0 10px;font-size:11.5px" data-ge-dpi="' + v + '">' + v + '</button>'
                  ).join('') +
                '</div>' +
              '</div>' +
              '<div class="set-row">' +
                '<span class="set-label game-ed-label">Отклик</span>' +
                '<div class="mode-seg compact rate-seg-inline" data-ind-key="ge-rate" style="margin:0;flex:1">' +
                  '<button class="seg-btn' + (!d.rateHz ? ' active' : '') + '" type="button" data-ge-rate="0">Авто</button>' +
                  rates.map((hz) =>
                    '<button class="seg-btn' + (Number(d.rateHz) === hz ? ' active' : '') + '" type="button" data-ge-rate="' + hz + '">' + hz + '</button>'
                  ).join('') +
                '</div>' +
              '</div>' +
            '</div>' +

            '<div class="set-group">' +
              '<div class="set-row" style="align-items:flex-start">' +
                '<span class="set-label game-ed-label" style="padding-top:4px">Ступени</span>' +
                '<div style="display:flex;flex-direction:column;gap:6px;align-items:flex-start;flex:1">' +
                  '<div class="game-stage-chips">' +
                    stageHtml +
                    (curStages.length < 5
                      ? '<button class="btn ghost sm" type="button" id="btn-ge-stage-add">' + ICONS.plus + '<span>Ступень</span></button>'
                      : '') +
                    (mouseHasStages && !curStages.length
                      ? '<button class="btn ghost sm" type="button" id="btn-ge-stage-copy">С мыши</button>'
                      : '') +
                  '</div>' +
                  '<span style="font-size:11px;color:var(--text-soft)">Необязательно: меняет ступени кнопок мыши, пока игра в фокусе.</span>' +
                '</div>' +
              '</div>' +
            '</div>' +
          '</div>' +
          '<div class="modal-foot">' +
            '<button class="btn ghost sm" type="button" id="btn-ge-back">Назад</button>' +
            '<button class="btn primary sm" type="button" id="btn-ge-save">Сохранить</button>' +
          '</div>' +
        '</div>' +
      '</div>';

    const backdrop = document.getElementById('modal-backdrop');
    if (backdrop) backdrop.addEventListener('click', (e) => { if (e.target === backdrop) closeModal(); });
    const closeBtn = document.getElementById('modal-close');
    if (closeBtn) closeBtn.addEventListener('click', closeModal);
    const backBtn = document.getElementById('btn-ge-back');
    if (backBtn) {
      backBtn.addEventListener('click', () => {
        if (d.id) closeModal();
        else openGamePicker(state.gamePickerTab);
      });
    }

    const nameInp = document.getElementById('ge-name');
    if (nameInp) nameInp.addEventListener('input', () => { d.name = nameInp.value; });
    const exeInp = document.getElementById('ge-exe');
    if (exeInp) exeInp.addEventListener('input', () => { d.exe = exeInp.value; });

    const setDpi = (val) => {
      const snapped = clamp(Number(val) || 800, bounds.min, bounds.max);
      d.dpi = snapped;
      const lbl = document.getElementById('ge-dpi-val');
      const rng = document.getElementById('ge-dpi-range');
      const num = document.getElementById('ge-dpi-num');
      if (lbl) lbl.textContent = fmtNum(snapped);
      if (rng) rng.value = String(clamp(snapped, bounds.min, Math.min(bounds.max, 6400)));
      if (num && document.activeElement !== num) num.value = String(snapped);
      document.querySelectorAll('[data-ge-dpi]').forEach((b) => {
        b.classList.toggle('active', Number(b.getAttribute('data-ge-dpi')) === snapped);
      });
    };

    const rng = document.getElementById('ge-dpi-range');
    if (rng) {
      updateRangeFill(rng);
      rng.addEventListener('input', () => {
        setDpi(rng.value);
        updateRangeFill(rng);
      });
    }
    const num = document.getElementById('ge-dpi-num');
    if (num) num.addEventListener('input', () => { setDpi(num.value); if (rng) updateRangeFill(rng); });
    document.querySelectorAll('[data-ge-dpi]').forEach((b) => {
      b.addEventListener('click', () => { setDpi(b.getAttribute('data-ge-dpi')); if (rng) updateRangeFill(rng); });
    });

    document.querySelectorAll('[data-ge-rate]').forEach((b) => {
      b.addEventListener('click', () => {
        const hz = Number(b.getAttribute('data-ge-rate'));
        d.rateHz = hz > 0 ? hz : null;
        document.querySelectorAll('[data-ge-rate]').forEach((x) => x.classList.toggle('active', x === b));
        syncSegmentedIndicators(root);
      });
    });

    syncAllRangeFills(root);
    syncSegmentedIndicators(root);

    document.querySelectorAll('[data-gs-idx]').forEach((inp) => {
      inp.addEventListener('input', () => {
        const idx = Number(inp.getAttribute('data-gs-idx'));
        const v = Number(inp.value);
        if (Number.isFinite(v) && v >= 50) d.stages[idx] = Math.round(v);
      });
    });

    document.querySelectorAll('[data-gs-del]').forEach((b) => {
      b.addEventListener('click', () => {
        const idx = Number(b.getAttribute('data-gs-del'));
        d.stages.splice(idx, 1);
        renderGameEditorModal();
      });
    });

    const addSt = document.getElementById('btn-ge-stage-add');
    if (addSt) {
      addSt.addEventListener('click', () => {
        if (!Array.isArray(d.stages)) d.stages = [];
        if (d.stages.length < 5) {
          d.stages.push(Number(d.dpi) || 800);
          renderGameEditorModal();
        }
      });
    }

    const copySt = document.getElementById('btn-ge-stage-copy');
    if (copySt) {
      copySt.addEventListener('click', () => {
        d.stages = state.dpiStages.slice(0, 5);
        d.defaultIndex = state.dpiDefaultIdx || 0;
        d.shiftIndex = state.dpiShiftIdx || 0;
        renderGameEditorModal();
      });
    }

    const saveBtn = document.getElementById('btn-ge-save');
    if (saveBtn) {
      saveBtn.addEventListener('click', async () => {
        const exe = (d.exe || '').trim();
        if (!exe) {
          if (exeInp) exeInp.focus();
          toast('Укажите имя процесса (например, r5apex.exe)', 'error');
          return;
        }
        try {
          const res = await call('game_preset_save', {
            id: d.id || undefined,
            name: (d.name || '').trim(),
            exe,
            verified: !!d.verified,
            enabled: d.enabled !== false,
            dpi: Math.round(Number(d.dpi) || 800),
            rateHz: d.rateHz ? Number(d.rateHz) : null,
            stages: Array.isArray(d.stages) ? d.stages.map((x) => Math.round(Number(x) || 800)) : [],
            defaultIndex: Number(d.defaultIndex) || 0,
            shiftIndex: Number(d.shiftIndex) || 0,
          });
          if (res && res.settings) applyIncomingSettings(res.settings);
          closeModal();
          renderDock();
          render();
          toast('Пресет «' + ((res.preset && res.preset.name) || d.name || exe) + '» сохранён', 'success');
        } catch (e) {
          toast(e.message, 'error');
        }
      });
    }
  }

  /* ==================== Настройки (Фон + Система) ==================== */

  function openModal(tab) {
    cancelModalClose();
    detachBtnKeyCapture();
    state.modalOpen = true;
    state.modalKind = 'settings';
    state.modalTab = tab || 'bg';
    state.addingPreset = false;
    state.presetNameDraft = '';
    renderModal();
  }

  function closeModal() {
    detachBtnKeyCapture();
    state.modalOpen = false;
    state.addingPreset = false;
    state.gameEditorDraft = null;
    state.btnEditorSlot = null;
    state.btnEditorBinding = null;
    const root = document.getElementById('modal-root');
    const bd = root && root.querySelector('.modal-backdrop');
    if (bd && !bd.classList.contains('is-closing')) {
      cancelModalClose();
      bd.classList.add('is-closing');
      state.modalCloseTimer = setTimeout(() => {
        state.modalCloseTimer = null;
        state.modalKind = 'settings';
        if (!state.modalOpen && root) root.innerHTML = '';
      }, 190);
    } else if (root) {
      state.modalKind = 'settings';
      root.innerHTML = '';
    }
  }

  function renderModal() {
    const root = document.getElementById('modal-root');
    if (!root || !state.modalOpen || state.modalKind !== 'settings') return;
    const bg = state.settings.background || DEFAULT_BG;
    const gl = state.settings.glass || DEFAULT_GLASS;
    const presets = Array.isArray(state.settings.bgPresets) ? state.settings.bgPresets : [];
    const f = state.settings.bgFile;
    const kindLabels = { video: 'Видео', image: 'Изображение', html: 'HTML' };

    let bodyHtml = '';
    if (state.modalTab === 'bg') {
      bodyHtml += '<div class="mode-seg compact">' +
        '<button class="seg-btn' + (bg.mode !== 'custom' ? ' active' : '') + '" type="button" data-bg-mode="obsidian">Обсидиан</button>' +
        '<button class="seg-btn' + (bg.mode === 'custom' ? ' active' : '') + '" type="button" data-bg-mode="custom">Файл</button>' +
      '</div>';

      // Компактная строка сохранённых пресетов + палитра обсидиана
      bodyHtml += '<div class="set-group">' +
        (bg.mode !== 'custom'
          ? '<div class="set-row">' +
              '<span class="set-label">Палитра</span>' +
              '<div class="palette-bar">' +
                BG_PRESETS.map((p) => {
                  const act = (normHex(bg.color1) === p.c1 && normHex(bg.color2) === p.c2);
                  return '<button class="pal-dot' + (act ? ' active' : '') + '" type="button" data-bg-preset="' + p.id + '" title="' + esc(p.name) + '" aria-label="' + esc(p.name) + '" style="background:linear-gradient(135deg,' + p.c1 + ' 18%,' + p.c2 + ' 100%)"></button>';
                }).join('') +
              '</div>' +
            '</div>' +
            '<div class="two-col">' +
              '<div class="color-field">' +
                '<span>Цвет 1</span>' +
                '<div class="color-field-right">' +
                  '<label class="color-mini"><input type="color" id="bg-c1" value="' + esc(bg.color1) + '"></label>' +
                  '<input class="hex-mini" type="text" id="bg-c1-hex" maxlength="7" spellcheck="false" value="' + esc(bg.color1) + '">' +
                '</div>' +
              '</div>' +
              '<div class="color-field">' +
                '<span>Цвет 2</span>' +
                '<div class="color-field-right">' +
                  '<label class="color-mini"><input type="color" id="bg-c2" value="' + esc(bg.color2) + '"></label>' +
                  '<input class="hex-mini" type="text" id="bg-c2-hex" maxlength="7" spellcheck="false" value="' + esc(bg.color2) + '">' +
                '</div>' +
              '</div>' +
            '</div>'
          : '<div class="file-box">' +
              '<div class="file-info">' +
                '<div class="file-name">' + esc(f && f.name ? f.name : 'Файл не выбран') + '</div>' +
                '<div class="file-meta">' + esc(f && f.name ? ((kindLabels[f.kind] || 'Файл') + (f.exists ? '' : ' · не найден')) : 'MP4, WebM, MOV, PNG, JPG, WebP, GIF, HTML') + '</div>' +
              '</div>' +
              '<div class="file-actions">' +
                (f && f.name ? '<button class="btn ghost sm" type="button" id="btn-bg-clear">Убрать</button>' : '') +
                '<button class="btn primary sm" type="button" id="btn-bg-pick">' + ICONS.folder + '<span>Выбрать…</span></button>' +
              '</div>' +
            '</div>') +
        '<div class="set-row">' +
          '<span class="set-label">Мои пресеты</span>' +
          '<div class="preset-chips">' +
            presets.map((p) => {
              const act = bgMatchesPreset(bg, p);
              const pb = p.background || DEFAULT_BG;
              const dotStyle = pb.mode === 'custom'
                ? 'background:linear-gradient(135deg,#99a3b8,#3e4759)'
                : 'background:linear-gradient(135deg,' + esc(pb.color1) + ' 18%,' + esc(pb.color2) + ' 100%)';
              return '<span class="upreset-chip' + (act ? ' active' : '') + '">' +
                '<button class="upreset-apply" type="button" data-upreset-apply="' + esc(p.id) + '" title="' + esc(p.name) + '">' +
                  '<i class="upreset-dot" style="' + dotStyle + '"></i>' +
                  '<span>' + esc(p.name) + '</span>' +
                '</button>' +
                '<button class="upreset-del" type="button" data-upreset-del="' + esc(p.id) + '" title="Удалить" aria-label="Удалить пресет">' + ICONS.x + '</button>' +
              '</span>';
            }).join('') +
            (state.addingPreset
              ? ''
              : '<button class="upreset-add-btn" type="button" id="btn-upreset-open">' + ICONS.plus + '<span>Сохранить</span></button>') +
          '</div>' +
        '</div>' +
        (state.addingPreset
          ? '<div class="upreset-form">' +
              '<input class="upreset-input" id="upreset-name" type="text" maxlength="40" placeholder="Название пресета…" value="' + esc(state.presetNameDraft) + '">' +
              '<button class="btn primary sm" type="button" id="btn-upreset-save">Сохранить</button>' +
              '<button class="btn ghost sm" type="button" id="btn-upreset-cancel">Отмена</button>' +
            '</div>'
          : '') +
      '</div>';

      if (bg.mode !== 'custom') {
        bodyHtml += '<div class="set-group">' +
          '<div class="set-row">' +
            '<span class="set-label">Движение</span>' +
            '<div class="pill-toggles">' +
              '<button class="pill-toggle' + (bg.alive ? ' on' : '') + '" type="button" id="sw-bg-alive" aria-pressed="' + bg.alive + '"><i></i><span>Течение</span></button>' +
              '<button class="pill-toggle' + (bg.cursor ? ' on' : '') + '" type="button" id="sw-bg-cursor" aria-pressed="' + bg.cursor + '"><i></i><span>Отклик на курсор</span></button>' +
            '</div>' +
          '</div>' +
          '<div class="two-col">' +
            '<div class="field">' +
              '<div class="field-row"><span>Скорость</span><span class="field-val" id="v-speed">' + Number(bg.speed).toFixed(1) + 'x</span></div>' +
              '<input type="range" id="r-speed" min="0" max="3" step="0.1" value="' + bg.speed + '">' +
            '</div>' +
            '<div class="field">' +
              '<div class="field-row"><span>Контраст</span><span class="field-val" id="v-contrast">' + Math.round(bg.contrast * 100) + '%</span></div>' +
              '<input type="range" id="r-contrast" min="0" max="1" step="0.02" value="' + bg.contrast + '">' +
            '</div>' +
            '<div class="field">' +
              '<div class="field-row"><span>Масштаб</span><span class="field-val" id="v-scale">' + Number(bg.scale).toFixed(1) + '</span></div>' +
              '<input type="range" id="r-scale" min="0.5" max="2.5" step="0.1" value="' + bg.scale + '">' +
            '</div>' +
            '<div class="field">' +
              '<div class="field-row"><span>Курсор</span><span class="field-val" id="v-cpow">' + Math.round(bg.cursorPower * 100) + '%</span></div>' +
              '<input type="range" id="r-cpow" min="0" max="1" step="0.05" value="' + bg.cursorPower + '">' +
            '</div>' +
          '</div>' +
        '</div>';
      }

      bodyHtml += '<div class="set-group">' +
        '<div class="two-col">' +
          '<div class="field">' +
            '<div class="field-row"><span>Затемнение</span><span class="field-val" id="v-veil">' + Math.round(bg.veil * 100) + '%</span></div>' +
            '<input type="range" id="r-veil" min="0" max="0.85" step="0.02" value="' + bg.veil + '">' +
          '</div>' +
          '<div class="field">' +
            '<div class="field-row"><span>Размытие</span><span class="field-val" id="v-blur">' + Math.round(bg.blur) + ' px</span></div>' +
            '<input type="range" id="r-blur" min="0" max="24" step="1" value="' + bg.blur + '">' +
          '</div>' +
        '</div>' +
        '<div class="set-row">' +
          '<span class="set-label">Лого</span>' +
          '<div class="mode-seg compact" style="flex:1 1 auto">' +
            '<button class="seg-btn' + (bg.logoTone === 'auto' ? ' active' : '') + '" type="button" data-logo-tone="auto">Авто</button>' +
            '<button class="seg-btn' + (bg.logoTone === 'light' ? ' active' : '') + '" type="button" data-logo-tone="light">Светлый</button>' +
            '<button class="seg-btn' + (bg.logoTone === 'dark' ? ' active' : '') + '" type="button" data-logo-tone="dark">Тёмный</button>' +
            '<button class="seg-btn' + (bg.logoTone === 'lighten' ? ' active' : '') + '" type="button" data-logo-tone="lighten">Засветление</button>' +
          '</div>' +
        '</div>' +
      '</div>';
    } else if (state.modalTab === 'glass') {
      const tonePct = Math.round(Number(gl.tone || 0) * 100);
      const toneLabel = tonePct === 0 ? 'Нейтрально' : (tonePct > 0 ? '+' + tonePct + '% светлее' : tonePct + '% темнее');
      const finishNames = { gloss: 'Глянец', satin: 'Сатин', matte: 'Мат' };

      bodyHtml += '<div class="glass-preview">' +
        '<span>Пример стекла · ' + esc(finishNames[gl.finish] || 'Сатин') + '</span>' +
        '<span>' + Math.round(Number(gl.opacity) * 100) + '% · ' + Math.round(Number(gl.blur)) + ' px</span>' +
      '</div>' +
      '<div class="set-group">' +
        '<div class="set-row">' +
          '<span class="set-label">Фактура</span>' +
          '<div class="mode-seg compact" style="flex:1 1 auto">' +
            '<button class="seg-btn' + (gl.finish === 'gloss' ? ' active' : '') + '" type="button" data-glass-finish="gloss">Глянец</button>' +
            '<button class="seg-btn' + (gl.finish === 'satin' ? ' active' : '') + '" type="button" data-glass-finish="satin">Сатин</button>' +
            '<button class="seg-btn' + (gl.finish === 'matte' ? ' active' : '') + '" type="button" data-glass-finish="matte">Мат</button>' +
          '</div>' +
        '</div>' +
        '<div class="set-row">' +
          '<span class="set-label">Тонировка</span>' +
          '<div class="palette-bar">' +
            GLASS_SWATCHES.map((sw) => {
              const act = normHex(gl.tint) === sw.hex;
              return '<button class="pal-dot' + (act ? ' active' : '') + '" type="button" data-glass-swatch="' + sw.hex + '" title="' + esc(sw.name) + '" aria-label="' + esc(sw.name) + '" style="background:' + sw.hex + '"></button>';
            }).join('') +
            '<label class="color-mini"><input type="color" id="gl-tint" value="' + esc(gl.tint) + '"></label>' +
            '<input class="hex-mini" type="text" id="gl-tint-hex" maxlength="7" spellcheck="false" value="' + esc(gl.tint) + '">' +
          '</div>' +
        '</div>' +
      '</div>' +
      '<div class="set-group">' +
        '<div class="field">' +
          '<div class="field-row"><span>Плотность</span><span class="field-val" id="v-gl-op">' + Math.round(Number(gl.opacity) * 100) + '%</span></div>' +
          '<input type="range" id="r-gl-op" min="0.12" max="0.92" step="0.02" value="' + gl.opacity + '">' +
        '</div>' +
        '<div class="field">' +
          '<div class="field-row"><span>Тон (темнее / светлее)</span><span class="field-val" id="v-gl-tone">' + esc(toneLabel) + '</span></div>' +
          '<input type="range" id="r-gl-tone" min="-1" max="1" step="0.05" value="' + gl.tone + '">' +
        '</div>' +
        '<div class="field">' +
          '<div class="field-row"><span>Размытие стекла</span><span class="field-val" id="v-gl-blur">' + Math.round(Number(gl.blur)) + ' px</span></div>' +
          '<input type="range" id="r-gl-blur" min="0" max="40" step="1" value="' + gl.blur + '">' +
        '</div>' +
      '</div>';
    } else {
      bodyHtml += '<div class="set-group">' +
        '<div class="toggle-row">' +
          '<div><div class="toggle-label">Автозагрузка с Windows</div></div>' +
          '<button class="switch' + (state.settings.autostart ? ' on' : '') + '" type="button" id="sw-autostart" aria-pressed="' + state.settings.autostart + '"></button>' +
        '</div>' +
        '<div class="toggle-row">' +
          '<div><div class="toggle-label">Сворачивать в трей при закрытии</div></div>' +
          '<button class="switch' + (state.settings.closeToTray ? ' on' : '') + '" type="button" id="sw-tray"' + (state.settings.trayAvailable ? '' : ' disabled') + ' aria-pressed="' + state.settings.closeToTray + '"></button>' +
        '</div>' +
        '<div class="toggle-row">' +
          '<div><div class="toggle-label">Запускать свёрнутым в трей</div></div>' +
          '<button class="switch' + (state.settings.startMinimized ? ' on' : '') + '" type="button" id="sw-min" aria-pressed="' + state.settings.startMinimized + '"></button>' +
        '</div>' +
      '</div>' +
      (state.settings.settingsError ? '<div class="banner error"><span>' + esc(state.settings.settingsError) + '</span></div>' : '') +
      '<div class="set-group">' +
        '<div class="toggle-row">' +
          '<div><div class="toggle-label">RGHub v' + esc(state.version || '0.1.0') + '</div></div>' +
          '<button class="btn danger sm" type="button" id="btn-quit">Завершить</button>' +
        '</div>' +
      '</div>';
    }

    const footLeft = state.modalTab === 'bg'
      ? '<button class="btn ghost sm" type="button" id="btn-bg-reset">Сбросить фон</button>'
      : state.modalTab === 'glass'
        ? '<button class="btn ghost sm" type="button" id="btn-gl-reset">Сбросить стекло</button>'
        : '<span>Автосохранение</span>';

    const prevKind = root.querySelector('.modal-backdrop')?.getAttribute('data-modal-kind');
    const keepClass = prevKind === 'settings' ? ' no-enter' : '';
    const tabChanged = prevKind === 'settings' && root.querySelector('.modal-backdrop')?.getAttribute('data-modal-tab') !== state.modalTab;
    root.innerHTML =
      '<div class="modal-backdrop' + keepClass + '" id="modal-backdrop" data-modal-kind="settings" data-modal-tab="' + esc(state.modalTab) + '">' +
        '<div class="modal" role="dialog" aria-modal="true" aria-label="Настройки">' +
          '<div class="modal-head">' +
            '<h2>Настройки</h2>' +
            '<div class="modal-tabs" data-ind-key="settings-tabs">' +
              '<button class="modal-tab' + (state.modalTab === 'bg' ? ' active' : '') + '" type="button" data-mtab="bg">Фон</button>' +
              '<button class="modal-tab' + (state.modalTab === 'glass' ? ' active' : '') + '" type="button" data-mtab="glass">Стекло</button>' +
              '<button class="modal-tab' + (state.modalTab === 'sys' ? ' active' : '') + '" type="button" data-mtab="sys">Система</button>' +
            '</div>' +
            '<button class="modal-close" type="button" id="modal-close" aria-label="Закрыть">' + ICONS.x + '</button>' +
          '</div>' +
          '<div class="modal-body' + (tabChanged ? ' tab-swap' : '') + '">' + bodyHtml + '</div>' +
          '<div class="modal-foot">' +
            footLeft +
            '<button class="btn sm" type="button" id="modal-done">Готово</button>' +
          '</div>' +
        '</div>' +
      '</div>';

    bindModal();
    syncAllRangeFills(root);
    syncSegmentedIndicators(root);
  }

  function bindModal() {
    const backdrop = document.getElementById('modal-backdrop');
    if (backdrop) {
      backdrop.addEventListener('click', (e) => { if (e.target === backdrop) closeModal(); });
    }
    const closeBtn = document.getElementById('modal-close');
    if (closeBtn) closeBtn.addEventListener('click', closeModal);
    const doneBtn = document.getElementById('modal-done');
    if (doneBtn) doneBtn.addEventListener('click', closeModal);

    document.querySelectorAll('[data-mtab]').forEach((b) => {
      b.addEventListener('click', () => {
        state.modalTab = b.getAttribute('data-mtab');
        state.addingPreset = false;
        renderModal();
      });
    });

    if (state.modalTab === 'bg') {
      document.querySelectorAll('[data-bg-mode]').forEach((b) => {
        b.addEventListener('click', () => {
          const mode = b.getAttribute('data-bg-mode');
          patchBackground({ mode }, true);
          renderModal();
        });
      });

      document.querySelectorAll('[data-bg-preset]').forEach((b) => {
        b.addEventListener('click', () => {
          const p = BG_PRESETS.find((x) => x.id === b.getAttribute('data-bg-preset'));
          if (!p) return;
          patchBackground({ color1: p.c1, color2: p.c2, contrast: p.contrast, mode: 'obsidian' }, true);
          renderModal();
        });
      });

      document.querySelectorAll('[data-upreset-apply]').forEach((b) => {
        b.addEventListener('click', () => {
          const id = b.getAttribute('data-upreset-apply');
          const p = (state.settings.bgPresets || []).find((x) => x.id === id);
          if (!p || !p.background) return;
          patchBackground(Object.assign({}, DEFAULT_BG, p.background), true);
          renderModal();
        });
      });

      document.querySelectorAll('[data-upreset-del]').forEach((b) => {
        b.addEventListener('click', async () => {
          const id = b.getAttribute('data-upreset-del');
          try {
            const res = await call('bg_preset_delete', { id });
            if (res && res.settings) applyIncomingSettings(res.settings);
            renderModal();
          } catch (e) {
            toast(e.message, 'error');
          }
        });
      });

      const openAdd = document.getElementById('btn-upreset-open');
      if (openAdd) {
        openAdd.addEventListener('click', () => {
          state.addingPreset = true;
          state.presetNameDraft = '';
          renderModal();
          const inp = document.getElementById('upreset-name');
          if (inp) inp.focus();
        });
      }

      const cancelAdd = document.getElementById('btn-upreset-cancel');
      if (cancelAdd) {
        cancelAdd.addEventListener('click', () => {
          state.addingPreset = false;
          renderModal();
        });
      }

      const savePresetNow = async () => {
        const inp = document.getElementById('upreset-name');
        const name = (inp ? inp.value : state.presetNameDraft).trim();
        if (!name) {
          if (inp) inp.focus();
          return;
        }
        try {
          const res = await call('bg_preset_save', {
            name,
            background: state.settings.background,
          });
          if (res && res.settings) applyIncomingSettings(res.settings);
          state.addingPreset = false;
          state.presetNameDraft = '';
          renderModal();
          toast('Пресет «' + name + '» сохранён', 'success');
        } catch (e) {
          toast(e.message, 'error');
        }
      };

      const saveBtn = document.getElementById('btn-upreset-save');
      if (saveBtn) saveBtn.addEventListener('click', savePresetNow);

      const presetInp = document.getElementById('upreset-name');
      if (presetInp) {
        presetInp.addEventListener('input', () => { state.presetNameDraft = presetInp.value; });
        presetInp.addEventListener('keydown', (e) => {
          if (e.key === 'Enter') {
            e.preventDefault();
            savePresetNow();
          } else if (e.key === 'Escape') {
            e.preventDefault();
            e.stopPropagation();
            state.addingPreset = false;
            renderModal();
          }
        });
      }

      const bindBgColor = (idPicker, idHex, field) => {
        const pk = document.getElementById(idPicker);
        const hx = document.getElementById(idHex);
        if (pk) {
          pk.addEventListener('input', () => {
            if (hx) hx.value = pk.value;
            patchBackground({ [field]: pk.value.toLowerCase() }, false);
          });
        }
        if (hx) {
          hx.addEventListener('input', () => {
            const norm = normHex(hx.value);
            if (norm) {
              if (pk) pk.value = norm;
              patchBackground({ [field]: norm }, false);
            }
          });
        }
      };
      bindBgColor('bg-c1', 'bg-c1-hex', 'color1');
      bindBgColor('bg-c2', 'bg-c2-hex', 'color2');

      const swAlive = document.getElementById('sw-bg-alive');
      if (swAlive) {
        swAlive.addEventListener('click', () => {
          patchBackground({ alive: !state.settings.background.alive }, true);
          renderModal();
        });
      }
      const swCursor = document.getElementById('sw-bg-cursor');
      if (swCursor) {
        swCursor.addEventListener('click', () => {
          patchBackground({ cursor: !state.settings.background.cursor }, true);
          renderModal();
        });
      }

      const bindSlider = (id, valId, field, fmt) => {
        const r = document.getElementById(id);
        const v = document.getElementById(valId);
        if (!r) return;
        r.addEventListener('input', () => {
          const n = Number(r.value);
          if (v) v.textContent = fmt(n);
          patchBackground({ [field]: n }, false);
        });
      };
      bindSlider('r-speed', 'v-speed', 'speed', (n) => n.toFixed(1) + 'x');
      bindSlider('r-contrast', 'v-contrast', 'contrast', (n) => Math.round(n * 100) + '%');
      bindSlider('r-scale', 'v-scale', 'scale', (n) => n.toFixed(1));
      bindSlider('r-cpow', 'v-cpow', 'cursorPower', (n) => Math.round(n * 100) + '%');
      bindSlider('r-veil', 'v-veil', 'veil', (n) => Math.round(n * 100) + '%');
      bindSlider('r-blur', 'v-blur', 'blur', (n) => Math.round(n) + ' px');

      document.querySelectorAll('[data-logo-tone]').forEach((b) => {
        b.addEventListener('click', () => {
          patchBackground({ logoTone: b.getAttribute('data-logo-tone') }, true);
          renderModal();
        });
      });

      const pickBtn = document.getElementById('btn-bg-pick');
      if (pickBtn) {
        pickBtn.addEventListener('click', async () => {
          try {
            const res = await call('bg_pick_file');
            if (res && res.settings) applyIncomingSettings(res.settings);
            renderModal();
            if (res && res.picked) toast('Фон обновлён', 'success');
          } catch (e) {
            toast(e.message, 'error');
          }
        });
      }

      const clearBtn = document.getElementById('btn-bg-clear');
      if (clearBtn) {
        clearBtn.addEventListener('click', async () => {
          try {
            const res = await call('bg_clear_file');
            if (res && res.settings) applyIncomingSettings(res.settings);
            renderModal();
          } catch (e) {
            toast(e.message, 'error');
          }
        });
      }

      const resetBtn = document.getElementById('btn-bg-reset');
      if (resetBtn) {
        resetBtn.addEventListener('click', () => {
          const keepPath = state.settings.background.customPath;
          patchBackground(Object.assign({}, DEFAULT_BG, { customPath: keepPath }), true);
          renderModal();
        });
      }
    } else if (state.modalTab === 'glass') {
      document.querySelectorAll('[data-glass-finish]').forEach((b) => {
        b.addEventListener('click', () => {
          const finish = b.getAttribute('data-glass-finish');
          const blur = GLASS_FINISH_BLUR[finish] != null ? GLASS_FINISH_BLUR[finish] : DEFAULT_GLASS.blur;
          patchGlass({ finish, blur }, true);
          renderModal();
        });
      });

      document.querySelectorAll('[data-glass-swatch]').forEach((b) => {
        b.addEventListener('click', () => {
          const tint = b.getAttribute('data-glass-swatch');
          patchGlass({ tint, tone: 0 }, true);
          renderModal();
        });
      });

      const pk = document.getElementById('gl-tint');
      const hx = document.getElementById('gl-tint-hex');
      if (pk) {
        pk.addEventListener('input', () => {
          if (hx) hx.value = pk.value;
          patchGlass({ tint: pk.value.toLowerCase() }, false);
        });
      }
      if (hx) {
        hx.addEventListener('input', () => {
          const norm = normHex(hx.value);
          if (norm) {
            if (pk) pk.value = norm;
            patchGlass({ tint: norm }, false);
          }
        });
      }

      const bindGlSlider = (id, valId, field, fmt) => {
        const r = document.getElementById(id);
        const v = document.getElementById(valId);
        if (!r) return;
        r.addEventListener('input', () => {
          const n = Number(r.value);
          if (v) v.textContent = fmt(n);
          patchGlass({ [field]: n }, false);
        });
      };
      bindGlSlider('r-gl-op', 'v-gl-op', 'opacity', (n) => Math.round(n * 100) + '%');
      bindGlSlider('r-gl-tone', 'v-gl-tone', 'tone', (n) => {
        const pct = Math.round(n * 100);
        return pct === 0 ? 'Нейтрально' : (pct > 0 ? '+' + pct + '% светлее' : pct + '% темнее');
      });
      bindGlSlider('r-gl-blur', 'v-gl-blur', 'blur', (n) => Math.round(n) + ' px');

      const resetGl = document.getElementById('btn-gl-reset');
      if (resetGl) {
        resetGl.addEventListener('click', () => {
          patchGlass(Object.assign({}, DEFAULT_GLASS), true);
          renderModal();
        });
      }
    } else {
      const bindToggle = (id, key) => {
        const el = document.getElementById(id);
        if (!el) return;
        el.addEventListener('click', async () => {
          const next = !state.settings[key];
          try {
            const res = await call('settings_set', { [key]: next });
            if (res && res.settings) applyIncomingSettings(res.settings);
            updateCloseTooltip();
            renderModal();
          } catch (e) {
            toast(e.message, 'error');
          }
        });
      };
      bindToggle('sw-autostart', 'autostart');
      bindToggle('sw-tray', 'closeToTray');
      bindToggle('sw-min', 'startMinimized');

      const quitBtn = document.getElementById('btn-quit');
      if (quitBtn) {
        quitBtn.addEventListener('click', () => call('quit').catch(() => {}));
      }
    }
  }

  /* ==================== Рамка окна и старт ==================== */

  function bindChrome() {
    const tb = document.getElementById('titlebar');
    if (tb) {
      tb.addEventListener('mousedown', (e) => {
        if (e.button !== 0 || e.target.closest('button')) return;
        call('win_drag').catch(() => {});
      });
    }

    const bMin = document.getElementById('btn-win-min');
    const bClose = document.getElementById('btn-win-close');
    const bSet = document.getElementById('btn-settings');

    if (bMin) bMin.addEventListener('click', () => call('win_min').catch(() => {}));
    if (bClose) bClose.addEventListener('click', () => call('win_close').catch(() => {}));
    if (bSet) bSet.addEventListener('click', () => openModal('bg'));

    window.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && state.modalOpen && !state.btnCapturing) closeModal();
    });

    window.addEventListener('resize', () => {
      const tabsEl = document.getElementById('tabs');
      if (tabsEl) {
        const dockKey = (state.tab === 'device' || !state.info) ? 'dock-home' : 'dock-dev';
        animateSlideIndicator(tabsEl, '.tab', dockKey, tabsEl.querySelector('.tab.active'));
      }
      syncSegmentedIndicators(document);
    });
  }

  async function boot() {
    bgEngine.init();
    syncGlassVisuals();
    bindChrome();
    render();

    try {
      const res = await call('init');
      state.version = res.version || '0.1.0';
      if (res.window) {
        state.maximized = !!res.window.maximized;
        document.body.classList.toggle('is-max', state.maximized);
      }
      if (res.settings) applyIncomingSettings(res.settings);
      updateCloseTooltip();
      applyDevicePayload(res.device || {});
      render();
      if (Array.isArray(res.notices)) {
        res.notices.forEach((n) => toast(n, 'info'));
      }
    } catch (e) {
      toast(e.message || 'Ошибка запуска', 'error');
    }
  }

  boot();
})();
