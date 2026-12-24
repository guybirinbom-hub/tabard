// Loads Tabard and gives it what it needs from the page. The Rust side is crates/app/src/web.rs.

const root = document.documentElement;
const $ = (id) => document.getElementById(id);

// ---- Loading screen ----

let finished = false;

function progress(share, text) {
  if (finished) return;
  $('arms').style.setProperty('--done', share);
  $('bar').setAttribute('aria-valuenow', Math.round(share * 100));
  if (text) $('state').textContent = text;
}

function ready() {
  if (finished) return;
  finished = true;
  progress(1);
  $('loading').classList.add('done');
  setTimeout(() => $('loading').remove(), 600);
}

/** Replaces the page with an explanation. `actions` are [label, function] pairs. */
function explain(title, text, actions = [], details = '') {
  finished = true;
  $('loading')?.remove();
  const box = $('trouble');
  box.querySelector('h1').textContent = title;
  box.querySelector('p').textContent = text;
  box.querySelector('details').hidden = !details;
  box.querySelector('pre').textContent = details;
  box.querySelector('nav').replaceChildren(...actions.map(([label, act]) => {
    const b = document.createElement('button');
    b.textContent = label;
    b.onclick = act;
    return b;
  }));
  box.hidden = false;
  box.querySelector('button')?.focus();
}

const reload = ['Try again', () => location.reload()];

let stopped = false;

function failed(message) {
  // The first report says most; the ones after it are its consequences.
  if (stopped) return;
  stopped = true;
  // More often than not it is the design on the desk that causes trouble, so offer a way without.
  const kept = onDesk();
  let safe = isListed(kept);
  const without = ['Open without this design', ({ target }) => {
    if (!safe) {
      safe = true;
      target.textContent = 'Open without it, even if it is lost';
      return;
    }
    // At the last moment, in case something is still alive and saves.
    addEventListener('pagehide', () => clearDesk(kept));
    location.reload();
  }];
  const keep = ['Save the design', async ({ target }) => {
    const name = nameFor('design.tabard');
    target.disabled = true;
    try {
      await save(name, new TextEncoder().encode(kept));
      target.textContent = 'Saved';
      safe = true;
    } catch (reason) {
      target.disabled = false;
      if (reason !== 'declined') $('trouble').querySelector('p').textContent = `Could not save ${name}: ${reason}.`;
    }
  }];
  explain('Tabard has stopped', kept
    ? 'Something went wrong. Your design is kept in this browser, up to the last change. If trying again does not help, save it as a file and open Tabard without it.'
    : 'Something went wrong. Loading the page again usually helps.',
  kept ? [reload, keep, without] : [reload], message);
}

// Some crashes leave the program no time to report them, such as running out of memory.
const crashed = (e) => {
  if (['RuntimeError', 'RangeError', 'InternalError'].includes(e?.name)) failed(String(e?.stack ?? e));
};
addEventListener('error', (e) => crashed(e.error));
addEventListener('unhandledrejection', (e) => crashed(e.reason));

/** Phones take the graphics card away from pages that were out of sight for long. */
$('tabard').addEventListener('webglcontextlost', () => {
  if (stopped) return;
  stopped = true;
  explain('Tabard was put to sleep', `The browser needed the graphics card for something else.${onDesk() ? ' Your design is still here.' : ''}`, [['Go on', () => location.reload()]]);
});

// ---- Storage, which may be missing or full ----

function stored(key) {
  try { return localStorage.getItem(key); } catch { return null; }
}

function store(key, value) {
  try {
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, value);
  } catch { /* nothing is kept then */ }
}

/** The design on the canvas: the copy of this tab, or else the one that all tabs share. */
function onDesk() {
  try { return sessionStorage.getItem('autosave') ?? stored('autosave'); } catch { return stored('autosave'); }
}

