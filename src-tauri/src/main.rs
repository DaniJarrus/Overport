#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backend;
mod favorites;

use std::process::Command;
#[cfg(target_os = "macos")]
use std::process::Stdio;
#[cfg(target_os = "macos")]
use std::io::Write;
use tauri::State;

// Aquí guardaremos la contraseña mientras la app esté abierta (solo útil en macOS)
struct AppState {
    password: String,
}

// ==========================================
// SECCIÓN MACOS
// ==========================================
#[cfg(target_os = "macos")]
fn get_mac_password(prompt: &str) -> Option<String> {
    let script = format!(
        r#"
        tell application "System Events"
            activate
            set dialogResult to display dialog "{}" default answer "" with title "Port Master" with hidden answer
            return text returned of dialogResult
        end tell
        "#,
        prompt
    );

    let output = Command::new("osascript").arg("-e").arg(script).output().ok()?;
    if !output.status.success() { return None; } 
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(target_os = "macos")]
fn check_password(pass: &str) -> bool {
    let mut child = Command::new("sudo")
        .args(["-k", "-S", "true"]) 
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(format!("{}\n", pass).as_bytes());
    }
    let output = child.wait_with_output().unwrap();
    output.status.success()
}

#[cfg(target_os = "macos")]
fn authenticate() -> String {
    let mut msg = "Para tener acceso a todos los puertos, introduce tu contraseña del Mac:";
    loop {
        let pass = match get_mac_password(msg) {
            Some(p) => p,
            None => std::process::exit(0), 
        };
        
        if check_password(&pass) {
            return pass;
        }
        msg = "❌ Contraseña incorrecta. Inténtalo de nuevo:";
    }
}

// ==========================================
// SECCIÓN WINDOWS
// ==========================================
#[cfg(target_os = "windows")]
fn authenticate() -> String {
    // En Windows la app debe lanzarse como administrador (UAC).
    // No necesitamos pedir contraseña manualmente.
    String::new()
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn authenticate() -> String {
    String::new()
}

// --- COMANDOS TAURI ---

#[tauri::command]
fn get_ports(state: State<AppState>) -> Vec<backend::PortProcess> {
    let mut ports = backend::get_listening_ports(&state.password);
    let favs = favorites::Favorites::load();
    for port in ports.iter_mut() {
        if favs.ports.contains(&port.port) { port.is_favorite = true; }
    }
    ports.sort_by(|a, b| b.is_favorite.cmp(&a.is_favorite).then(a.port.cmp(&b.port)));
    ports
}

#[tauri::command]
fn toggle_favorite(port: u16) {
    let mut favs = favorites::Favorites::load();
    favs.toggle(port);
}

// Lógica de Kill Process para macOS
#[cfg(target_os = "macos")]
#[tauri::command]
fn kill_process(pid: String, state: State<AppState>) -> Result<String, String> {
    let mut child = Command::new("sudo")
        .args(["-S", "kill", "-9", &pid])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(format!("{}\n", state.password).as_bytes());
    }

    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if output.status.success() { Ok(format!("Proceso {} eliminado", pid)) } 
    else { Err(String::from_utf8_lossy(&output.stderr).to_string()) }
}

// Lógica de Kill Process para Windows
#[cfg(target_os = "windows")]
#[tauri::command]
fn kill_process(pid: String, _state: State<AppState>) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    
    // taskkill /F (force) /PID <pid>
    let output = Command::new("taskkill")
        .args(["/F", "/PID", &pid])
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() { 
        Ok(format!("Proceso {} eliminado", pid)) 
    } else { 
        Err(String::from_utf8_lossy(&output.stderr).to_string()) 
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[tauri::command]
fn kill_process(_pid: String, _state: State<AppState>) -> Result<String, String> {
    Err("Sistema operativo no soportado".to_string())
}

fn main() {
    let valid_password = authenticate();

    tauri::Builder::default()
        .manage(AppState { password: valid_password })
        .invoke_handler(tauri::generate_handler![get_ports, toggle_favorite, kill_process])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}