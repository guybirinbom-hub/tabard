// A drawing worker: the same program as the page, without a window. See tabard.js. This is no
// module, since Chromium starts no module workers in pages without an origin of their own.
'use strict';

let studio;
let memory;

/** Bytes of memory after which a worker is replaced: large exports take a lot, and a program never
    gives any back. */
const ENOUGH = 300e6;

// The program calls this while it works.
self.tabard = { report: (progress) => postMessage({ progress }) };

function picture(job) {
  const drawing = studio.draw(job);
  if (!drawing) return [{ width: 0 }];
  const { width, pixels, layout } = drawing;
  drawing.free();
  return [{ width, pixels, layout }, [pixels.buffer]];
}

function runErrand(name, order) {
  try {
    const freight = studio.errand(name, order);
    return [{ freight }, [freight.buffer]];
  } catch (reason) {
    // Refusals are text; anything else is a crash.
    if (typeof reason === 'string') return [{ reason }];
    throw reason;
  }
}

async function start({ module, code }) {
  try {
    studio = await import(code);
    ({ memory } = await studio.default({ module_or_path: module }));
    return true;
  } catch (e) {
    postMessage({ dead: String(e) });
    return false;
  }
}

let started;

onmessage = async ({ data }) => {
  if (data.module) {
    started = start(data);
    return;
  }
  if (!await started) return;
  if (data.art) return studio.learn(data.name, data.art);
  try {
    const [answer, load] = data.name ? runErrand(data.name, data.job) : picture(data.job);
    answer.full = memory.buffer.byteLength > ENOUGH;
    postMessage(answer, load);
  } catch (e) {
    // The program is in an unknown state now; the page starts a new worker.
    console.warn('drawing failed:', e);
    postMessage({ broken: true });
  }
};
