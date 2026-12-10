pub fn start_process_audio_loopback(pid: u32) -> Result<(), String> {
    println!("[WASAPI] Iniciando captura de áudio isolada para PID={}", pid);
    // Próxima etapa com a IA: implementar ActivateAudioInterfaceAsync com
    // VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK e PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE.
    Ok(())
}

pub fn stop_process_audio_loopback() {
    println!("[WASAPI] Captura de áudio isolada encerrada.");
}