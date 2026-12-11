//! Conteneurs JSON `[v, …]` / `{"k": v, …}` — méthode `coll` du
//! parser (`P` lives in `json_parse.rs`; submodule for the
//! 150 lines/file limit).

use super::{Json, P};
use std::collections::BTreeMap;

impl P<'_> {
    /// `[v, …]` ou `{"k": v, …}` — séparateur `,`, fermeture `end`.
    pub(super) fn coll(&mut self, open: u8, end: u8) -> Result<Json, String> {
        let is_obj = open == b'{';
        self.i += 1;
        let mut xs = Vec::new();
        let mut m = BTreeMap::new();
        self.ws();
        if self.b.get(self.i) == Some(&end) {
            self.i += 1;
            return Ok(if is_obj { Json::Obj(m) } else { Json::Arr(xs) });
        }
        loop {
            self.ws();
            if is_obj {
                let k = self.string()?;
                self.ws();
                if self.b.get(self.i) != Some(&b':') {
                    return Err(juv_rt::terr!("JSON: ':' expected", "JSON : ':' attendu"));
                }
                self.i += 1;
                self.ws();
                m.insert(k, self.val()?);
            } else {
                xs.push(self.val()?);
            }
            self.ws();
            match self.b.get(self.i) {
                Some(b',') => self.i += 1,
                Some(&e) if e == end => {
                    self.i += 1;
                    return Ok(if is_obj { Json::Obj(m) } else { Json::Arr(xs) });
                }
                _ => return Err(juv_rt::terr!("JSON: separator expected", "JSON : séparateur attendu")),
            }
        }
    }
}
