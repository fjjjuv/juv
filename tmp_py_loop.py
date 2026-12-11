import time
t = time.perf_counter()
s = 0
for i in range(2000000):
    s = i
print(s)
print(f"{(time.perf_counter()-t)*1000:.0f}ms")
