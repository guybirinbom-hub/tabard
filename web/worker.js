// A drawing worker: the same program as the page, without a window. See tabard.js.
import init, { draw, errand } from './studio.js';

let started;

// The program calls this while it works.
self.tabard = { report: (progress) => postMessage({ progress }) };

function picture(job) {
  const drawing = draw(job);
  if (!drawing) return [{ width: 0 }];
  const { width, pixels, layout } = drawing;
  drawing.free();
  return [{ width, pixels, layout }, [pixels.buffer]];
}

function runErrand(name, order) {
  try {
    const freight = errand(name, order);
    return [{ freight }, [freight.buffer]];
  } catch (reason) {
    // Refusals are text; anything else is a crash.
    if (typeof reason === 'string') return [{ reason }];
    throw reason;
  }
}

onmessage = async ({ data }) => {
  if (data.module) {
    started = init({ module_or_path: data.module });
    return;
  }
  try {
    await started;
    postMessage(...(data.name ? runErrand(data.name, data.job) : picture(data.job)));
  } catch (e) {
    // The program is in an unknown state now; the page starts a new worker.
    console.warn('drawing failed:', e);
    postMessage({ broken: true });
  }
};
