import time
from multiprocessing import Pool
def fib(n):
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)
def work(i):
    return fib(25)
if __name__ == "__main__":
    t = time.perf_counter()
    with Pool(8) as p:
        rs = p.map(work, range(8))
    print(sum(rs))
    print(f"{(time.perf_counter()-t)*1000:.0f}ms")