/** Takes the design away. The shared copy stays if it is another tab's. */
function clearDesk(kept) {
  let own = null;
  try {
    own = sessionStorage.getItem('autosave');
    sessionStorage.removeItem('autosave');
  } catch { /* there is none then */ }
  if ([kept, own].includes(stored('autosave'))) store('autosave', null);
}

/** Whether a design is among the user's own just like this. */
function isListed(design) {
  try { return JSON.parse(stored('recent')).some((r) => r.doc === design); } catch { return false; }
}

// ---- Theme ----

/** What the page around us asks for; empty when it does not say. */
const theme = () => root.dataset.theme || '';

// It may say so only after the page has begun to load.
new MutationObserver(() => {
  if (!finished) root.dataset.desk = theme();
}).observe(root, { attributes: true, attributeFilter: ['data-theme'] });

function setTheme(dark) {
  root.dataset.desk = dark ? 'dark' : 'light';
  store('desk', root.dataset.desk);
}

// ---- Workers ----

let program;

/** Some hosts, and pages without an origin of their own, allow only workers made by the page itself. */
let homemade = false;

/** Addresses of worker.js and studio.js, or of copies in blobs. */
let copies;

async function newWorker() {
  let [worker, code] = ['./worker.js', './studio.js'].map((file) => new URL(file, import.meta.url).href);
  if (homemade) [worker, code] = await (copies ??= Promise.all([worker, code].map(copy)));
  let hand;
  try {
    hand = new Worker(worker);
  } catch (e) {
    if (homemade) throw e;
    homemade = true;
    return newWorker();
  }
  hand.postMessage({ module: program, code });
  return hand;
}

