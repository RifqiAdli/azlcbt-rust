use std::sync::atomic::AtomicI64;
use std::sync::Mutex;

/// User-Agent tetap, dipakai SAMA PERSIS oleh request native (reqwest) maupun
/// webview ujian. Ini penting: config/security.php::azlMulaiSesi() di backend
/// mengikat sesi PHP ke hash User-Agent -- kalau UA beda antara request native
/// dan webview, sesi dianggap "dicuri" dan langsung dihapus (balik ke layar
/// login). String ini juga sengaja mengandung "AZLCBTApp" karena
/// config/functions.php::dariAppAndroid() mengenali app resmi lewat substring
/// itu (dipakai untuk ujian yang wajib_app = pengecekan anti-browser biasa).
pub const UA_STRING: &str = "AZLCBTDesktop/1.0 AZLCBTApp/1.0";

/// Nama cookie sesi PHP (lihat config/security.php: session_name('AZLSESS')).
pub const COOKIE_NAME: &str = "AZLSESS";

pub struct AppState {
    pub http: reqwest::Client,
    pub base_url: Mutex<Option<String>>,
    /// Nilai mentah cookie sesi (tanpa nama), diisi begitu login/aksi lain berhasil
    /// dan server membalas Set-Cookie.
    pub session_cookie: Mutex<Option<String>>,
    pub exam_active: std::sync::atomic::AtomicBool,
    /// Epoch ms sampai kapan "keluar halaman" dianggap wajar (bukan pelanggaran) --
    /// dipakai saat App sendiri yang membuka dialog Windows (mis. Focus Assist),
    /// supaya tidak kehitung sebagai siswa pindah aplikasi.
    pub grace_until_ms: AtomicI64,
}

impl AppState {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .user_agent(UA_STRING)
            .redirect(reqwest::redirect::Policy::limited(5))
            .build()
            .expect("gagal membuat HTTP client");
        Self {
            http,
            base_url: Mutex::new(None),
            session_cookie: Mutex::new(None),
            exam_active: std::sync::atomic::AtomicBool::new(false),
            grace_until_ms: AtomicI64::new(0),
        }
    }

    pub fn get_base_url(&self) -> Option<String> {
        self.base_url.lock().unwrap().clone()
    }

    pub fn set_base_url_mem(&self, url: String) {
        *self.base_url.lock().unwrap() = Some(url);
    }

    pub fn get_cookie_header(&self) -> Option<String> {
        self.session_cookie
            .lock()
            .unwrap()
            .clone()
            .map(|v| format!("{}={}", COOKIE_NAME, v))
    }

    pub fn set_cookie_value(&self, v: String) {
        *self.session_cookie.lock().unwrap() = Some(v);
    }

    pub fn clear_cookie(&self) {
        *self.session_cookie.lock().unwrap() = None;
    }

    pub fn now_ms() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    }

    pub fn tandai_keluar_sengaja(&self, detik: i64) {
        self.grace_until_ms
            .store(Self::now_ms() + detik * 1000, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn dalam_masa_toleransi(&self) -> bool {
        Self::now_ms() < self.grace_until_ms.load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// Konfigurasi yang disimpan permanen di disk (folder config user), sejauh ini cuma
/// alamat server -- mirip "Ganti alamat server" di App Android.
#[derive(serde::Serialize, serde::Deserialize, Default)]
pub struct KonfigDisk {
    pub base_url: Option<String>,
}

pub fn path_konfig() -> std::path::PathBuf {
    let dir = dirs::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("AZLCBT Ujian");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("config.json")
}

pub fn baca_konfig_disk() -> KonfigDisk {
    let p = path_konfig();
    match std::fs::read_to_string(&p) {
        Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
        Err(_) => KonfigDisk::default(),
    }
}

pub fn simpan_konfig_disk(k: &KonfigDisk) {
    if let Ok(s) = serde_json::to_string_pretty(k) {
        let _ = std::fs::write(path_konfig(), s);
    }
}
