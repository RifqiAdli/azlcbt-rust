mod api;
mod lockdown;
mod scanner;
mod state;

use state::{AppState, COOKIE_NAME, UA_STRING};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

const LABEL_UJIAN: &str = "ujian";

/// Halaman-halaman yang menandakan sesi ujian di jendela webview sudah SELESAI
/// (dikerjakan sampai akhir, waktu habis, atau sesi/login berakhir) -- begitu
/// webview berpindah ke salah satu ini, kunci (fullscreen/always-on-top/cegah-
/// tutup/pemindai proses) dilepas otomatis dari sisi Rust. Sengaja dideteksi
/// lewat path URL (bukan menunggu halaman ujian memanggil balik ke Rust), supaya
/// tidak bergantung sama sekali pada izin IPC halaman remote -- selalu bekerja
/// walau domain Rifqi di-ganti-ganti. Path persis mengikuti $cfg['urlSelesai']/
/// ['urlHasil']/['urlLogin'] di siswa/ujian.php.
const HALAMAN_SELESAI: &[&str] = &["/siswa/selesai.php", "/siswa/ujian_selesai.php", "/siswa/login.php"];

fn halaman_penanda_selesai(url: &url::Url) -> bool {
    let path = url.path();
    HALAMAN_SELESAI.iter().any(|p| path.ends_with(p))
}

fn lepas_kunci(app: &tauri::AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        state.exam_active.store(false, std::sync::atomic::Ordering::SeqCst);
    }
    lockdown::set_aktif(false);
    if let Some(w) = app.get_webview_window(LABEL_UJIAN) {
        let _ = w.set_always_on_top(false);
        let _ = w.set_fullscreen(false);
        let _ = w.set_decorations(true);
    }
}

#[tauri::command]
fn get_base_url(state: tauri::State<AppState>) -> Option<String> {
    state.get_base_url()
}

#[tauri::command]
fn set_base_url(state: tauri::State<AppState>, url: String) -> Result<(), String> {
    let bersih = url.trim().trim_end_matches('/').to_string();
    if bersih.is_empty() {
        return Err("Alamat server tidak boleh kosong.".into());
    }
    state.set_base_url_mem(bersih.clone());
    state::simpan_konfig_disk(&state::KonfigDisk {
        base_url: Some(bersih),
    });
    Ok(())
}

#[tauri::command]
async fn login(
    state: tauri::State<'_, AppState>,
    username: String,
    password: String,
) -> Result<api::LoginResponse, String> {
    let base = state
        .get_base_url()
        .ok_or_else(|| "Alamat server belum diisi.".to_string())?;
    api::login(&state, &base, &username, &password).await
}

#[tauri::command]
async fn dashboard(state: tauri::State<'_, AppState>) -> Result<api::DashboardResponse, String> {
    let base = state
        .get_base_url()
        .ok_or_else(|| "Alamat server belum diisi.".to_string())?;
    api::dashboard(&state, &base).await
}

#[tauri::command]
async fn logout(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let base = state
        .get_base_url()
        .ok_or_else(|| "Alamat server belum diisi.".to_string())?;
    api::logout(&state, &base).await?;
    Ok(())
}

#[tauri::command]
fn tandai_keluar_sengaja(state: tauri::State<AppState>, detik: i64) {
    state.tandai_keluar_sengaja(detik);
}

/// Buka (atau kalau Focus Assist tidak tersedia di versi Windows-nya, abaikan
/// dengan tenang) halaman pengaturan "Fokus Bantuan" / Focus Assist Windows.
/// Ini dipanggil dari tombol di jendela ujian, mirip chip DND di App Android --
/// bisa dipakai kapan saja, tidak bergantung fitur lain berhasil aktif dulu.
#[tauri::command]
fn buka_pengaturan_fokus(state: tauri::State<AppState>) {
    state.tandai_keluar_sengaja(30);
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", "ms-settings:quiet-hours"])
            .spawn();
    }
}

