import time
def fib(n):
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)
t = time.perf_counter()
r = 0
for i in range(8):
    r = fib(25)
print(r)
print(f"{(time.perf_counter()-t)*1000:.0f}ms")
