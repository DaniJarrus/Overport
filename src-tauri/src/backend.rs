use serde::Serialize;
use std::process::{Command, Stdio};
use std::io::Write;

#[derive(Debug, Clone, Serialize)]
pub struct PortProcess {
    pub port: u16,
    pub pid: String,
    pub name: String,
    pub is_favorite: bool,
}

// Ahora recibimos la contraseña que guardaremos en memoria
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