async function copy(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url}: ${response.status}`);
  return URL.createObjectURL(new Blob([await response.text()], { type: 'text/javascript' }));
}

/**
 * A worker that is replaced when it breaks, and that answers every job exactly once, in order.
 * Reports of progress come on top.
 */
class Hand {
  constructor(answer) {
    this.answer = answer;
    this.jobs = [];
    this.lessons = [];
    this.failures = 0;
    this.start();
  }

  async start() {
    const turn = this.turn = Symbol('turn');
    let worker;
    try {
      worker = await newWorker();
    } catch (e) {
      console.warn('no workers here:', e);
      return this.answer({ unavailable: true });
    }
    // Replaced in the meantime.
    if (turn !== this.turn) return worker.terminate();
    worker.onmessage = ({ data }) => this.receive(worker, data);
    worker.onerror = (e) => {
      e.preventDefault();
      this.stumble(worker);
    };
    this.worker = worker;
    for (const lesson of this.lessons) worker.postMessage(lesson);
    for (const job of this.jobs) worker.postMessage(job);
  }

  receive(worker, data) {
    if (worker !== this.worker) return;
    if (data.dead) {
      console.warn('a worker did not start:', data.dead);
      return this.stumble(worker);
    }
    this.failures = 0;
    if (data.progress !== undefined) return this.answer(data);
    this.jobs.shift();
    if (data.broken || data.full) this.renew();
    this.answer(data.broken ? { width: 0 } : data);
  }

  /** The worker did not load, or died without a word. */
  stumble(worker) {
    if (worker !== this.worker) return;
    // It may be the way it was made.
    homemade = true;
    if (++this.failures < 3) return this.renew();
    worker.terminate();
    this.worker = null;
    this.answer({ unavailable: true });
  }

  renew() {
    this.worker?.terminate();
    this.worker = null;
    this.start();
  }

  /** Without a name the job is a picture, otherwise an errand. */
  send(job, name) {
    this.jobs.push({ job, name });
    this.worker?.postMessage({ job, name });
  }

  /** Imported art, which later jobs only name. A new worker hears it again. */
  teach(name, art) {
    const lesson = { name, art };
    this.lessons.push(lesson);
    this.worker?.postMessage(lesson);
  }

  restart() {
    this.jobs = [];
    this.renew();
  }

  dismiss() {
    this.answer = () => {};
    this.turn = null;
    this.worker?.terminate();
    this.worker = null;
  }
}

// ---- Files ----

/** Endings the host of a published page lets through. */
const WELCOME = new Set(['gif', 'png', 'jpg', 'jpeg', 'webp', 'mp4', 'webm', 'txt', 'json', 'md', 'svg', 'pdf', 'zip', 'csv', 'html', 'ttf', 'otf', 'tif', 'tiff']);
const host = window.claude?.use ? window.claude.use('downloads').catch(() => null) : null;

function nameFor(name) {
  const ending = name.split('.').pop().toLowerCase();
  if (!host || WELCOME.has(ending)) return name;
  // Designs are JSON. Anything else travels in a ZIP.
  return `${name}.${ending === 'tabard' ? 'json' : 'zip'}`;
}

const REFUSALS = {
  rate_limited: 'too many files at once; wait a moment and try again',
  too_large: 'the file is too large here',
  extension_not_enabled: 'this kind of file is not allowed here',
  rejected_extension: 'this kind of file is not allowed here',
  host_unavailable: 'this app cannot save files; open the page in a browser',
};

/** Offers a download. Rejects with a reason in plain words, or with "declined" if that was the answer. */
async function save(name, data) {
  // A copy: the bytes handed over live in the program's own memory.
  let blob = new Blob([data.slice()]);
  if (name.endsWith('.zip') && data[0] !== 0x50) blob = zip(name.slice(0, -4), data.slice());
  if (host) {
    const downloads = await host;
    if (!downloads) throw 'files cannot be saved in this view; open the page itself';
    try {
      await downloads.save({ filename: name, data: blob });
    } catch (e) {
      throw e?.code === 'declined' ? e.code : REFUSALS[e?.code] ?? 'the browser refused';
    }
    return;
  }
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = name;
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 60_000);
}

function crc32(data) {
  let c = ~0;
  for (const byte of data) {
    c ^= byte;
    for (let i = 0; i < 8; i++) c = (c >>> 1) ^ (c & 1 ? 0xedb88320 : 0);
  }
  return ~c >>> 0;
}

/** An archive with one file, not compressed. */
function zip(name, data) {
  const title = new TextEncoder().encode(name);
  const record = (signature, fields) => {
    const v = new DataView(new ArrayBuffer(4 + fields.reduce((n, [size]) => n + size, 0)));
    v.setUint32(0, signature, true);
    let at = 4;
    for (const [size, value] of fields) {
      if (size === 4) v.setUint32(at, value, true);
      else v.setUint16(at, value, true);
      at += size;
    }
    return v;
  };
  // Version, UTF-8 names, stored, 1 January 1980, checksum, sizes, name length, no extras.
  const facts = [[2, 20], [2, 0x800], [2, 0], [2, 0], [2, 33], [4, crc32(data)], [4, data.length], [4, data.length], [2, title.length], [2, 0]];
  const local = record(0x04034b50, facts);
  const entry = record(0x02014b50, [[2, 20], ...facts, [2, 0], [2, 0], [2, 0], [4, 0], [4, 0]]);
  const start = local.byteLength + title.length + data.length;
  const end = record(0x06054b50, [[2, 0], [2, 0], [2, 1], [2, 1], [4, entry.byteLength + title.length], [4, start], [2, 0]]);
  return new Blob([local, title, data, entry, title, end]);
}

/** Shows the browser's file chooser. Resolves to {name, data}, or null if nothing was chosen. */
function pick(accept) {
  return new Promise((resolve) => {
    const input = Object.assign(document.createElement('input'), { type: 'file', accept });
    input.onchange = () => read(input.files[0]).then(resolve, () => resolve(null));
    input.oncancel = () => resolve(null);
    input.click();
  });
}

async function read(file) {
  return file ? { name: file.name, data: new Uint8Array(await file.arrayBuffer()) } : null;
}

/** Tells the program about pasted files, and about changes of the theme by calling without any. */
function listen(tell) {
  addEventListener('paste', (e) => {
    const files = [...e.clipboardData?.files ?? []];
    if (!files.length) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    for (const f of files) read(f).then(({ name, data }) => tell(name, data), () => {});
  }, true);
  new MutationObserver(() => tell()).observe(root, { attributes: true, attributeFilter: ['data-theme'] });
}

// ---- Keyboard ----

/** Shortcuts that stay with the browser; clipboard keys must reach it to become events. */
const BROWSERS = new Set(['c', 'x', 'v', 'r', 'w', 't', 'n', 'q', 'j', 'h', 'tab', '+', '-', '=', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9']);

addEventListener('keydown', (e) => {
  const key = e.key.toLowerCase();
  if ((e.ctrlKey || e.metaKey) && !e.altKey && !BROWSERS.has(key) && !(e.shiftKey && key === 'i')) e.preventDefault();
  // Switching tabs, and searching in Firefox.
  if (e.altKey && !e.ctrlKey && !e.metaKey && /^Digit/.test(e.code)) e.preventDefault();
  if (key === 'f1' || (e.target.tagName !== 'INPUT' && (key === '/' || key === "'"))) e.preventDefault();
}, true);

// ---- Start ----

/** Passes a download through while it shows how far it is. */
function watched(response, size) {
  let seen = 0;
  const meter = new TransformStream({
    transform(chunk, out) {
      seen += chunk.length;
      progress(Math.min(seen / size, 1) * 0.85);
      out.enqueue(chunk);
    },
  });
  // The type is ours to set: compiling while loading insists on it, and not every server knows it.
  return new Response(response.body.pipeThrough(meter), { headers: { 'Content-Type': 'application/wasm' } });
}

async function fetchProgram() {
  const { file, size } = JSON.parse($('program').textContent);
  const response = await fetch(new URL(file, import.meta.url));
  if (!response.ok) throw new Error(`${file}: ${response.status} ${response.statusText}`);
  if (!file.endsWith('.txt')) return WebAssembly.compileStreaming(watched(response, size));
  const text = await watched(response, size).text();
  return WebAssembly.compile(Uint8Array.from(atob(text), (c) => c.charCodeAt(0)));
}

/** The smallest program that uses vector instructions, which drawing relies on. */
const VECTORS = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 10, 1, 8, 0, 65, 0, 253, 15, 253, 98, 11]);

function missing() {
  if (typeof WebAssembly !== 'object' || !WebAssembly.validate(VECTORS)) {
    return ['Your browser is too old for Tabard', 'It needs WebAssembly with vector instructions, which every current version of Chrome, Edge, Firefox and Safari has.'];
  }
  const canvas = document.createElement('canvas');
  const gl = canvas.getContext('webgl2') || canvas.getContext('webgl');
  gl?.getExtension('WEBGL_lose_context')?.loseContext();
  if (!gl) {
    return ['Tabard cannot draw here', 'It needs WebGL, which is switched off or missing. Turn on “hardware acceleration” in the settings of your browser, or try another browser.'];
  }
  return null;
}

async function start() {
  const reason = missing();
  if (reason) return explain(...reason, [reload]);
  try {
    const studio = import('./studio.js');
    program = await fetchProgram();
    progress(0.9, 'Laying out the tools');
    window.tabard = { ready, failed, theme, setTheme, listen, pick, nameFor, save, report() {}, hire: (answer) => new Hand(answer) };
    const { default: init } = await studio;
    await init({ module_or_path: program });
    progress(0.96, 'Drawing your design');
    // Something to look at is better than waiting for a picture that does not come.
    setTimeout(ready, 5000);
  } catch (e) {
    console.error(e);
    if (!finished) explain('Tabard could not be loaded', 'Check your connection and try again.', [reload], String(e?.stack ?? e));
  }
}

start();
