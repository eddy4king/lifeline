use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};
use tauri::Manager;

const BACKEND_URL: &str = "http://localhost:8080";

/// Client-side use of the shared model (PRD §15 #13): the Tauri app and the
/// actix backend agree on these enumerations because both depend on
/// `lifeline-types`. A native UI would populate dropdowns from these.
#[tauri::command]
fn lifeline_blood_types() -> Vec<String> {
    lifeline_types::blood_type::BloodType::all()
        .iter()
        .map(|b| b.to_string())
        .collect()
}

#[tauri::command]
fn lifeline_verification_tiers() -> Vec<String> {
    use lifeline_types::models::VerificationTier::*;
    [Unverified, PhoneVerified, LabVerified, Endorsed]
        .iter()
        .map(|t| t.to_string())
        .collect()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            lifeline_blood_types,
            lifeline_verification_tiers
        ])
        .setup(|app| {
            // In a bundled (release) app the actix-web backend is shipped as a sidecar
            // binary (see `bundle.externalBin` in tauri.conf.json) and started here.
            // In `tauri dev` the backend is already running via `beforeDevCommand`
            // (cargo run) and the window loads `devUrl`.
            let sidecar = sidecar_path(app);
            #[cfg(not(debug_assertions))]
            {
                if let Some(path) = sidecar {
                    spawn_sidecar(&path);
                } else {
                    eprintln!("[lifeline] backend sidecar binary not found");
                }
            }
            #[cfg(debug_assertions)]
            let _ = sidecar;

            // Wait for the backend to be listening so the first window load never
            // races the server. Bounded so we never hang app startup.
            wait_for_backend();

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running LifeLine")
}

/// Spawn the bundled backend binary as a child process.
#[cfg_attr(debug_assertions, allow(dead_code))]
fn spawn_sidecar(path: &PathBuf) {
    match Command::new(path).spawn() {
        Ok(_) => println!("[lifeline] backend sidecar started: {}", path.display()),
        Err(e) => eprintln!("[lifeline] backend sidecar failed to spawn: {}", e),
    }
}

/// Resolve the bundled backend sidecar path: <resource_dir>/bin/lifeline-<triple>.
fn sidecar_path(app: &tauri::App) -> Option<PathBuf> {
    let resource = app.path().resource_dir().ok()?;
    let triple = format!(
        "lifeline-{}-apple-darwin",
        std::env::consts::ARCH
    );
    let candidate = resource.join("bin").join(&triple);
    if candidate.exists() {
        Some(candidate)
    } else {
        // Fallback: any file under bin/ starting with "lifeline-".
        let bin_dir = resource.join("bin");
        std::fs::read_dir(&bin_dir)
            .ok()?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .find(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().starts_with("lifeline-"))
                    .unwrap_or(false)
            })
    }
}

/// Block until the actix backend accepts a TCP connection on 127.0.0.1:8080, or 30s pass.
fn wait_for_backend() {
    let deadline = Instant::now() + Duration::from_secs(30);
    let addr = "127.0.0.1:8080"
        .to_socket_addrs()
        .ok()
        .and_then(|mut a| a.next())
        .expect("invalid backend address");
    loop {
        if TcpStream::connect_timeout(&addr, Duration::from_millis(300)).is_ok() {
            println!("[lifeline] backend reachable at {}", BACKEND_URL);
            return;
        }
        if Instant::now() > deadline {
            eprintln!("[lifeline] backend did not start within 30s");
            return;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}
