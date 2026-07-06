use crossterm::event::{self, Event};
use std::sync::mpsc::channel;
use std::time::Duration;
use std::{thread, time::Instant};

#[derive(Debug, Clone)]
struct MetricasSnapshot {
    pub timestamp: Instant,
    pub energy_uj: f64,
    pub time_user: u64,
    pub time_idle: u64,
}

#[derive(Debug)]
pub enum EventoApp {
    NovaMetrica(MetricasSnapShot),
    InputUsuario(KeyEvent),
}

fn inicializar_thread_telemetria(tx: Sender<EventoApp>) {
    thread::spawn( move || {
        let mut ticks_user = 1000;
        let mut ticks_idle = 5000;
        let mut energia_acumulada = 0;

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
            } else {
                thread::sleep(Duration::from_millis(100));
            }
        }
    });
}

fn main() {
    let (tx, rx) = channel::<EventoApp>();

    thread::spawn(move || {
        loop {
            if let Ok(Event::Key(key_event)) = event::read() {
                if tx.send(EventoApp::InputUsuario(key_event)).is_err() {
                    break;
                }
            }
        }
    });

    println!("Hello, world!");
}
