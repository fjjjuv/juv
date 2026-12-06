class Pt:
    def __init__(self, x):
        self.x = x
    def double(self):
        return self.x * 2

def safe(n):
    try:
        return 100 // n
    except ZeroDivisionError as e:
        return -1
    finally:
        pass

sqs = [x * x for x in range(6) if x % 2 == 0]
d = {k: k * 10 for k in [1, 2]}
lam = lambda a, b: a + b
p = Pt(21)
print(p.double())
print(safe(0))
print(sqs)
print(d)
print(lam(2, 40))
def f(*args):
    return len(args)
print(f(1, 2, 3))
