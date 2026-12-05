"""Lecteur TMAD v0 (voir SPEC.md) — stdlib uniquement.

read(path) -> (dtype:str, dims:tuple, values:list)
    dtype : "i64" ou "f64" — values : list[int] ou list[float].
    Lève ValueError sur magic/type invalide ou buffer tronqué.
"""

import struct

MAGIC = b"TMAD1"
_DT = {1: ("i64", "q"), 2: ("f64", "d")}


def read(path):
    b = open(path, "rb").read()
    if len(b) < 8 or b[:5] != MAGIC:
        raise ValueError("pas un buffer TMAD1")
    dt, nd = b[5], b[6]
    if dt not in _DT:
        raise ValueError(f"dtype TMAD inconnu: {dt}")
    if nd < 1 or nd > 8 or len(b) < 8 + nd * 8:
        raise ValueError(f"ndims TMAD invalide: {nd}")
    dims = struct.unpack_from(f"<{nd}Q", b, 8)
    n = 1
    for d in dims:
        n *= d
    off = 8 + nd * 8
    if len(b) - off < n * 8:
        raise ValueError("buffer TMAD tronqué")
    name, fmt = _DT[dt]
    vals = list(struct.unpack_from(f"<{n}{fmt}", b, off))
    return name, dims, vals


def info(path):
    name, dims, _ = read(path)
    return f"TMAD1 {name}[{'x'.join(map(str, dims))}]"


if __name__ == "__main__":
    import sys
    name, dims, vals = read(sys.argv[1])
    print(f"TMAD1 {name}[{'x'.join(map(str, dims))}]")
    print(vals[:20], "…" if len(vals) > 20 else "")
