//! Status global "ujian sedang aktif" -- dipakai beberapa tempat (mencegah window
//! ditutup, mematikan pemindai proses saat ujian berakhir, dst).
//!
//! Catatan jujur: blokir Alt+Tab/tombol Win lewat low-level keyboard hook Windows
//! SENGAJA belum diaktifkan di build bawaan ini. Kodenya butuh pengetesan langsung
//! di Windows asli (binding raw WinAPI gampang meleset tipe datanya dan sandbox
//! tempat project ini ditulis tidak bisa mengompilasi target Windows sama sekali).
//! Starting point implementasinya ada di `lockdown_hook_eksperimental.rs` (file itu
//! SENGAJA tidak didaftarkan sebagai module, jadi tidak ikut dicompile) -- kalau mau
//! dicoba, baca catatan di bagian atas file itu dulu.
//!
//! Tanpa hook itu, kunci yang tetap aktif penuh: fullscreen + always-on-top,
//! jendela ujian tidak bisa ditutup/Alt+F4 selama ujian berjalan (lihat lib.rs),
//! dan pemindai proses remote-desktop/perekam-layar (lihat scanner.rs).

use std::sync::atomic::{AtomicBool, Ordering};

/// True selagi ujian sedang berjalan di jendela webview.
pub static EXAM_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn set_aktif(aktif: bool) {
    EXAM_ACTIVE.store(aktif, Ordering::SeqCst);
}

pub fn aktif() -> bool {
    EXAM_ACTIVE.load(Ordering::SeqCst)
}
