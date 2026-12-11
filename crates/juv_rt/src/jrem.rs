//! Matcher backtracking du moteur regex (`jre.rs` = parse).
//! `exec` → first match (captures by char indices); `all`
//! (`g` flag); `test`/`replace`/`split` in `jrefns.rs`.

use super::jre::{Atom, Q, Re};

pub struct Out {
    pub start: usize,
    pub end: usize,
    /// `caps[0]` = whole match, `caps[1..]` = capturing groups.
    pub caps: Vec<Option<(usize, usize)>>,
}

/// First match from `from` — tries each starting
/// position (the `^` anchor is an atom, filtered inside).
pub fn exec(re: &Re, s: &[char], from: usize) -> Option<Out> {
    for st in from..=s.len() {
        let mut caps = vec![None; re.ng + 1];
        for alt in &re.alts {
            if let Some(e) = m(re, alt, 0, s, st, &mut caps) {
                caps[0] = Some((st, e));
                return Some(Out { start: st, end: e, caps });
            }
        }
    }
    None
}

/// All matches (`g` flag) — advances by `end` (`+1` on empty).
pub fn all(re: &Re, s: &[char]) -> Vec<Out> {
    let mut v = vec![];
    let mut pos = 0;
    while pos <= s.len() {
        let Some(o) = exec(re, s, pos) else { break };
        pos = if o.end > o.start { o.end } else { o.end + 1 };
        v.push(o);
    }
    v
}

/// `seq[qi..]` from `pos` — recursive backtracking, `caps` mutated.
fn m(re: &Re, seq: &[Q], qi: usize, s: &[char], pos: usize,
    caps: &mut Vec<Option<(usize, usize)>>) -> Option<usize> {
    if qi == seq.len() {
        return Some(pos);
    }
    let q = &seq[qi];
    // Successive positions if the atom repeats (greedy →
    // fill max then backtrack; lazy → advance to min).
    let mut ps = vec![pos];
    while ps.len() - 1 < q.hi {
        let last = *ps.last().unwrap();
        let snap = caps.clone();
        match eat(re, &q.a, s, last, caps) {
            Some(nx) => ps.push(nx),
            None => {
                *caps = snap;
                break;
            }
        }
        // Anti-loop guard: atom that doesn't consume (`\b`, `(?:)*`).
        if ps.last() == Some(&last) && ps.len() - 1 >= q.lo {
            break;
        }
    }
    let it: Box<dyn Iterator<Item = usize>> = if q.lazy {
        Box::new(q.lo..ps.len())
    } else {
        Box::new((q.lo..ps.len()).rev())
    };
    for c in it {
        let snap = caps.clone();
        if let Some(e) = m(re, seq, qi + 1, s, ps[c], caps) {
            return Some(e);
        }
        *caps = snap;
    }
    None
}

/// One atom from `pos` → end position (`None` = failure).
fn eat(re: &Re, a: &Atom, s: &[char], pos: usize,
    caps: &mut Vec<Option<(usize, usize)>>) -> Option<usize> {
    match a {
        Atom::Ch(c) => {
            let g = |x: char| if re.i { x.to_ascii_lowercase() } else { x };
            (*s.get(pos)? == *c || (re.i && g(*s.get(pos)?) == g(*c)))
                .then_some(pos + 1)
        }
        Atom::Any => {
            let c = *s.get(pos)?;
            (re.s || c != '\n').then_some(pos + 1)
        }
        Atom::Cls { neg, rs } => {
            let mut c = *s.get(pos)?;
            if re.i {
                c = c.to_ascii_lowercase();
            }
            let hit = rs.iter().any(|&(lo, hi)| {
                (lo..=hi).contains(&c)
                    || (re.i && (lo..=hi).contains(&c.to_ascii_uppercase()))
            });
            (hit != *neg).then_some(pos + 1)
        }
        Atom::Start => (pos == 0 || (re.m && pos > 0 && s[pos - 1] == '\n'))
            .then_some(pos),
        Atom::End => (pos == s.len() || (re.m && s.get(pos) == Some(&'\n')))
            .then_some(pos),
        Atom::Word(want) => {
            let w = |c: Option<&char>| c.is_some_and(|c|
                c.is_ascii_alphanumeric() || *c == '_');
            ((w(s.get(pos.wrapping_sub(1))) != w(s.get(pos))) == *want)
                .then_some(pos)
        }
        Atom::Grp(cap, sub) => {
            for alt in sub {
                let snap = caps.clone();
                if let Some(e) = m(re, alt, 0, s, pos, caps) {
                    if *cap > 0 {
                        caps[*cap] = Some((pos, e));
                    }
                    return Some(e);
                }
                *caps = snap;
            }
            None
        }
    }
}
