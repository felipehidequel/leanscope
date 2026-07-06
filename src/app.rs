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

    pub fn calcular_uso_cpu_recente(&self) -> f64 {
        let len = self.historico_metricas.len();
        if len < 2 {
            return 0.0;
        }

        let atual = &self.historico_metricas[len - 1];
        let anterior = &self.historico_metricas[len - 2];

        let delta_user = atual.time_user - anterior.time_user;
        let delta_idle = atual.time_idle - anterior.time_idle;

        let total_delta = delta_user + delta_idle;
        if total_delta == 0 {
            return 0.0;
        }

        let uso_cpu: f64 = (delta_user as f64 / total_delta as f64) * 100.0;

        uso_cpu
    }
}
