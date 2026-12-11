import time
t = time.perf_counter()
a = [1.5] * 100000
b = [2.5] * 100000
acc = 0
for i in range(20):
    c = [x * y for x, y in zip(a, b)]
    acc = acc + sum(c)
print(acc)
print(f"{(time.perf_counter()-t)*1000:.0f}ms")
