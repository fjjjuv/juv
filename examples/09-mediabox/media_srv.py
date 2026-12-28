# media-box — etat partage + classification des URL (extrait de
# serveur_pc.py, cap <=150 lignes).
import json, threading, time, urllib.request, urllib.parse, http.server, socketserver, sys, os, ssl
try:
    import certifi
    SSL_CTX = ssl.create_default_context(cafile=certifi.where())
except Exception:
    SSL_CTX = ssl._create_unverified_context()  # test LAN : pas de verif cert

PORT = 8080
STATE = {"url": "", "ver": 0, "history": []}
LOCK = threading.Lock()
UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) media-box/1.0"

def lan_ip():
    s = socketserver.socket.socket(socketserver.socket.AF_INET, socketserver.socket.SOCK_DGRAM)
    try:
        s.connect(("192.168.1.1", 80)); return s.getsockname()[0]
    except Exception:
        return "127.0.0.1"
    finally:
        s.close()

PC = f"http://{lan_ip()}:{PORT}"

def set_url(u):
    u = u.strip()
    with LOCK:
        STATE["url"] = u
        STATE["ver"] += 1
        STATE["history"].insert(0, (time.strftime("%H:%M:%S"), u))
        del STATE["history"][20:]
    print(f">>> URL #{STATE['ver']} : {u}", flush=True)

def fetch_head(url, n=16384, timeout=10):
    req = urllib.request.Request(url, headers={
        "User-Agent": UA, "Accept": "*/*",
        "Range": f"bytes=0-{n-1}",
    })
    return urllib.request.urlopen(req, timeout=timeout, context=SSL_CTX)

def classify(url):
    try:
        with fetch_head(url) as r:
            data = r.read(16384)
            ctype = (r.headers.get("Content-Type") or "").split(";")[0].strip().lower()
            final = r.geturl()
    except Exception as e:
        return {"kind": "error", "err": str(e)[:200]}
    d = data[:64].lower()
    if (d.startswith(b"\x89png") or d.startswith(b"\xff\xd8\xff") or d.startswith(b"gif8")
            or (d.startswith(b"riff") and data[8:12].lower() == b"webp")):
        return {"kind": "image", "final": final, "ctype": ctype}
    if (data[4:8].lower() == b"ftyp" or d.startswith(b"\x1a\x45\xdf\xa3")
            or d.startswith(b"webm")):
        return {"kind": "video", "final": final, "ctype": ctype}
    if (d.startswith(b"ogg") or d.startswith(b"id3") or d[:2] in (b"\xff\xfb", b"\xff\xf3", b"\xff\xf2")
            or d.startswith(b"fla")):
        return {"kind": "audio", "final": final, "ctype": ctype}
    if "html" in ctype or b"<html" in data[:4096].lower() or b"<!doctype" in data[:4096].lower():
        return {"kind": "html", "final": final, "ctype": ctype}
    if ctype.startswith("image/"): return {"kind": "image", "final": final, "ctype": ctype}
    if ctype.startswith("video/"): return {"kind": "video", "final": final, "ctype": ctype}
    if ctype.startswith("audio/"): return {"kind": "audio", "final": final, "ctype": ctype}
    if ctype.startswith("text/") or "json" in ctype or "xml" in ctype:
        return {"kind": "html", "final": final, "ctype": ctype}
    return {"kind": "file", "final": final, "ctype": ctype}
