// Browser transport only. Reuse the compiled module, not a second download.
import { initSync, eye_job, eye_cancel } from './app.js';
self.onmessage = ({ data }) => {
  if (data instanceof WebAssembly.Module) {
    initSync({ module: data });
    self.postMessage('ready');
  } else if (data === null) {
    eye_cancel();
  } else {
    eye_job(data);
  }
};
