use crossterm::event::KeyEvent;
use crate::telemetry::MetricasSnapshot;

#[derive(Debug)]
pub enum EventoApp {
    NovaMetrica(MetricasSnapshot),
    InputUsuario(KeyEvent),
}