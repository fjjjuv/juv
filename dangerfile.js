// Dangerfile Juv — vérifications de PR alignées sur les règles
// maison (GOVERNANCE.md / CONTRIBUTING.md). Tourne uniquement
// sur les pull requests : zéro bruit tant qu'il n'y en a pas.
// API : danger.git.modified_files / created_files = tableaux de
// chemins (fileMatch() renvoie des FileMatch, pas des arrays).

const MAX_FILE_LINES = 150;
const fs = require("fs");

if (!danger.github.pr.body || danger.github.pr.body.trim().length < 20) {
  fail("PR description is empty or too short — explain the **why**.");
}

const changed = danger.git.modified_files.concat(danger.git.created_files);
const rs = changed.filter(f => f.endsWith(".rs"));

if (rs.length > 30) {
  fail(`Large PR: ${rs.length} Rust files — split it into smaller PRs.`);
}

// Fichiers sources > 150 lignes (règle maison) — HARD fail :
// le merge est bloqué tant que ce n'est pas scindé.
const big = rs.filter(f =>
  fs.existsSync(f) &&
  fs.readFileSync(f, "utf8").split("\n").length > MAX_FILE_LINES);
if (big.length) {
  fail(`Files over ${MAX_FILE_LINES} lines — split them:\n${big.join("\n")}`);
}

// Feature sans test = HARD fail (unit + golden e2e exigés)
if (rs.length && !changed.some(f => f.includes("test"))) {
  fail("No test file touched — new features need unit + golden e2e.");
}

// Docs EN canonique : si un .md modifié n'a pas de miroir _FR → fail
// (docs/releases/* exclus : notes déjà bilingues EN + résumé FR inline)
for (const f of changed.filter(f =>
  f.endsWith(".md") && !f.includes("_FR") && !f.startsWith("docs/releases/"))) {
  const fr = f.replace(/\.md$/, "_FR.md");
  if (!fs.existsSync(fr)) fail(`Doc ${f} has no _FR mirror (${fr}).`);
}

message("Juv PR checks done.");
