// Reuse the compiled module, with a separate instance and memory for raster work.
import { initSync, vision_job } from './app.js';

self.onmessage = ({ data }) => {
  if (data instanceof WebAssembly.Module) {
    initSync({ module: data });
    return;
  }
  const result = vision_job(data);
  self.postMessage(result, result.filter(value => value instanceof ArrayBuffer));
};
