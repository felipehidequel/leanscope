use crate::events::EventoApp;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct MetricasSnapshot {
    pub timestamp: Instant,
    pub energy_uj: u64,
    pub time_user: u64,
    pub time_idle: u64,
}

pub fn inicializar_thread_telemetria(tx: Sender<EventoApp>) {
    thread::spawn(move || {
        let mut ticks_user = 1000;
        let mut ticks_idle = 5000;
        let mut energia_acumulada: u64 = 0;

        loop {
            ticks_user += 45;
            ticks_idle += 55;
            energia_acumulada += 150_000;

            let snapshot = MetricasSnapshot {
                timestamp: Instant::now(),
                energy_uj: energia_acumulada,
                time_user: ticks_user,
                time_idle: ticks_idle,
            };

            if tx.send(EventoApp::NovaMetrica(snapshot)).is_err() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
    });
}
