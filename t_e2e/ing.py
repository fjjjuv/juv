def fib(n):
    if n <= 1:
        return n
    return fib(n - 1) + fib(n - 2)

def greet(name, punct="!"):
    return "salut " + name + punct

xs = [1, 2, 3]
total = 0
for x in xs:
    total += x
while total < 20:
    total += 7
print(fib(10))
print(greet("juv"))
print(f"total={total} xs[0]={xs[0]}")
d = {"a": 1}
print(d["a"] if "a" in d else 0)
