mod audio;
mod capture;
mod webrtc;
mod windows_list;

use windows_list::{get_open_windows, is_cursor_visible_on_target_window, WindowInfo};

#[tauri::command]
fn list_open_windows() -> Vec<WindowInfo> {
    get_open_windows()
}

#[tauri::command]
fn check_cursor_visible(target_hwnd: isize) -> bool {
    is_cursor_visible_on_target_window(target_hwnd)
}

#[tauri::command]
async fn start_broadcast(hwnd: isize, pid: u32, fps: u32, resolution: String) -> Result<String, String> {
    capture::start_window_capture(hwnd, fps, &resolution)?;
    audio::start_process_audio_loopback(pid)?;
    webrtc::start_webrtc_session().await?;
    Ok("Transmissão iniciada".into())
}

#[tauri::command]
async fn stop_broadcast() -> Result<String, String> {
    capture::stop_window_capture();
    audio::stop_process_audio_loopback();
    webrtc::stop_webrtc_session().await;
    Ok("Transmissão encerrada".into())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_open_windows,
            check_cursor_visible,
            start_broadcast,
            stop_broadcast
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o aplicativo Tauri");
}