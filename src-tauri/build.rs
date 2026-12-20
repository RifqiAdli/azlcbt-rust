fn main() {
    // Daftar command custom kita di sini supaya Tauri otomatis membuatkan
    // izin "allow-<nama-command>" (underscore jadi strip) yang dirujuk di
    // src-tauri/capabilities/default.json. Tanpa ini, invoke() dari JS akan
    // ditolak diam-diam oleh ACL Tauri walau command-nya sendiri ada.
    let commands = [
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
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(&commands)),
    )
    .expect("gagal menjalankan build script Tauri");
}
