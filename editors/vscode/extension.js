// Juv Language — point d'entrée de l'extension.
// Vérification de mise à jour 1×/jour, partagée avec le CLI via
// `~/.juv/update.flag` (format : `{checked_unix}\n{latest}\n{exe_url}`).
// Jamais bloquante : aucun await réseau ne retarde l'activation.

const vscode = require("vscode");
const fs = require("fs");
const path = require("path");
const os = require("os");
const https = require("https");
const cp = require("child_process");

const GIST = "https://api.github.com/gists/c4f857b160531867ff54364cb45ce685";
const RELEASES = "https://github.com/fjjjuv/juv/releases/latest";
const DAY_S = 86400;

const now = () => (Date.now() / 1000) | 0;
const flagPath = () => path.join(os.homedir(), ".juv", "update.flag");

function readFlag() {
  try {
    const [t, v, exe] = fs.readFileSync(flagPath(), "utf8").split("\n");
    return { t: parseInt(t, 10) || 0, v: (v || "").trim(), exe: (exe || "").trim() };
  } catch {
    return { t: 0, v: "", exe: "" };
  }
}

function writeFlag(v, exe) {
  try {
    fs.mkdirSync(path.dirname(flagPath()), { recursive: true });
    fs.writeFileSync(flagPath(), `${now()}\n${v}\n${exe}`);
  } catch {}
}

// Version du binaire `juv` sur le PATH ; null si absent
// (l'utilisateur n'a que l'extension — on compare alors à la
// version de l'extension elle-même).
function juvVersion() {
  try {
    const out = cp.execSync("juv version", { encoding: "utf8", timeout: 5000 });
    const m = out.match(/juv\s+(\d[\d.]*)/);
    if (m) return { v: m[1], onPath: true };
  } catch {}
  const ext = vscode.extensions.getExtension("fjjjuv.juv-language");
  return { v: (ext && ext.packageJSON.version) || "0.1.0", onPath: false };
}

// `a > b` en semver laxiste — identique à crates/juv_cli/src/upd.rs.
function newer(a, b) {
  const pa = a.replace(/^v/, "").split(".").map(Number);
  const pb = b.replace(/^v/, "").split(".").map(Number);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    if ((pa[i] || 0) > (pb[i] || 0)) return true;
    if ((pa[i] || 0) < (pb[i] || 0)) return false;
  }
  return false;
}

// Gist public — seule source fraîche sans auth (dépôt privé).
function fetchLatest() {
  return new Promise((resolve, reject) => {
    const req = https.get(GIST, {
      headers: { "User-Agent": "juv-ide" },
      timeout: 8000,
    }, (res) => {
      let d = "";
      res.on("data", (c) => (d += c));
      res.on("end", () => {
        try {
          const files = JSON.parse(d).files || {};
          const content = files["latest.json"] && files["latest.json"].content;
          resolve(JSON.parse(content));
        } catch (e) {
          reject(e);
        }
      });
    });
    req.on("error", reject);
    req.on("timeout", () => req.destroy(new Error("timeout")));
  });
}

function notify(v, cur, onPath) {
  // Sans `juv` sur le PATH, `--apply` est impossible → on propose
  // la page de release (installateur) à la place.
  const btn = onPath ? "Mettre à jour" : "Ouvrir la release";
  vscode.window
    .showInformationMessage(
      `Juv ${v} disponible (installé : ${cur})`, btn, "Ignorer"
    )
    .then((choice) => {
      if (choice !== btn) return;
      if (onPath) {
        const t = vscode.window.createTerminal("Juv update");
        t.show();
        t.sendText("juv update --apply");
      } else {
        vscode.env.openExternal(vscode.Uri.parse(RELEASES));
      }
    });
}

// Bouton ▶ « Run » (comme l'extension Python) : sauvegarde le
// .juv courant et lance `juv run` dans un terminal intégré.
function runFile() {
  const ed = vscode.window.activeTextEditor;
  if (!ed || ed.document.languageId !== "juv") {
    vscode.window.showWarningMessage("Ouvre un fichier .juv d'abord");
    return;
  }
  const file = ed.document.fileName;
  const go = () => {
    const t = vscode.window.createTerminal("Juv");
    t.show();
    t.sendText(`juv run "${file}"`);
  };
  if (ed.document.isDirty) {
    ed.document.save().then(go);
  } else {
    go();
  }
}

async function activate(ctx) {
  ctx.subscriptions.push(
    vscode.commands.registerCommand("juv.run", runFile)
  );
  const { v: cur, onPath } = juvVersion();
  const flag = readFlag();
  // Flag frais (<24h) : pas de réseau — on lit le résultat connu.
  if (now() - flag.t < DAY_S) {
    if (flag.v && newer(flag.v, cur)) notify(flag.v, cur, onPath);
    return;
  }
  try {
    const j = await fetchLatest();
    writeFlag(j.version || "", j.exe || "");
    if (j.version && newer(j.version, cur)) notify(j.version, cur, onPath);
  } catch {
    // Offline / API down : silence total, on réessaiera demain.
  }
}

module.exports = { activate, deactivate() {} };
