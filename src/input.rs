use std::sync::mpsc::Sender;
use std::thread;
use crossterm::event::{self, Event};
use crate::events::EventoApp;

pub fn inicializar_thread_input(tx: Sender<EventoApp>) {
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