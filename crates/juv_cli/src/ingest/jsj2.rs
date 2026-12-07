//! Curseur JS, partie 2 (`jsj::P`) : continuations de ligne,
//! frontières de statements (ASI simplifié) et queue
//! d'affectation `x = e`/`x op= e`/`x++`.

use super::jsj::{assign, aug, bin, call, cmp, jn, js, name, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

impl P {
    /// Nl avant un opérateur qui ne peut pas commencer une
    /// expression → la saute (continuation de ligne explicite).
    pub fn nl_before_cont(&mut self) {
        if matches!(self.peek(), T::Nl) {
            match self.at(1) {
                T::Op("?") | T::Op(":") | T::Op(".") | T::Op("=>") | T::Op(",")
                | T::Op("&&") | T::Op("||") | T::Op("??") => self.nl(),
                _ => {}
            }
        }
    }
    /// `x = e` / `x op= e` / `x++` / `x--` après une expression
    /// en tête de statement — `None` = simple ExprStmt. Cible
    /// `?.` (`IfExp`) → refus. Cible `o.k` (`get`) → `If` gardé :
    /// `type(o)=="object"` → `setattr`, sinon `o["k"]` (dict).
    pub fn tail_of(&mut self, tg: Json) -> Result<Option<Json>, String> {
        let set = unget2(&tg);
        let sub = super::jse3::unget(tg.clone());
        // Cible `o.k` : lecture via `tg` (`jget` — dict+objet,
        // clé absente → none, requis par `||=`/`??=`) ; écriture
        // `o["k"]` (dict) ou `setattr` (objet) sous garde `jtype`.
        let fin = |dstmt: Json, v: Json| -> Json {
            match &set {
                Some((o, k)) => obj("If", &[
                    ("test", cmp(call(name("jtype"), vec![o.clone()]),
                        "Eq", obj("Const", &[("v", js("object"))]))),
                    ("body", Json::Arr(vec![obj("ExprStmt", &[("v",
                        call(name("setattr"), vec![o.clone(),
                            call(name("str"), vec![k.clone()]),
                            v.clone()]))])])),
                    ("ore", Json::Arr(vec![assign(sub.clone(), v)]))]),
                None => dstmt,
            }
        };
        if super::pyexpr::tag(&tg) == "IfExp"
            && ["=", "+=", "-=", "*=", "/=", "%=", "**=", "&=", "|=",
                "^=", "<<=", ">>=", ">>>=", "||=", "&&=", "??=",
                "++", "--"]
                .iter()
                .any(|o| self.at_op(o))
        {
            return Err("assignation sur `?.` impossible (comme en JS)".into());
        }
        let st = if self.at_op("=") {
            self.i += 1;
            let v = super::jse::expr(self)?;
            Some(fin(assign(sub.clone(), v.clone()), v))
        } else if let Some(py) = [
            ("+=", "Add"), ("-=", "Sub"), ("*=", "Mult"), ("/=", "Div"),
            ("%=", "Mod"), ("**=", "Pow"), ("&=", "BitAnd"), ("|=", "BitOr"),
            ("^=", "BitXor"), ("<<=", "LShift"), (">>=", "RShift"),
            (">>>=", "URShift"),
        ]
        .iter()
        .find(|(o, _)| self.at_op(o))
        .map(|(_, py)| *py)
        {
            self.i += 1;
            let v = super::jse::expr(self)?;
            Some(fin(aug(sub.clone(), py, v.clone()), bin(tg, py, v)))
        } else if self.at_op("||=") || self.at_op("&&=") {
            // `x ||= e`/`x &&= e` → `x = x or/and e` (paresse natif).
            let py = if self.at_op("||=") { "Or" } else { "And" };
            self.i += 1;
            let v = super::jse::expr(self)?;
            let b = |r: Json| obj("BoolOp", &[("op", js(py)),
                ("vals", Json::Arr(vec![r, v.clone()]))]);
            Some(fin(assign(sub.clone(), b(sub.clone())), b(tg)))
        } else if self.at_op("??=") {
            // `x ??= e` → `x = (x if x is not none else e)`.
            self.i += 1;
            let v = super::jse::expr(self)?;
            let n = obj("Const", &[("v", Json::Null)]);
            let i = |r: Json| obj("IfExp", &[("test",
                cmp(r.clone(), "IsNot", n.clone())), ("b", r),
                ("o", v.clone())]);
            Some(fin(assign(sub.clone(), i(sub.clone())), i(tg)))
        } else if self.at_op("++") || self.at_op("--") {
            let py = if self.at_op("++") { "Add" } else { "Sub" };
            self.i += 1;
            let u = obj("Const", &[("v", jn(1.0))]);
            Some(fin(aug(sub.clone(), py, u.clone()), bin(tg, py, u)))
        } else {
            None
        };
        Ok(st)
    }
}

/// `jget(o,"k")` (prop `o.k`) → `Some((o,k))` — cible d'assignation
/// à écriture gardée : lecture `jget` (dict+objet), écriture
/// `o["k"]` (dict) / `setattr` (objet).
fn unget2(t: &Json) -> Option<(Json, Json)> {
    if super::pyexpr::tag(t) != "Call" {
        return None;
    }
    let f = super::pyexpr::get(t, "f").cloned().unwrap_or(Json::Null);
    if super::pyexpr::tag(&f) != "Name"
        || super::pyexpr::s(&f, "id") != "jget"
    {
        return None;
    }
    let a = super::pyexpr::arr(t, "a");
    Some((a.first().cloned().unwrap_or(Json::Null),
        a.get(1).cloned().unwrap_or(Json::Null)))
}

/// Saute jusqu'à la fin de ligne (import/export non-déclaration).
pub fn skip_line(p: &mut P) {
    while !matches!(p.peek(), T::Nl | T::Eof | T::P(b'}')) {
        p.i += 1;
    }
}

/// `Nl`/`;` vides entre statements (`file`/`suite`/corps de case).
pub fn semi(p: &mut P) {
    p.nl();
    while p.at_op(";") {
        p.i += 1;
        p.nl();
    }
}

/// `;` ou saut de ligne obligatoire entre statements (appelé après
/// chaque `stmt`) — accepte aussi un `Nl` mangé en surface par
/// `nl()` (`saw_nl`), puis le consomme.
pub fn boundary(p: &mut P) -> Result<(), String> {
    // `}` en arrière : un composé (if/for/fn) se termine seul,
    // `} stmt` sur la même ligne est du JS valide (ASI).
    let closed = p.i > 0 && matches!(p.t.get(p.i - 1), Some(T::P(b'}')));
    let ok = closed
        || p.saw_nl
        || matches!(p.peek(), T::Nl | T::Eof | T::P(b'}') | T::Op(";"));
    p.saw_nl = false;
    if ok {
        Ok(())
    } else {
        Err(format!("fin de statement attendue, vu {:?}", p.peek()))
    }
}
