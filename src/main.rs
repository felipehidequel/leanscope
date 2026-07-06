mod app;
mod events;
mod input;
mod telemetry;

use std::sync::mpsc::channel;
use app::AppState;
use events::EventoApp;

fn main() {
    let (tx, rx) = channel::<EventoApp>();

    input::inicializar_thread_input(tx.clone());
    telemetry::inicializar_thread_telemetria(tx);

    let mut estado = AppState::new();

    println!("== LEANSCOPE EVENT LOOP INICIADO ==");
    println!("(Pressione 'q' para sair a qualquer momento)\n");

    while !estado.deve_sair {
        if let Ok(evento) = rx.recv() {
            match evento {
                EventoApp::NovaMetrica(snapshot) => {
                    estado.atualizar_metricas(snapshot);
                    println!(
                        "Métrica recebida! Histórico: {} pontos",
                        estado.historico_metricas.len()
                    );
                }
                EventoApp::InputUsuario(key_event) => {
                    if key_event.code == crossterm::event::KeyCode::Char('q') {
                        estado.deve_sair = true;
                    }
                }
            }
        }
    }

    println!("Encerrando o LEANSCOPE, até mais!");
}