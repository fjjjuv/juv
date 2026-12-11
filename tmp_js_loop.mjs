const t = performance.now();
let s = 0;
for (let i = 0; i < 2000000; i++) s = i;
console.log(s);
console.log(`${(performance.now()-t).toFixed(0)}ms`);
