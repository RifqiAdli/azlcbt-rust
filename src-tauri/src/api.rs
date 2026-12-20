//! Pemanggil endpoint JSON AZLCBT (siswa/api_login.php, siswa/api_dashboard.php,
//! siswa/api_logout.php) -- kontrak field persis sama dengan yang dipakai App
//! Android, supaya backend tidak perlu diubah sama sekali untuk app desktop ini.

use crate::state::{AppState, COOKIE_NAME, UA_STRING};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LoginResponse {
    pub sukses: bool,
    pub pesan: Option<String>,
    pub nama: Option<String>,
    pub kelas: Option<String>,
    pub foto: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SiswaDto {
    pub nama: String,
    pub nisn: Option<String>,
    pub kelas: String,
    pub foto: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UjianDto {
    pub id: i64,
    pub nama_ujian: String,
    pub mapel: String,
    pub tanggal: Option<String>,
    pub tanggal_label: Option<String>,
    pub jam_mulai: String,
    pub jam_selesai: String,
    pub durasi_menit: i64,
    pub wajib_app: bool,
    pub status_peserta: String,
    pub nilai: Option<f64>,
    pub bisa_review: bool,
    pub aksi: String,
    pub mulai_epoch_ms: Option<i64>,
    pub pesan_sesi: Option<String>,
    pub info_sesi: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DashboardResponse {
    pub sukses: bool,
    pub pesan: Option<String>,
    pub siswa: Option<SiswaDto>,
    pub ujian: Option<Vec<UjianDto>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SimpleResponse {
    pub sukses: bool,
    pub pesan: Option<String>,
}

fn pangkas_slash(u: &str) -> String {
    u.trim_end_matches('/').to_string()
}

/// Ambil nilai cookie "AZLSESS" dari header Set-Cookie respons manapun, kalau ada.
fn ambil_cookie_sesi(resp: &reqwest::Response) -> Option<String> {
    for v in resp.headers().get_all(reqwest::header::SET_COOKIE) {
        if let Ok(s) = v.to_str() {
            let prefix = format!("{}=", COOKIE_NAME);
            if let Some(rest) = s.strip_prefix(&prefix) {
                let nilai = rest.split(';').next().unwrap_or("").to_string();
                if !nilai.is_empty() {
                    return Some(nilai);
                }
            }
        }
    }
    None
}

pub async fn login(
    state: &AppState,
    base_url: &str,
    username: &str,
    password: &str,
) -> Result<LoginResponse, String> {
    let url = format!("{}/siswa/api_login.php", pangkas_slash(base_url));
    let body = serde_json::json!({ "username": username, "password": password });
    let resp = state
        .http
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Tidak bisa menghubungi server: {}", e))?;

    if let Some(c) = ambil_cookie_sesi(&resp) {
        state.set_cookie_value(c);
    }
    let teks = resp
        .text()
        .await
        .map_err(|e| format!("Gagal membaca balasan server: {}", e))?;
    serde_json::from_str::<LoginResponse>(&teks)
        .map_err(|_| "Balasan server tidak dikenali (bukan JSON yang valid).".to_string())
}

pub async fn dashboard(state: &AppState, base_url: &str) -> Result<DashboardResponse, String> {
    let url = format!("{}/siswa/api_dashboard.php", pangkas_slash(base_url));
    let mut req = state.http.get(&url);
    if let Some(c) = state.get_cookie_header() {
        req = req.header(reqwest::header::COOKIE, c);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| format!("Tidak bisa menghubungi server: {}", e))?;
    if let Some(c) = ambil_cookie_sesi(&resp) {
        state.set_cookie_value(c);
    }
    let teks = resp
        .text()
        .await
        .map_err(|e| format!("Gagal membaca balasan server: {}", e))?;
    serde_json::from_str::<DashboardResponse>(&teks)
        .map_err(|_| "Balasan server tidak dikenali (bukan JSON yang valid).".to_string())
}

pub async fn logout(state: &AppState, base_url: &str) -> Result<SimpleResponse, String> {
    let url = format!("{}/siswa/api_logout.php", pangkas_slash(base_url));
    let mut req = state.http.get(&url);
    if let Some(c) = state.get_cookie_header() {
        req = req.header(reqwest::header::COOKIE, c);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| format!("Tidak bisa menghubungi server: {}", e))?;
    let teks = resp.text().await.unwrap_or_default();
    state.clear_cookie();
    serde_json::from_str::<SimpleResponse>(&teks).or(Ok(SimpleResponse {
        sukses: true,
        pesan: None,
    }))
}

/// Dipakai cuma untuk memastikan konstanta UA ikut terpakai (dihindari warning
/// "unused" kalau suatu saat modul lain belum memakainya langsung).
pub fn user_agent() -> &'static str {
    UA_STRING
}
