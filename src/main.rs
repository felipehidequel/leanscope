mod app;
mod events;
mod input;
mod telemetry;
mod view;

use app::AppState;
use events::EventoApp;
use std::sync::mpsc::channel;

use crossterm::{
    ExecutableCommand, event,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;

use crate::event::KeyCode;
use crate::view::{desenhar_interface, desenhar_interface_com_layout};
use crate::{input::inicializar_thread_input, telemetry::inicializar_thread_telemetria};

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    io::stdout().execute(EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let (tx, rx) = channel::<EventoApp>();
    inicializar_thread_input(tx.clone());
    inicializar_thread_telemetria(tx);

    let mut estado = AppState::new();

    while !estado.deve_sair {
        terminal.draw(|frame| {
            desenhar_interface_com_layout(frame, &estado);
        })?;

        if let Ok(evento) = rx.recv() {
            match evento {
                EventoApp::InputUsuario(key_event) => {
                    if key_event.code == KeyCode::Char('q') {
                        estado.deve_sair = true;
                    }
                }
                EventoApp::NovaMetrica(snapshot) => {
                    estado.atualizar_metricas(snapshot);
                }
            }
        }
    }

    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}
