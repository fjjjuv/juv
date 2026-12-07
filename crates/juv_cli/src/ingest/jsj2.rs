//! Curseur JS, partie 2 (`jsj::P`) : continuations de ligne,
//! frontières de statements (ASI simplifié) et queue
//! d'affectation `x = e`/`x op= e`/`x++`.

use super::jsj::{assign, aug, cmp, jn, js, obj, P};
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
    /// `IfExp` (chaîne `?.`) → refus comme node (`?.x =` invalide).
    pub fn tail_of(&mut self, tg: Json) -> Result<Option<Json>, String> {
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
            Some(assign(tg, super::jse::expr(self)?))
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
            Some(aug(tg, py, super::jse::expr(self)?))
        } else if self.at_op("||=") || self.at_op("&&=") {
            // `x ||= e`/`x &&= e` → `x = x or/and e` (paresse natif).
            let py = if self.at_op("||=") { "Or" } else { "And" };
            self.i += 1;
            let v = super::jse::expr(self)?;
            let b = obj("BoolOp", &[("op", js(py)),
                ("vals", Json::Arr(vec![tg.clone(), v]))]);
            Some(assign(tg, b))
        } else if self.at_op("??=") {
            // `x ??= e` → `x = (x if x is not none else e)`.
            self.i += 1;
            let v = super::jse::expr(self)?;
            let n = obj("Const", &[("v", Json::Null)]);
            let t = cmp(tg.clone(), "IsNot", n);
            let i = obj("IfExp", &[("test", t), ("b", tg.clone()), ("o", v)]);
            Some(assign(tg, i))
        } else if self.at_op("++") || self.at_op("--") {
            let py = if self.at_op("++") { "Add" } else { "Sub" };
            self.i += 1;
            Some(aug(tg, py, obj("Const", &[("v", jn(1.0))])))
        } else {
            None
        };
        Ok(st)
    }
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
