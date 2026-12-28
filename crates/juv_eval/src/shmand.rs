//! Android — POSIX `shm_open` n'existe pas dans bionic : le symbole
//! indéfini faisait échouer le chargement de `libjuv.so` entière
//! (N59 — 100 % des APK crashaient au lancement). Ici : `memfd_create`
//! + registre `nom → fd` en-process (la sémantique cross-process par
//! nom exige binder/ASharedMemory — hors de portée ; un seul processus
//! applicatif existe de toute façon sur Android).

extern "C" {
    fn syscall(n: i64, ...) -> i64;
    fn close(fd: i32) -> i32;
    fn ftruncate(fd: i32, l: i64) -> i32;
    fn mmap(a: usize, l: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8;
    fn munmap(a: *mut u8, l: usize) -> i32;
}

// arm64 (seul ABI ciblé) : __NR_memfd_create = 279.
const SYS_MEMFD: i64 = 279;

static REG: std::sync::Mutex<Option<std::collections::HashMap<String, i32>>> =
    std::sync::Mutex::new(None);

fn reg<T>(f: impl FnOnce(&mut std::collections::HashMap<String, i32>) -> T) -> Option<T> {
    let mut g = REG.lock().ok()?;
    Some(f(g.get_or_insert_with(Default::default)))
}

pub fn unmap(p: usize, size: usize) {
    unsafe { munmap(p as *mut u8, size) };
}

pub fn closeh(h: usize) {
    unsafe { close(h as i32) };
}

/// Retire le nom + ferme le fd (POSIX `shm_unlink` proche : les
/// mappings déjà faits survivent jusqu'à `unmap`).
pub fn unlink(name: &str) {
    if let Some(fd) = reg(|r| r.remove(&format!("/juv_{name}"))).flatten() {
        unsafe { close(fd) };
    }
}

/// `(fd, ptr)` — lookup nommé puis `memfd`+`ftruncate`+`mmap`.
/// `create=false` sur nom inconnu → `None` (comme POSIX).
pub fn map(name: &str, size: usize, create: bool) -> Option<(usize, usize)> {
    let key = format!("/juv_{name}");
    let fd = reg(|r| {
        if let Some(&fd) = r.get(&key) {
            return Some(fd);
        }
        if !create {
            return None;
        }
        let c = std::ffi::CString::new(&key[1..]).ok()?;
        let fd = unsafe { syscall(SYS_MEMFD, c.as_ptr(), 0) } as i32;
        if fd < 0 {
            return None;
        }
        if unsafe { ftruncate(fd, size as i64) } != 0 {
            unsafe { close(fd) };
            return None;
        }
        r.insert(key.clone(), fd);
        Some(fd)
    })??;
    let p = unsafe { mmap(0, size, 3, 1, fd, 0) }; // RW, SHARED
    if p.is_null() || p as isize == -1 {
        return None;
    }
    Some((fd as usize, p as usize))
}
