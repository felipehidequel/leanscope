use ratatui::{
    Frame, 
    widgets::{Paragraph, Block, Borders}
};
use crate::app::AppState;

pub fn desenhar_interface(frame: &mut Frame, estado: &AppState) {
    let area = frame.area();

    let bloco = Block::default()
        .title(" LeanScope v0.1.0 - Monitor de Eficiência ")
        .borders(Borders::ALL);

    let texto = format!(
        "Métricas salvas no histórico: {} pontos. Pressione 'q' para sair.",
        estado.historico_metricas.len()
    );

    // Conecta o bloco com bordas ao texto do parágrafo
    let paragrafo = Paragraph::new(texto).block(bloco);

    frame.render_widget(paragrafo, area);
}