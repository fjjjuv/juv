//! Moteur regex JS maison (zéro-dep) — parse `pat` + flags, match
//! par backtracking. `parse(pat, flags)` → `Re` ; `exec`/`test`/`all`
//!/`replace`/`split` dans `jrem.rs`. Supporté : littéraux, `.`,
//! `\d\w\s` (+ maj), `\b`, classes `[a-z]`/`[^..]`, `* + ? {n,m}`
//! + paresseux, groupes capturants `(…)`/`(?:…)`, `|`, `^` `$`,
//! flags `g i m s`.

#[derive(Clone, Debug)]
pub enum Atom {
    Ch(char),
    Any,
    Cls { neg: bool, rs: Vec<(char, char)> },
    Start,
    End,
    Word(bool), // \b / \B
    Grp(usize, Vec<Vec<Q>>), // capture idx, alternatives
}

#[derive(Clone, Debug)]
pub struct Q {
    pub a: Atom,
    pub lo: usize,
    pub hi: usize, // usize::MAX = infini
    pub lazy: bool,
}

#[derive(Clone, Debug)]
pub struct Re {
    pub alts: Vec<Vec<Q>>,
    pub g: bool,
    pub i: bool,
    pub m: bool,
    pub s: bool,
    pub ng: usize, // nb groupes capturants
}

pub fn parse(pat: &str, flags: &str) -> Result<Re, String> {
    let mut ng = 0usize;
    let mut alts = vec![];
    let b: Vec<char> = pat.chars().collect();
    let mut i = 0usize;
    let (mut seq, mut cur) = (vec![], vec![]);
    while i < b.len() {
        match b[i] {
            '(' => {
                let cap = if b.get(i + 1..i + 3) == Some(&['?', ':']) {
                    i += 2;
                    0
                } else {
                    ng += 1;
                    ng
                };
                i += 1;
                let (sub, ni) = super::jrep::group(&b, i, &mut ng)?;
                i = ni;
                let (lo, hi, lazy, ni2) = super::jrep2::quant(&b, i)?;
                i = ni2;
                cur.push(Q { a: Atom::Grp(cap, sub), lo, hi, lazy });
            }
            '|' => {
                seq.push(std::mem::take(&mut cur));
                i += 1;
            }
            ')' => return Err("regex : ')' seule".into()),
            _ => {
                let (a, ni) = super::jrep::atom(&b, i)?;
                i = ni;
                let (lo, hi, lazy, ni2) = super::jrep2::quant(&b, i)?;
                i = ni2;
                cur.push(Q { a, lo, hi, lazy });
            }
        }
    }
    seq.push(cur);
    alts.append(&mut seq);
    Ok(Re {
        alts,
        g: flags.contains('g'),
        i: flags.contains('i'),
        m: flags.contains('m'),
        s: flags.contains('s'),
        ng,
    })
}
