function nop(x) { return x; }
function loop(n) { let s = 0; for (let i = 0; i < n; i++) s = nop(i); return s; }
const t = performance.now();
console.log(loop(2000000));
console.log(`${(performance.now()-t).toFixed(0)}ms`);
