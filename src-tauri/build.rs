// Daftar command custom kita di sini supaya Tauri otomatis membuatkan
// izin "allow-<nama-command>" (underscore jadi strip) yang dirujuk di
// src-tauri/capabilities/default.json. Tanpa ini, invoke() dari JS akan
// ditolak diam-diam oleh ACL Tauri walau command-nya sendiri ada.
//
// Sengaja dijadikan `const` di luar main() (bukan `let` lokal) -- commands()
// butuh referensi yang hidup selamanya ('static), dan sebuah `const` array
// berisi string literal otomatis 'static, beda dengan variabel lokal di
// dalam fungsi yang cuma hidup sampai fungsi itu selesai.
const COMMANDS: &[&str] = &[
    "get_base_url",
    "set_base_url",
    "login",
    "dashboard",
    "logout",
    "buka_ujian",
    "akhiri_ujian",
    "tandai_keluar_sengaja",
    "buka_pengaturan_fokus",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("gagal menjalankan build script Tauri");
}
