use crossterm::event::{self, Event, KeyEvent};
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;
use std::{thread, time::Instant};

use crate::EventoApp::{InputUsuario, NovaMetrica};

#[derive(Debug, Clone)]
pub struct MetricasSnapshot {
    pub timestamp: Instant,
    pub energy_uj: u64,
    pub time_user: u64,
    pub time_idle: u64,
}

#[derive(Debug)]
pub enum EventoApp {
    NovaMetrica(MetricasSnapshot),
    InputUsuario(KeyEvent),
}

fn inicializar_thread_telemetria(tx: Sender<EventoApp>) {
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
            } else {
                thread::sleep(Duration::from_millis(100));
            }
        }
    });
}

fn inicializar_thread_input(tx: Sender<EventoApp>) {
    thread::spawn(move || {
        loop {
            if let Ok(Event::Key(key_event)) = event::read() {
                if tx.send(EventoApp::InputUsuario(key_event)).is_err() {
                    break;
                }
            }
        }
    });
}

pub struct AppState {
    pub historico_metricas: Vec<MetricasSnapshot>,
    pub deve_sair: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            historico_metricas: Vec::new(),
            deve_sair: false,
        }
    }

    pub fn atualizar_metricas(&mut self, snapshot: MetricasSnapshot) {
        self.historico_metricas.push(snapshot);
        if self.historico_metricas.len() > 100 {
            self.historico_metricas.remove(0);
        }
    }
}

fn main() {
    let (tx, rx) = channel::<EventoApp>();

    inicializar_thread_input(tx.clone());
    inicializar_thread_telemetria(tx);

    let mut estado = AppState::new();

    println!("== LEANSCOPE EVENT LOOP INICIADO ==");
    println!("(Pressione 'q' para sair a qualquer momento)\n");

    while !estado.deve_sair {
        if let Ok(evento) = rx.recv() {
            match evento {
                NovaMetrica(snapshot) => {
                    estado.atualizar_metricas(snapshot);
                    println!(
                        "Métrica recebida! Historico: {} pontos",
                        estado.historico_metricas.len()
                    );
                }
                InputUsuario(key_event) => {
                    if key_event.code == crossterm::event::KeyCode::Char('q') {
                        estado.deve_sair = true;
                    }
                }
            }
        }
    }

    println!("Encerrando o LEANSCOPE, até mais!");
}
