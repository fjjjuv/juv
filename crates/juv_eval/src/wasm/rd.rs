//! Lecteur binaire Wasm (T2) — curseur + LEB128 + littéraux IEEE.
//! Tout dépassement → `Err("tronqué")` : un .wasm corrompu refusé
//! cleanly, never panic.

pub struct R<'a> {
    pub b: &'a [u8],
    pub i: usize,
}

impl<'a> R<'a> {
    pub fn new(b: &'a [u8]) -> Self {
        Self { b, i: 0 }
    }
    pub fn done(&self) -> bool {
        self.i >= self.b.len()
    }
    pub fn need(&self, n: usize) -> Result<(), String> {
        if self.i + n <= self.b.len() {
            Ok(())
        } else {
            Err("wasm : octets tronqués".into())
        }
    }
    pub fn u8(&mut self) -> Result<u8, String> {
        self.need(1)?;
        let v = self.b[self.i];
        self.i += 1;
        Ok(v)
    }
    /// LEB128 non signé ≤32 bits.
    pub fn u32(&mut self) -> Result<u32, String> {
        let (mut v, mut s) = (0u32, 0u32);
        loop {
            let b = self.u8()?;
            v |= ((b & 0x7f) as u32) << s;
            if b & 0x80 == 0 {
                return Ok(v);
            }
            s += 7;
            if s > 35 {
                return Err(juv_rt::terr!("wasm: invalid leb u32", "wasm : leb u32 invalide"));
            }
        }
    }
    /// LEB128 signé ≤64 bits.
    pub fn i64(&mut self) -> Result<i64, String> {
        let (mut v, mut s) = (0i64, 0u32);
        loop {
            let b = self.u8()?;
            v |= ((b & 0x7f) as i64) << s;
            s += 7;
            if b & 0x80 == 0 {
                if s < 64 && b & 0x40 != 0 {
                    v |= -1i64 << s;
                }
                return Ok(v);
            }
            if s > 70 {
                return Err(juv_rt::terr!("wasm: invalid leb i64", "wasm : leb i64 invalide"));
            }
        }
    }
    /// Alias signé 32 bits (const i32, blocktype -64+k…).
    pub fn i32(&mut self) -> Result<i32, String> {
        Ok(self.i64()? as i32)
    }
    pub fn f32(&mut self) -> Result<f32, String> {
        self.need(4)?;
        let v = f32::from_le_bytes(self.b[self.i..self.i + 4].try_into().unwrap());
        self.i += 4;
        Ok(v)
    }
    pub fn f64(&mut self) -> Result<f64, String> {
        self.need(8)?;
        let v = f64::from_le_bytes(self.b[self.i..self.i + 8].try_into().unwrap());
        self.i += 8;
        Ok(v)
    }
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], String> {
        self.need(n)?;
        let v = &self.b[self.i..self.i + n];
        self.i += n;
        Ok(v)
    }
    /// `vec(u8)` longueur-préfixée → tranche utf-8 (noms).
    pub fn name(&mut self) -> Result<String, String> {
        let n = self.u32()? as usize;
        let b = self.bytes(n)?;
        String::from_utf8(b.to_vec()).map_err(|_| juv_rt::terr!("wasm: non-utf-8 name", "wasm : nom non utf-8"))
    }
    /// Section: `id u32size payload` → payload slice.
    pub fn section(&mut self) -> Result<(u8, &'a [u8]), String> {
        let id = self.u8()?;
        let n = self.u32()? as usize;
        Ok((id, self.bytes(n)?))
    }
}
