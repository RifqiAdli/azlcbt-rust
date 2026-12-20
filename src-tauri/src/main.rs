// Sembunyikan jendela konsol tambahan di Windows build rilis (biar tidak ada
// jendela hitam cmd.exe nongol di belakang app saat dijalankan biasa).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    azlcbt_desktop_lib::run();
}
