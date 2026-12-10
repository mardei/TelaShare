pub async fn start_webrtc_session() -> Result<(), String> {
    println!("[WebRTC] Sessão de transmissão preparada.");
    Ok(())
}

pub async fn stop_webrtc_session() {
    println!("[WebRTC] Sessão encerrada.");
}