use tauri::{Emitter, Window};
use crate::animation::{generate, AnimationConfig};

#[tauri::command]
pub async fn generate_animation(
    window: Window,
    config: AnimationConfig,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = generate(&config, |p| {
            let _ = window.emit("animation-progress", p);
        })?;
        Ok::<String, String>(path.to_string_lossy().to_string())
    })
    .await
    .map_err(|e| format!("Error interno: {e}"))?
}

#[tauri::command]
pub async fn save_animation(source: String, destination: String) -> Result<(), String> {
    std::fs::copy(&source, &destination)
        .map_err(|e| format!("No se pudo guardar: {e}"))?;
    let _ = std::fs::remove_file(&source);
    Ok(())
}