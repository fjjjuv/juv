import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import { fileURLToPath } from "node:url";
function fib(n) { return n < 2 ? n : fib(n-1) + fib(n-2); }
if (isMainThread) {
  const t = performance.now();
  const file = fileURLToPath(import.meta.url);
  const rs = await Promise.all([...Array(8)].map((_, i) =>
    new Promise((res, rej) => {
      const w = new Worker(file, { workerData: i });
      w.on("message", res); w.on("error", rej);
    })));
  console.log(rs.reduce((a, b) => a + b, 0));
  console.log(`${(performance.now()-t).toFixed(0)}ms`);
} else { parentPort.postMessage(fib(25)); }
