//! T1 — primitives OS mémoire partagée (`shm.rs`) :
//! Windows `CreateFileMappingW`/`OpenFileMappingW`/`MapViewOfFile`/
//! `CloseHandle` ; POSIX `shm_open`/`mmap`/`shm_unlink`/`close`.
//! `map` → `(handle, ptr)` ; `closeh` ferme le handle/fd.

#[cfg(windows)]
pub mod imp {
    extern "system" {
        fn CreateFileMappingW(f: isize, a: usize, p: u32, hi: u32, lo: u32, n: *const u16) -> isize;
        fn OpenFileMappingW(acc: u32, inh: i32, n: *const u16) -> isize;
        fn MapViewOfFile(h: isize, acc: u32, hi: u32, lo: u32, n: usize) -> *mut u8;
        fn UnmapViewOfFile(p: *mut u8) -> i32;
        fn CloseHandle(h: isize) -> i32;
    }
    pub fn unmap(p: usize) {
        unsafe { UnmapViewOfFile(p as *mut u8) };
    }
    pub fn closeh(h: usize) {
        unsafe { CloseHandle(h as isize) };
    }
    /// Windows : l'objet meurt quand tous les handles ferment —
    /// le nom n'a pas besoin d'être retiré.
    pub fn unlink(_: &str) {}
    const RW: u32 = 0x4; // PAGE_READWRITE
    const ACC: u32 = 0xF001F; // FILE_MAP_ALL_ACCESS
    fn wide(n: &str) -> Vec<u16> {
        n.encode_utf16().chain(std::iter::once(0)).collect()
    }
    /// `(handle, ptr)` — `create` sinon `open`.
    pub fn map(name: &str, size: usize, create: bool) -> Option<(usize, usize)> {
        let w = wide(name);
        let h = unsafe {
            if create {
                CreateFileMappingW(-1, 0, RW, 0, size as u32, w.as_ptr())
            } else {
                OpenFileMappingW(ACC, 0, w.as_ptr())
            }
        };
        if h == 0 || h == -1 {
            return None;
        }
        let p = unsafe { MapViewOfFile(h, ACC, 0, 0, size) };
        if p.is_null() {
            return None;
        }
        Some((h as usize, p as usize))
    }
}

#[cfg(unix)]
pub mod imp {
    extern "C" {
        fn shm_open(n: *const std::ffi::c_char, f: i32, m: u32) -> i32;
        fn shm_unlink(n: *const std::ffi::c_char) -> i32;
        fn close(fd: i32) -> i32;
        fn ftruncate(fd: i32, l: i64) -> i32;
        fn mmap(a: usize, l: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8;
        fn munmap(a: *mut u8, l: usize) -> i32;
    }
    pub fn unmap(p: usize) {
        unsafe { munmap(p as *mut u8, 64) };
    }
    pub fn closeh(h: usize) {
        unsafe { close(h as i32) };
    }
    pub fn unlink(name: &str) {
        if let Ok(c) = std::ffi::CString::new(format!("/juv_{name}")) {
            unsafe { shm_unlink(c.as_ptr()) };
        }
    }
    pub fn map(name: &str, size: usize, create: bool) -> Option<(usize, usize)> {
        let c = std::ffi::CString::new(format!("/juv_{name}")).ok()?;
        // create=false → O_RDWR seul : un segment absent doit échouer
        // (sinon on recréerait un fichier vide → SIGBUS au premier accès).
        let flags = if create { 0o102 } else { 0o002 };
        let fd = unsafe { shm_open(c.as_ptr(), flags, 0o600) };
        if fd < 0 {
            return None;
        }
        if create {
            unsafe { ftruncate(fd, size as i64) };
        }
        let p = unsafe { mmap(0, size, 3, 1, fd, 0) }; // RW, SHARED
        if p.is_null() || p as isize == -1 {
            return None;
        }
        Some((fd as usize, p as usize))
    }
}

#[cfg(not(any(windows, unix)))]
pub mod imp {
    pub fn map(_: &str, _: usize, _: bool) -> Option<(usize, usize)> {
        None
    }
    pub fn unmap(_: usize) {}
    pub fn closeh(_: usize) {}
    pub fn unlink(_: &str) {}
}
