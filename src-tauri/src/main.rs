use tauri::Manager;
use std::fs;
use std::process::Command;

#[tauri::command]
fn get_hardware_id() -> Result<String, String> {
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("ioreg").args(&["-rd1", "-c", "IOPlatformExpertDevice"]).output();
        match output {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines() {
                    if line.contains("IOPlatformUUID") {
                        let parts: Vec<&str> = line.split('=').collect();
                        if parts.len() == 2 { return Ok(parts[1].trim().replace("\"", "")); }
                    }
                }
                Err("Gagal memparsing UUID".to_string())
            }
            Err(e) => Err(e.to_string()),
        }
    }
    #[cfg(target_os = "windows")]
    {
        let output = std::process::Command::new("wmic").args(&["csproduct", "get", "uuid"]).output();
        match output {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout);
                let lines: Vec<&str> = text.lines().collect();
                if lines.len() >= 2 { return Ok(lines[1].trim().to_string()); }
                Err("Format HWID tidak valid".to_string())
            }
            Err(e) => Err(e.to_string()),
        }
    }
}

#[tauri::command]
async fn process_video_clip(
    input_path: String, 
    output_path: String, 
    start_time: String, 
    end_time: String, 
    app: tauri::AppHandle
) -> Result<String, String> {
    
    // 1. Tentukan lokasi simpan biner (Di folder config aplikasi)
    let app_dir = std::env::temp_dir().join("tamtek-clipper-bin");
    fs::create_dir_all(&app_dir).ok();
    
    let is_windows = cfg!(target_os = "windows");
    let bin_name = if is_windows { "ffmpeg.exe" } else { "ffmpeg" };
    let ffmpeg_path = app_dir.join(bin_name);

    // 2. Download jika belum ada
    if !ffmpeg_path.exists() {
        let url = format!("https://tamtek.id/clipper/{}", bin_name);
        let status = Command::new("curl")
            .args(&["-L", &url, "-o", ffmpeg_path.to_str().unwrap()])
            .status()
            .map_err(|e| e.to_string())?;
            
        if !status.success() { return Err("Gagal download ffmpeg".into()); }
        
        // Kasih izin execute di Mac/Linux
        if !is_windows {
            Command::new("chmod").args(&["+x", ffmpeg_path.to_str().unwrap()]).status().ok();
        }
    }

    // 3. Eksekusi
    let output = Command::new(ffmpeg_path)
        .args(&[
            "-y", "-i", &input_path,
            "-ss", &start_time, "-to", &end_time,
            "-vf", "crop=ih*(9/16):ih",
            "-c:v", "libx264", "-preset", "fast", &output_path
        ])
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() { Ok("Sukses".into()) } 
    else { Err(String::from_utf8_lossy(&output.stderr).to_string()) }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        // PASTI HARUS ADA KEDUANYA DI SINI:
        .invoke_handler(tauri::generate_handler![get_hardware_id, process_video_clip])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}