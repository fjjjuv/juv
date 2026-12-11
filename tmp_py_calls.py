import time
def nop(x):
    return x
def loop(n):
    s = 0
    for i in range(n):
        s = nop(i)
    return s
t = time.perf_counter()
print(loop(2000000))
print(f"{(time.perf_counter()-t)*1000:.0f}ms")
