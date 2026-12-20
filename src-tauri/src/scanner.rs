//! Pemindai proses yang berjalan di komputer selagi ujian aktif -- mendeteksi
//! aplikasi remote-desktop / screen-share / perekam layar yang umum dipakai
//! buat curang (dituntun orang lain dari jarak jauh, direkam buat dibagikan, dst).
//!
//! Ini BUKAN replacement Task Manager / registry lock -- sengaja tidak menonaktifkan
//! Task Manager atau mengutak-atik registry Windows (berisiko kalau dijalankan di
//! komputer lab yang dipakai bersama tanpa izin admin). Yang dilakukan cuma:
//! ketahuan -> catat sebagai pelanggaran (lewat jalur yang sama dengan "pindah
//! halaman" di assets/js/ujian.js) + beri tahu pengawas lewat dialog native.

use sysinfo::{ProcessesToUpdate, System};

/// Nama proses (tanpa ekstensi, huruf kecil) yang dianggap mencurigakan selama ujian.
/// Sengaja tidak memasukkan aplikasi chat/video-call umum (WhatsApp, Zoom, Teams) di
/// sini -- itu bisa saja dipakai legitimately untuk hal lain; fokus ke alat yang
/// fungsinya memang kendali jarak jauh / rekam layar.
const DAFTAR_TERLARANG: &[&str] = &[
    "anydesk",
    "teamviewer",
    "teamviewer_service",
    "rustdesk",
    "ammyy",
    "ammyyadmin",
    "supremo",
    "supremocontrol",
    "ultraviewer",
    "ultraviewer_desktop",
    "radmin",
    "radminviewer",
    "chromeremotedesktophost",
    "vncviewer",
    "winvnc",
    "tightvnc",
    "realvnc",
    "showmypc",
    "zohoassist",
    "obs64",
    "obs32",
    "bandicam",
    "camtasia",
    "action",
];

pub struct Pemindai {
    sys: System,
}

impl Pemindai {
    pub fn baru() -> Self {
        Self { sys: System::new() }
    }

    /// Mengembalikan nama (tampilan) proses terlarang pertama yang ditemukan, kalau ada.
    pub fn cek(&mut self) -> Option<String> {
        self.sys.refresh_processes(ProcessesToUpdate::All, true);
        for (_pid, proc_) in self.sys.processes() {
            let nama_asli = proc_.name().to_string_lossy().to_string();
            let nama_bersih = nama_asli
                .to_lowercase()
                .trim_end_matches(".exe")
                .to_string();
            if DAFTAR_TERLARANG.iter().any(|t| nama_bersih == *t || nama_bersih.contains(t)) {
                return Some(nama_asli);
            }
        }
        None
    }
}
