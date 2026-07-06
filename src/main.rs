use crossterm::event::{self, Event};
use std::sync::mpsc::channel;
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
