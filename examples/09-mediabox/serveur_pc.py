#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# media-box : panneau de controle PC + API + page telephone + proxy.
# Usage : python serveur_pc.py   (puis http://<ip-du-pc>:8080/ sur le PC)
# Etat/classification : media_srv.py ; pages HTML : media_pages.py.
import json, urllib.request, urllib.parse, http.server, socketserver
from media_srv import STATE, LOCK, PC, PORT, UA, SSL_CTX, set_url, classify
from media_pages import panel_html, ctl_html, play_html, home_html

class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a): pass
    def _log(self, extra=""):
        print(f">>> {self.client_address[0]} {self.command} {self.path} {extra}", flush=True)

    def _send(self, code, body, ctype="text/html; charset=utf-8", headers=None):
        if isinstance(body, str): body = body.encode("utf-8")
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Cache-Control", "no-store")
        for k, v in (headers or {}).items(): self.send_header(k, v)
        self.end_headers()
        self.wfile.write(body)

    def _json(self, obj, code=200):
        self._send(code, json.dumps(obj, ensure_ascii=False), "application/json")

    def do_GET(self):
        u = urllib.parse.urlparse(self.path)
        q = urllib.parse.parse_qs(u.query)
        if u.path in ("/", "/panel"):
            self._log(); return self._send(200, panel_html())
        if u.path == "/ctl":
            self._log(); return self._send(200, ctl_html(), "text/html; charset=utf-8")
        if u.path == "/play":
            self._log(); return self._send(200, play_html(), "text/html; charset=utf-8")
        if u.path == "/home":
            self._log(); return self._send(200, home_html(), "text/html; charset=utf-8")
        if u.path == "/api/state":
            self._log()
            with LOCK:
                return self._json({"url": STATE["url"], "ver": STATE["ver"]})
        if u.path == "/api/history":
            self._log()
            with LOCK:
                return self._json(STATE["history"])
        if u.path == "/api/set":
            url = (q.get("u") or [""])[0]
            if not url: return self._json({"ok": False, "err": "url vide"}, 400)
            set_url(url)
            return self._json({"ok": True, "ver": STATE["ver"]})
        if u.path == "/api/classify":
            url = (q.get("url") or [""])[0]
            if not url: return self._json({"kind": "error", "err": "url vide"}, 400)
            print(f">>> classify : {url}", flush=True)
            return self._json(classify(url))
        if u.path == "/proxy":
            self._log()
            url = (q.get("url") or [""])[0]
            if not url: return self._send(400, "url vide", "text/plain")
            return self.proxy(url)
        return self._send(404, "not found", "text/plain")

    def do_POST(self):
        u = urllib.parse.urlparse(self.path)
        if u.path == "/api/set":
            n = int(self.headers.get("Content-Length") or 0)
            body = self.rfile.read(n).decode("utf-8", "replace")
            url = ""
            if "application/x-www-form-urlencoded" in (self.headers.get("Content-Type") or ""):
                url = urllib.parse.parse_qs(body).get("u", [""])[0]
            else:
                url = body.strip().strip('"')
            if not url: return self._json({"ok": False, "err": "url vide"}, 400)
            set_url(url)
            return self._json({"ok": True, "ver": STATE["ver"]})
        return self._send(404, "not found", "text/plain")

    def proxy(self, url):
        try:
            headers = {"User-Agent": UA, "Accept": "*/*"}
            if self.headers.get("Range"): headers["Range"] = self.headers["Range"]
            req = urllib.request.Request(url, headers=headers)
            r = urllib.request.urlopen(req, timeout=15, context=SSL_CTX)
        except Exception as e:
            return self._send(502, f"proxy: {e}", "text/plain")
        self.send_response(200)
        self.send_header("Content-Type", r.headers.get("Content-Type") or "application/octet-stream")
        cl = r.headers.get("Content-Length")
        if cl: self.send_header("Content-Length", cl)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.end_headers()
        try:
            while True:
                chunk = r.read(65536)
                if not chunk: break
                self.wfile.write(chunk)
                self.wfile.flush()
        except (BrokenPipeError, ConnectionResetError):
            pass
        finally:
            r.close()

class TS(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True
    allow_reuse_address = True

if __name__ == "__main__":
    print(f"=== media-box PC {PC} ===")
    print("Panneau :", PC + "/")
    print("Tel     :", PC + "/phone")
    TS(("0.0.0.0", PORT), H).serve_forever()
