def f(x):
    match x:
        case [a, *rest, z]:
            return f"star {a} {rest} {z}"
        case {"k": v}:
            return f"map {v}"
        case _:
            return "no"
print(f([1, 2, 3, 4]))
print(f({"k": 9}))
print(f(0))
