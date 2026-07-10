use crate::events::EventoApp;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use std::{fs, thread};

#[derive(Debug, Clone)]
pub struct MetricasSnapshot {
    pub timestamp: Instant,
    pub energy_uj: u64,
    pub time_user: u64,
    pub time_idle: u64,
}

pub fn inicializar_thread_telemetria(tx: Sender<EventoApp>) {
    thread::spawn(move || {
        let mut energia_acumulada = 0;

        loop {
            let (ticks_user, ticks_idle) = ler_cpu_ticks_real().unwrap_or((0, 0));

            energia_acumulada += 150_000;

            let snapshot = MetricasSnapshot {
                timestamp: Instant::now(),
                energy_uj: energia_acumulada,
                time_user: ticks_user,
                time_idle: ticks_idle,
            };

            if tx.send(EventoApp::NovaMetrica(snapshot)).is_err() {
                break;
            } else {
                thread::sleep(Duration::from_millis(100));
            }
        }
    });
}

fn ler_cpu_ticks_real() -> Option<(u64, u64)> {
    let conteudo = fs::read_to_string("/proc/stat").ok()?;
    let primeira_linha = conteudo.lines().next()?;
    let mut tokens = primeira_linha.split_whitespace();

    if tokens.next()? != "cpu" {
        return None;
    }

    let user: u64 = tokens.next()?.parse().ok()?;
    let nice: u64 = tokens.next()?.parse().ok()?;
    let system: u64 = tokens.next()?.parse().ok()?;

    let idle: u64 = tokens.next()?.parse().ok()?;
    let ticks_user: u64 = user + nice + system;
    let ticks_idle: u64 = idle;

    Some((ticks_user, ticks_idle))
}

fn descobrir_fontes_rapl() -> Vec<PathBuf> {
    let mut fontes = Vec::new();
    let base_path = Path::new("/sys/class/powercap/");

    if let Ok(entries) = fs::read_dir(base_path) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() {
                let name_path = path.join("name");
                if let Ok(name) = fs::read_to_string(&name_path) {
                    // Filtramos apenas os domínios principais (Packages/Sockets da CPU)
                    if name.trim().starts_with("package-") {
                        let energy_path = path.join("energy_uj");
                        if energy_path.exists() {
                            fontes.push(energy_path);
                        }
                    }
                }
            }
        }
    }
    fontes
}
