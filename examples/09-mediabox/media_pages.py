# media-box — pages HTML (panneau PC, WebView controle, lecteur,
# accueil). Extrait de serveur_pc.py (cap <=150 lignes).
from media_srv import STATE, LOCK, PC

def panel_html():
    with LOCK:
        hist = "".join(f'<div class="h"><span>{t}</span> {u}</div>' for t, u in STATE["history"])
        cur = STATE["url"]
        ver = STATE["ver"]
    return f"""<!doctype html><html lang="fr"><head><meta charset="utf-8">
<title>media-box — contrôle</title><style>
body{{font-family:system-ui;background:#0d1117;color:#e6edf3;max-width:760px;margin:40px auto;padding:0 16px}}
h1{{color:#58a6ff}} input{{width:70%;padding:10px;font-size:16px;background:#161b22;color:#e6edf3;border:1px solid #30363d;border-radius:8px}}
button{{padding:10px 22px;font-size:16px;background:#238636;color:#fff;border:0;border-radius:8px;cursor:pointer}}
button:hover{{background:#2ea043}} .h{{padding:4px 0;border-bottom:1px solid #21262d;font-size:13px;color:#8b949e;word-break:break-all}}
.cur{{background:#161b22;border:1px solid #30363d;border-radius:8px;padding:12px;margin:16px 0;word-break:break-all}}
.cur b{{color:#58a6ff}} small{{color:#8b949e}}
#toast{{position:fixed;bottom:24px;left:50%;transform:translateX(-50%);background:#238636;color:#fff;padding:10px 20px;border-radius:10px;opacity:0;transition:opacity .3s;pointer-events:none}}
#toast.err{{background:#da3633}}
</style></head><body>
<h1>📺 media-box — panneau de contrôle</h1>
<p><small>Téléphone : <b>{PC}/phone</b> — l'app suit cette URL automatiquement.</small></p>
<form id="f"><input name="u" id="u" placeholder="Colle une URL (page, image, vidéo, audio…)" autofocus>
<button type="submit">Envoyer au téléphone</button></form>
<div class="cur">En cours <b id="ver">#{ver}</b> : <span id="cur">{cur or "(aucune)"}</span></div>
<h3>Historique</h3><div id="hist">{hist or '<small>vide</small>'}</div>
<div id="toast"></div>
<script>
const PC = "{PC}";
const toast = document.getElementById("toast");
function showToast(msg, err) {{
  toast.textContent = msg; toast.className = err ? "err" : ""; toast.style.opacity = 1;
  setTimeout(() => toast.style.opacity = 0, 2200);
}}
document.getElementById("f").onsubmit = async (e) => {{
  e.preventDefault();
  const u = document.getElementById("u").value.trim();
  if (!u) return;
  const r = await fetch(PC + "/api/set", {{method:"POST", headers:{{"Content-Type":"application/x-www-form-urlencoded"}}, body:"u=" + encodeURIComponent(u)}});
  const j = await r.json();
  if (j.ok) {{ showToast("✓ Envoyé au téléphone #" + j.ver); document.getElementById("u").value=""; }}
  else showToast("Erreur : " + (j.err||"?"), true);
}};
async function refresh() {{
  try {{
    const s = await (await fetch(PC + "/api/state")).json();
    document.getElementById("ver").textContent = "#" + s.ver;
    document.getElementById("cur").textContent = s.url || "(aucune)";
    const h = await (await fetch(PC + "/api/history")).json();
    document.getElementById("hist").innerHTML = h.length
      ? h.map(x => `<div class="h"><span>${{x[0]}}</span> ${{x[1]}}</div>`).join("")
      : "<small>vide</small>";
  }} catch(e) {{}}
  setTimeout(refresh, 2500);
}}
refresh();
</script>
</body></html>"""

def ctl_html():
    # Page du WebView de controle (invisible) : poll + ponte Java.
    return f"""<!doctype html><meta charset="utf-8"><script>
const PC = "{PC}"; let ver = -1;
async function decide(u) {{
  try {{
    const c = await (await fetch(PC + "/api/classify?url=" + encodeURIComponent(u))).json();
    if (c.kind === "error") JuvApp.open("error", c.err || "erreur");
    else JuvApp.open(c.kind, c.final || u);
  }} catch(e) {{ JuvApp.open("error", "" + e); }}
}}
async function poll() {{
  try {{
    const s = await (await fetch(PC + "/api/state")).json();
    if (s.ver !== ver) {{ ver = s.ver; if (s.url) decide(s.url); }}
  }} catch(e) {{}}
  setTimeout(poll, 1200);
}}
poll();
</script>"""

def play_html():
    # Page lecteur pour le WebView visible : /play?k=video|audio|image|file|error&u=<url>
    return """<!doctype html><html><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>html,body{margin:0;height:100%;background:#000;color:#eee;font-family:system-ui;display:flex;align-items:center;justify-content:center}
img{max-width:100vw;max-height:100vh} video{width:100vw;height:100vh;object-fit:contain;background:#000}
audio{width:88vw} #msg{padding:30px;text-align:center;color:#8b949e;font-size:15px;word-break:break-all}
#msg a{color:#58a6ff}</style></head><body><div id="stage"></div>
<script>
const q = new URLSearchParams(location.search);
const k = q.get("k") || "file", u = q.get("u") || "";
const P = location.origin + "/proxy?url=", enc = encodeURIComponent(u);
const st = document.getElementById("stage");
if (k === "image") st.innerHTML = `<img src="${P}${enc}">`;
else if (k === "video") st.innerHTML = `<video src="${P}${enc}" controls autoplay playsinline></video>`;
else if (k === "audio") st.innerHTML = `<audio src="${P}${enc}" controls autoplay></audio>`;
else if (k === "file") st.innerHTML = `<div id="msg">Fichier :<br><a href="${P}${enc}">${u}</a><br><small>(téléchargement via proxy)</small></div>`;
else st.innerHTML = `<div id="msg">⚠ ${u || "erreur"}<br><small>le site a refusé l'aperçu ou le contenu est indisponible</small></div>`;
</script></body></html>"""

def home_html():
    return f"""<!doctype html><html><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>body{{margin:0;height:100%;background:#0d1117;color:#e6edf3;font-family:system-ui;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center}}
h1{{color:#58a6ff}} small{{color:#8b949e}}</style></head><body>
<h1>📺 media-box</h1>
<p>En attente d'une URL…<br><small>colle une URL dans le panneau PC :<br><b>{PC}/</b></small></p>
</body></html>"""
