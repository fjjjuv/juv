//! Primitives JUVG2 — format binaire compact, zéro dépendance.
//!
//! - `u8`/`u32le`/`u64le`/`i64le` : taille fixe little-endian
//! - `vu` : varint LEB128 (ids, longueurs — compacts sur petits graphes)
//! - `oid` : varint (0 = absent, n+1 = `Some(n)`)
//! - `str` : varint len + UTF-8 brut ; `ids`/`strs` : varint count + items
//! `R` tolère la troncation : flag `bad`, valeurs par défaut — `load_bin`
//! vérifie à la fin (un `.gspdb` corrompu → Err propre, jamais panic).

use crate::node::NodeId;

pub struct W {
    pub buf: Vec<u8>,
}

impl W {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }
    pub fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }
    pub fn u32le(&mut self, v: u32) {
        self.buf.extend(v.to_le_bytes());
    }
    pub fn u64le(&mut self, v: u64) {
        self.buf.extend(v.to_le_bytes());
    }
    pub fn i64le(&mut self, v: i64) {
        self.buf.extend(v.to_le_bytes());
    }

    /// Varint LEB128.
    pub fn vu(&mut self, mut v: u64) {
        loop {
            let b = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                self.buf.push(b);
                break;
            }
            self.buf.push(b | 0x80);
        }
    }
    pub fn id(&mut self, i: NodeId) {
        self.vu(i as u64);
    }
    pub fn oid(&mut self, o: Option<NodeId>) {
        self.vu(o.map(|i| i as u64 + 1).unwrap_or(0));
    }
    pub fn ids(&mut self, v: &[NodeId]) {
        self.vu(v.len() as u64);
        for i in v {
            self.id(*i);
        }
    }
    pub fn str(&mut self, s: &str) {
        self.vu(s.len() as u64);
        self.buf.extend(s.as_bytes());
    }
    pub fn strs(&mut self, v: &[String]) {
        self.vu(v.len() as u64);
        for s in v {
            self.str(s);
        }
    }
    pub fn ostr(&mut self, o: Option<&str>) {
        match o {
            Some(s) => {
                self.u8(1);
                self.str(s);
            }
            None => self.u8(0),
        }
    }
}

pub struct R<'a> {
    buf: &'a [u8],
    pos: usize,
    pub bad: bool,
}

impl R<'_> {
    pub fn new(buf: &[u8]) -> R<'_> {
        R { buf, pos: 0, bad: false }
    }
    /// Fin de flux — sections optionnelles ajoutées en fin de
    /// fichier (preuves/erreurs) sont ignorées par les vieux
    /// décodeurs et lues seulement si présentes ici.
    pub fn eof(&self) -> bool {
        self.pos >= self.buf.len()
    }
    fn take(&mut self, n: usize) -> &[u8] {
        if self.pos + n > self.buf.len() {
            self.bad = true;
            self.pos = self.buf.len();
            return &[];
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        s
    }
    pub fn u8(&mut self) -> u8 {
        self.take(1).first().copied().unwrap_or(0)
    }
    fn le(&mut self, n: usize) -> u64 {
        let mut b = [0u8; 8];
        let s = self.take(n);
        b[..s.len()].copy_from_slice(s);
        u64::from_le_bytes(b)
    }
    pub fn u32le(&mut self) -> u32 {
        self.le(4) as u32
    }
    pub fn u64le(&mut self) -> u64 {
        self.le(8)
    }
    pub fn i64le(&mut self) -> i64 {
        self.le(8) as i64
    }
    pub fn vu(&mut self) -> u64 {
        let mut v = 0u64;
        for i in 0..10 {
            let b = self.u8();
            v |= ((b & 0x7f) as u64) << (i * 7);
            if b & 0x80 == 0 {
                return v;
            }
        }
        self.bad = true;
        v
    }
    pub fn id(&mut self) -> NodeId {
        self.vu() as u32
    }
    pub fn oid(&mut self) -> Option<NodeId> {
        match self.vu() {
            0 => None,
            n => Some(n as u32 - 1),
        }
    }
    pub fn ids(&mut self) -> Vec<NodeId> {
        (0..self.vu()).map(|_| self.id()).collect()
    }
    pub fn str(&mut self) -> String {
        let n = self.vu() as usize;
        String::from_utf8_lossy(self.take(n)).into_owned()
    }
    pub fn strs(&mut self) -> Vec<String> {
        (0..self.vu()).map(|_| self.str()).collect()
    }
    pub fn ostr(&mut self) -> Option<String> {
        if self.u8() == 1 { Some(self.str()) } else { None }
    }
}
