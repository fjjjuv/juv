function fib(n) { return n < 2 ? n : fib(n-1) + fib(n-2); }
const t = performance.now();
let r = 0;
for (let i = 0; i < 8; i++) r = fib(25);
console.log(r);
console.log(`${(performance.now()-t).toFixed(0)}ms`);
