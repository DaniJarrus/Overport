use serde::Serialize;
use std::process::Command;
#[cfg(target_os = "macos")]
use std::process::Stdio;
#[cfg(target_os = "macos")]
use std::io::Write;

#[derive(Debug, Clone, Serialize)]
pub struct PortProcess {
    pub port: u16,
    pub pid: String,
    pub name: String,
    pub is_favorite: bool,
}

#[cfg(target_os = "macos")]
pub fn get_listening_ports(password: &str) -> Vec<PortProcess> {
    let mut active_ports = Vec::new();

    // Ejecutamos sudo pasándole la contraseña por debajo
    let mut child = Command::new("sudo")
        .args(["-S", "lsof", "-iTCP", "-sTCP:LISTEN", "-P", "-n"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("Fallo al iniciar sudo");

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(format!("{}\n", password).as_bytes());
    }

    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);

    for line in stdout.lines().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 9 {
            let name = parts[0].to_string();
            let pid = parts[1].to_string();
            let address_part = parts[parts.len() - 2]; 
            
            if let Some(port_str) = address_part.rsplit(':').next() {
                if let Ok(port_num) = port_str.parse::<u16>() {
                    if !active_ports.iter().any(|p: &PortProcess| p.port == port_num) {
                        active_ports.push(PortProcess { port: port_num, pid, name, is_favorite: false });
                    }
                }
            }
        }
    }
    active_ports.sort_by_key(|p| p.port);
    active_ports
}

#[cfg(target_os = "windows")]
pub fn get_listening_ports(_password: &str) -> Vec<PortProcess> {
    use sysinfo::System;
    use std::os::windows::process::CommandExt;

    let mut active_ports = Vec::new();
    let mut sys = System::new_all();
    sys.refresh_all();

    // netstat -ano lista las conexiones TCP y UDP junto a sus PIDs en Windows.
    let output = Command::new("netstat")
        .args(["-ano"])
        .creation_flags(0x08000000) // CREATE_NO_WINDOW: evita que parpadee la terminal
        .output()
        .expect("Fallo al ejecutar netstat");

    let stdout = String::from_utf8_lossy(&output.stdout);

    for line in stdout.lines() {
        // Ejemplo de linea: "  TCP    0.0.0.0:135            0.0.0.0:0              LISTENING       1144"
        let parts: Vec<&str> = line.split_whitespace().collect();
        
        if parts.len() >= 5 && parts[0] == "TCP" && parts[3] == "LISTENING" {
            let local_address = parts[1];
            let pid_str = parts[4];

            if let Some(port_str) = local_address.rsplit(':').next() {
                if let (Ok(port_num), Ok(pid)) = (port_str.parse::<u16>(), pid_str.parse::<u32>()) {
                    
                    if !active_ports.iter().any(|p: &PortProcess| p.port == port_num) {
                        
                        let pid_string = pid.to_string();
                        // Obtener nombre del proceso usando sysinfo
                        let mut name = "Desconocido".to_string();
                        if let Some(process) = sys.process(sysinfo::Pid::from_u32(pid)) {
                            name = process.name().to_string();
                        } else if pid == 0 {
                            name = "System Idle Process".to_string();
                        } else if pid == 4 {
                            name = "System".to_string();
                        }

                        active_ports.push(PortProcess { 
                            port: port_num, 
                            pid: pid_string, 
                            name, 
                            is_favorite: false 
                        });
                    }
                }
            }
        }
    }
    active_ports.sort_by_key(|p| p.port);
    active_ports
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn get_listening_ports(_password: &str) -> Vec<PortProcess> {
    // Fallback genérico para Linux si fuera necesario en el futuro
    Vec::new()
}