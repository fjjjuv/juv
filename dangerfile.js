// Dangerfile Juv — vérifications de PR alignées sur les règles
// maison (GOVERNANCE.md / CONTRIBUTING.md). Tourne uniquement
// sur les pull requests : zéro bruit tant qu'il n'y en a pas.

const MAX_FILE_LINES = 150;

if (!danger.github.pr.body || danger.github.pr.body.trim().length < 20) {
  fail("PR description is empty or too short — explain the **why**.");
}

const files = danger.git.fileMatch("**/*.rs");
if (files.modified.length + files.created.length > 30) {
  warn(`Large PR: ${files.modified.length + files.created.length} Rust files — consider splitting.`);
}

// Fichiers sources > 150 lignes (règle maison)
const big = [];
for (const f of [...files.modified, ...files.created]) {
  const lines = require("fs").readFileSync(f, "utf8").split("\n").length;
  if (lines > MAX_FILE_LINES) big.push(`${f} (${lines} lines)`);
}
if (big.length) {
  warn(`Files over ${MAX_FILE_LINES} lines — split them:\n${big.join("\n")}`);
}

// Feature sans test = warn
const hasTest =
  files.created.concat(files.modified).some(f => f.includes("test")) ||
  danger.git.fileMatch("**/*_tests.rs").created.length > 0;
const srcChanged = files.modified.length + files.created.length > 0;
if (srcChanged && !hasTest) {
  warn("No test file touched — new features need unit + golden e2e.");
}

// Docs EN canonique : si un .md modifié n'a pas de miroir _FR → warn
const docs = danger.git.fileMatch("**/*.md");
for (const f of docs.modified.concat(docs.created)) {
  if (!f.endsWith("_FR.md") && !f.includes("_FR")) {
    const fr = f.replace(/\.md$/, "_FR.md");
    const exists = require("fs").existsSync(fr);
    if (!exists) warn(`Doc ${f} has no _FR mirror (${fr}).`);
  }
}

message("Juv PR checks done.");
