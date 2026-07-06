use crate::telemetry::MetricasSnapshot;
use crossterm::event::KeyEvent;

#[derive(Debug)]
pub enum EventoApp {
    NovaMetrica(MetricasSnapshot),
    InputUsuario(KeyEvent),
}
