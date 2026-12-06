import juvshm
def wr(n, i, v):
    juvshm.shm_put(n, i, v)
    return juvshm.shm_get(n, i)
def rd(n, i):
    return juvshm.shm_get(n, i)