#[tauri::command]
async fn buka_ujian(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    ujian_id: i64,
) -> Result<(), String> {
    let base = state
        .get_base_url()
        .ok_or_else(|| "Alamat server belum diisi.".to_string())?;
    let url_str = format!("{}/siswa/ujian.php?ujian_id={}", base, ujian_id);
    let url = url::Url::parse(&url_str).map_err(|e| format!("Alamat ujian tidak valid: {}", e))?;

    // Kalau jendela ujian sebelumnya masih ada (mis. siswa sempat pindah ujian lain
    // tanpa menutup app dengan benar), tutup paksa dulu supaya tidak dobel.
    if let Some(w) = app.get_webview_window(LABEL_UJIAN) {
        let _ = w.destroy();
    }

    let app_untuk_nav = app.clone();
    let webview = WebviewWindowBuilder::new(&app, LABEL_UJIAN, WebviewUrl::External(
        url::Url::parse("about:blank").unwrap(),
    ))
    .title("AZLCBT - Ujian")
    .visible(false)
    .fullscreen(true)
    .always_on_top(true)
    .decorations(false)
    .user_agent(UA_STRING)
    .on_navigation(move |url| {
        if halaman_penanda_selesai(url) {
            lepas_kunci(&app_untuk_nav);
        }
        true
    })
    .build()
    .map_err(|e| format!("Gagal membuka jendela ujian: {}", e))?;

    // Titipkan cookie sesi ke cookie-store webview SEBELUM navigasi ke halaman
    // ujian yang sebenarnya -- supaya request pertama sudah membawa sesi login,
    // tidak diminta login ulang (ini akar masalah yang sama persis dengan versi
    // Android: config/security.php::azlMulaiSesi() mengikat sesi ke User-Agent,
    // jadi UA_STRING di atas HARUS sama dengan yang dipakai reqwest di api.rs).
    if let Some(nilai) = state.session_cookie.lock().unwrap().clone() {
        let host = url.host_str().unwrap_or("").to_string();
        let aman_https = url.scheme() == "https";
        let cookie = cookie::Cookie::build((COOKIE_NAME, nilai))
            .domain(host)
            .path("/")
            .secure(aman_https)
            .http_only(true)
            .build();
        let _ = webview.set_cookie(cookie);
    }

    webview
        .navigate(url)
        .map_err(|e| format!("Gagal memuat halaman ujian: {}", e))?;
    webview.show().map_err(|e| format!("{}", e))?;

    state.exam_active.store(true, std::sync::atomic::Ordering::SeqCst);
    lockdown::set_aktif(true);

    let app_clone = app.clone();
    webview.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            if lockdown::aktif() {
                api.prevent_close();
                if let Some(w) = app_clone.get_webview_window(LABEL_UJIAN) {
                    let _ = w.eval(
                        "alert('Selesaikan atau akhiri ujian dulu lewat tombol di halaman ini sebelum menutup jendela.');",
                    );
                }
            }
        }
    });

    mulai_pemindai_latar(app);
    Ok(())
}

/// Dipanggil dari layar dashboard (tombol "Tutup jendela ujian") -- jaga-jaga
/// kalau karena sebab apa pun deteksi otomatis lewat on_navigation tidak sempat
/// jalan. Aman dipanggil kapan saja: melepas kunci dulu baru menutup jendelanya.
#[tauri::command]
fn akhiri_ujian(app: tauri::AppHandle) {
    lepas_kunci(&app);
    if let Some(w) = app.get_webview_window(LABEL_UJIAN) {
        let _ = w.destroy();
    }
}

/// Loop latar belakang yang mengecek proses remote-desktop/perekam-layar selagi
/// ujian berjalan. Berhenti sendiri begitu lockdown::aktif() == false.
fn mulai_pemindai_latar(app: tauri::AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut pemindai = scanner::Pemindai::baru();
        let mut peringatan_terakhir_ms: i64 = 0;
        loop {
            if !lockdown::aktif() {
                break;
            }
            if let Some(nama) = pemindai.cek() {
                let sekarang = AppState::now_ms();
                // Jangan spam -- kasih jeda minimal 20 detik antar peringatan yang sama.
                if sekarang - peringatan_terakhir_ms > 20_000 {
                    peringatan_terakhir_ms = sekarang;
                    if let Some(w) = app.get_webview_window(LABEL_UJIAN) {
                        let pesan = format!(
                            "Terdeteksi aplikasi mencurigakan berjalan ({}). Tutup aplikasi itu sekarang, aktivitas ini sudah dicatat untuk pengawas.",
                            nama
                        );
                        if let Ok(pesan_json) = serde_json::to_string(&pesan) {
                            let skrip = format!(
                                "window.azlPelanggaranDariApp && window.azlPelanggaranDariApp({});",
                                pesan_json
                            );
                            let _ = w.eval(skrip.as_str());
                        }
                    }
                }
            }
            tokio::time::sleep(std::time::Duration::from_secs(4)).await;
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::new())
        .setup(|app| {
            let state = app.state::<AppState>();
            let konfig = state::baca_konfig_disk();
            if let Some(u) = konfig.base_url {
                state.set_base_url_mem(u);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_base_url,
            set_base_url,
            login,
            dashboard,
            logout,
            buka_ujian,
            akhiri_ujian,
            tandai_keluar_sengaja,
            buka_pengaturan_fokus,
        ])
        .run(tauri::generate_context!())
        .expect("error saat menjalankan aplikasi AZLCBT Desktop");
}
