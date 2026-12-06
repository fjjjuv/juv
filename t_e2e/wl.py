def f(n):
    mut_s = 0
    while (x := n) > 0:
        mut_s = mut_s + x
        n = n - 1
    if (y := x + 10) > 5:
        return y
    return -1
print(f(3))
