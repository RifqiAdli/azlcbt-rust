//! PERINGATAN: file ini SENGAJA TIDAK didaftarkan sebagai `mod` di lib.rs, jadi
//! TIDAK ikut dicompile oleh `cargo tauri build` secara default. Ini cuma starting
//! point kalau nanti mau menambahkan blokir Alt+Tab / tombol Win lewat low-level
//! keyboard hook Windows (WH_KEYBOARD_LL).
//!
//! Kenapa belum diaktifkan: kode binding WinAPI mentah seperti ini gampang sekali
//! meleset tipe data antar versi crate `windows`, dan harus dites langsung di mesin
//! Windows asli (sandbox tempat project ini ditulis cuma Linux, tidak bisa
//! mengompilasi target Windows sama sekali, apalagi menjalankan hook beneran).
//!
//! Cara memakai (kalau sudah siap dites manual):
//! 1. Tambahkan `mod lockdown_hook_eksperimental;` di main.rs/lib.rs.
//! 2. Panggil `lockdown_hook_eksperimental::pasang()` saat ujian mulai, dan
//!    `lockdown_hook_eksperimental::lepas()` saat ujian selesai.
//! 3. `cargo build` di Windows, perbaiki error tipe data yang muncul (biasanya
//!    seputar HHOOK/HINSTANCE/HMODULE berubah antar versi crate `windows`).
//! 4. Tes manual: pastikan Alt+Tab & tombol Win tertahan selama ujian aktif, dan
//!    TIDAK tertahan lagi begitu ujian selesai (supaya PC tidak "terkunci permanen"
//!    kalau app menutup tidak normal / crash).
//!
//! Ctrl+Alt+Del tidak bisa & tidak boleh dicoba diblokir -- itu "secure attention
//! sequence" yang direservasi Windows sendiri untuk keamanan (supaya program jahat
//! tidak bisa menyamar jadi layar login).

#![allow(dead_code)]

use crate::lockdown::aktif;
use std::sync::OnceLock;
use windows::Win32::Foundation::{HMODULE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_LWIN, VK_RWIN, VK_TAB};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
    UnhookWindowsHookEx, HHOOK, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

static HOOK_HANDLE: OnceLock<std::sync::Mutex<Option<HHOOK>>> = OnceLock::new();

fn handle_slot() -> &'static std::sync::Mutex<Option<HHOOK>> {
    HOOK_HANDLE.get_or_init(|| std::sync::Mutex::new(None))
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && aktif() {
        let ks = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        let vk = ks.vkCode;
        let tombol_turun = wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN;
        let is_win = vk == VK_LWIN.0 as u32 || vk == VK_RWIN.0 as u32;
        let alt_sedang_turun = (ks.flags.0 & 0x20) != 0; // LLKHF_ALTDOWN
        let is_alt_tab = tombol_turun && vk == VK_TAB.0 as u32 && alt_sedang_turun;
        let is_win_key = tombol_turun && is_win;
        let is_ctrl_esc = tombol_turun && vk == VK_ESCAPE.0 as u32;

        if is_alt_tab || is_win_key || is_ctrl_esc {
            return LRESULT(1);
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

pub fn pasang() {
    if handle_slot().lock().unwrap().is_some() {
        return;
    }
    std::thread::spawn(|| unsafe {
        let hinstance: HMODULE = GetModuleHandleW(None).unwrap_or_default();
        let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), hinstance, 0) {
            Ok(h) => h,
            Err(_) => return,
        };
        *handle_slot().lock().unwrap() = Some(hook);

        let mut msg = MSG::default();
        while aktif() {
            let ada = GetMessageW(&mut msg, None, 0, 0);
            if ada.0 <= 0 {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if let Some(h) = handle_slot().lock().unwrap().take() {
            let _ = UnhookWindowsHookEx(h);
        }
    });
}

pub fn lepas() {
    crate::lockdown::set_aktif(false);
}
