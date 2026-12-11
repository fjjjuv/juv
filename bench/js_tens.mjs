const t = performance.now();
const a = new Float64Array(100000).fill(1.5);
const b = new Float64Array(100000).fill(2.5);
let acc = 0;
for (let i = 0; i < 20; i++) {
  const c = new Float64Array(100000);
  for (let j = 0; j < 100000; j++) c[j] = a[j] * b[j];
  let s = 0;
  for (let j = 0; j < 100000; j++) s += c[j];
  acc = acc + s;
}
console.log(acc);
console.log(`${(performance.now()-t).toFixed(0)}ms`);
