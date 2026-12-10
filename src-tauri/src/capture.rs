pub fn start_window_capture(hwnd: isize, fps: u32, resolution: &str) -> Result<(), String> {
    println!(
        "[WGC] Iniciando captura da janela HWND={} a {} FPS ({})",
        hwnd, fps, resolution
    );
    // Próxima etapa com a IA: implementar IGraphicsCaptureItemInterop::CreateForWindow(hwnd)
    // com IsCursorCaptureEnabled = false e desenhar cursor via GetCursorInfo/DrawIconEx
    // apenas quando windows_list::is_cursor_visible_on_target_window(hwnd) == true.
    Ok(())
}

pub fn stop_window_capture() {
    println!("[WGC] Captura de janela encerrada.");
}