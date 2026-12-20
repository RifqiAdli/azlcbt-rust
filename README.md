# AZLCBT Desktop (Rust + Tauri)

Aplikasi desktop untuk AZLCBT — shell native Rust/Tauri untuk login & dashboard,
plus jendela WebView terkunci (fullscreen, tidak bisa ditutup, pemindai aplikasi
mencurigakan) khusus buat mengerjakan ujian. Backend yang dipakai **sama persis**
dengan yang dipakai App Android (`siswa/api_login.php`, `siswa/api_dashboard.php`,
`siswa/api_logout.php`, dan halaman ujian biasa) — jadi **tidak perlu ubah apa pun**
di server PHP untuk menjalankan app ini (satu-satunya tambahan kecil ada di
`assets/js/ujian.js`: satu fungsi `window.azlPelanggaranDariApp` buat jembatan
pemindai proses, lihat diff-nya di zip web terpisah).

## PENTING — keterbatasan sandbox tempat project ini ditulis

Project ini ditulis di sandbox Linux yang **tidak punya** library `webkit2gtk`
(dibutuhkan Tauri buat compile linux) **dan tidak punya** toolchain cross-compile
ke Windows. Jadi:

- Modul murni Rust yang tidak bergantung ke Tauri (`src-tauri/src/state.rs`,
  `api.rs`, `scanner.rs`) **sudah dicoba `cargo check` beneran dan lolos bersih**
  (dites terpisah di sandbox ini, lihat riwayat chat kalau penasaran).
- Bagian yang memakai API Tauri langsung (`src-tauri/src/lib.rs` — bikin jendela,
  titip cookie sesi, kunci fullscreen, dll) **belum pernah benar-benar dicompile**.
  Tiap API yang dipakai sudah dicek satu-satu ke dokumentasi resmi docs.rs Tauri
  (`set_cookie`, `navigate`, `on_navigation`, `fullscreen`, `always_on_top`,
  `on_window_event`/`CloseRequested`, sistem izin ACL custom command) supaya
  risikonya sekecil mungkin, tapi **tetap mungkin ada 1-2 typo kecil** yang baru
  ketahuan pas benar-benar di-build.

Jadi: build pertama kali di komputer Windows kamu sendiri (atau lewat GitHub Actions
yang sudah disiapkan di `.github/workflows/build-windows.yml`), dan kalau ada error
compile, biasanya cuma typo kecil di `lib.rs` — kirim pesan error-nya ke saya, saya
bantu perbaiki cepat.

## Cara build

### Opsi A — build sendiri di Windows

1. Install [Rust](https://rustup.rs) dan [Node.js](https://nodejs.org) (versi LTS).
2. Pastikan **WebView2 Runtime** terpasang (bawaan Windows 10/11 versi baru,
   biasanya sudah ada).
3. Buka folder project ini di terminal (PowerShell), lalu:
   ```
   npm install
   npm run build
   ```
4. Installer (`.exe`) akan muncul di:
   `src-tauri/target/release/bundle/nsis/`

Untuk coba jalan tanpa bikin installer dulu (mode development, hot-reload):
```
npm run dev
```

### Opsi B — build otomatis lewat GitHub Actions (tidak perlu install apa-apa)

1. Push folder project ini ke repo GitHub.
2. Buka tab **Actions** di repo itu, workflow "Build Windows installer" akan
   otomatis jalan (atau klik **Run workflow** untuk jalan manual).
3. Setelah selesai (~beberapa menit), buka halaman run-nya, scroll ke bagian
   **Artifacts**, unduh `AZLCBT-Desktop-Windows-installer.zip` — isinya installer
   `.exe` siap pakai.

## Yang sudah jadi

- Login + dashboard native (Rust/Tauri), pakai endpoint JSON yang sama dengan App
  Android — otomatis cocok dengan `wajib_app` (anti-browser biasa) karena
  User-Agent-nya sengaja mengandung `AZLCBTApp`.
- Alamat server bisa diganti dari tombol "Ganti alamat server", tersimpan permanen
  di `%APPDATA%/AZLCBT Ujian/config.json`.
- Jendela ujian: fullscreen + selalu di atas + **tidak bisa ditutup** (Alt+F4
  ditahan, keluar dialog peringatan) selama ujian masih berjalan — otomatis
  terbuka lagi begitu webview berpindah ke halaman "selesai ujian"/"hasil
  ujian"/"login" (dideteksi dari path URL, bukan nunggu halaman web manggil balik,
  jadi tetap jalan walau domain Rifqi ganti-ganti).
- Titip cookie sesi PHP ke WebView sebelum halaman ujian dimuat — jadi **tidak**
  diminta login ulang di jendela ujian (akar masalah yang sama dengan App Android
  dulu, sudah ditangani dengan cara yang sama: User-Agent request native & WebView
  disamakan persis).
- Pemindai proses tiap ~4 detik selagi ujian berjalan: kalau ketahuan ada
  AnyDesk/TeamViewer/RustDesk/UltraViewer/VNC/OBS/dll yang jalan, dicatat sebagai
  pelanggaran (lewat jalur yang sama dengan "pindah halaman") + muncul peringatan
  di layar ujian. Daftar aplikasinya ada di `src-tauri/src/scanner.rs`, gampang
  ditambah/dikurangi.
- Tombol buka pengaturan **Fokus Bantuan (Focus Assist)** Windows di dalam app
  (mirip chip DND di App Android) — membuka `ms-settings:quiet-hours`.

## Yang SENGAJA belum ada (dan kenapa)

- **Blokir Alt+Tab / tombol Win** lewat *low-level keyboard hook* Windows —
  starting point kodenya ada di `src-tauri/src/lockdown_hook_eksperimental.rs`
  (**sengaja tidak ikut dicompile**, lihat komentar di bagian atas file itu).
  Kode WinAPI mentah seperti ini gampang meleset tipe data antar versi crate,
  jadi harus dites manual langsung di Windows sebelum diaktifkan beneran — bukan
  sesuatu yang aman dikirim "percobaan pertama" ke siswa.
- **Menonaktifkan Task Manager** lewat Registry — sengaja TIDAK dibuat. Itu
  mengubah pengaturan Windows yang dipakai bersama (kalau komputernya laptop lab
  sekolah), berisiko kalau lupa dibalikin, dan butuh izin admin yang mungkin tidak
  selalu ada di tiap komputer siswa.
- Ctrl+Alt+Del tidak bisa & tidak boleh diblokir aplikasi apa pun — itu memang
  direservasi Windows sendiri untuk keamanan.

## Struktur folder

```
src/                      frontend (HTML/CSS/JS polos, tanpa framework/bundler)
src-tauri/
  src/
    lib.rs                wiring utama: command, jendela ujian, kunci, pemindai
    state.rs               state app (alamat server, cookie sesi, User-Agent)
    api.rs                 pemanggil api_login.php/api_dashboard.php/api_logout.php
    scanner.rs              pemindai proses remote-desktop/perekam-layar
    lockdown.rs             flag "ujian sedang aktif"
    lockdown_hook_eksperimental.rs   starting point blokir Alt+Tab (belum aktif)
  capabilities/default.json   izin command custom buat jendela "main"
  tauri.conf.json
.github/workflows/build-windows.yml   CI build installer Windows otomatis
```
