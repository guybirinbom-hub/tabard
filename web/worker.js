// A drawing worker: the same program as the page, without a window. See tabard.js.
import init, { draw } from './studio.js';

let started;

onmessage = async ({ data }) => {
  if (data.module) {
    started = init({ module_or_path: data.module });
    return;
  }
  let drawing;
  try {
    await started;
    drawing = draw(data.job);
  } catch (e) {
    // The program is in an unknown state now; the page starts a new worker.
    console.warn('drawing failed:', e);
    postMessage({ broken: true });
    return;
  }
  if (!drawing) {
    postMessage({ width: 0 });
    return;
  }
  const { width, pixels, layout } = drawing;
  drawing.free();
  postMessage({ width, pixels, layout }, [pixels.buffer]);
};
