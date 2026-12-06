def deco(f):
    def w(n):
        return f(n) + 1
    return w

@deco
def sq(n):
    return n * n

def gen(n):
    yield n
    yield from [n + 1, n + 2]

def classify(x):
    match x:
        case 0:
            return "zero"
        case [a, b]:
            return "pair " + str(a + b)
        case v if v > 10:
            return "grand"
        case _:
            return "petit"

async def af(n):
    r = await sq(n)
    return r

print(sq(4))
print(gen(1))
print(classify(0))
print(classify([3, 4]))
print(classify(20))
print(classify(5))
print(af(6))
