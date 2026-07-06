use crate::telemetry::MetricasSnapshot;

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
