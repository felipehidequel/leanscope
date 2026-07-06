use crate::app::AppState;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
};

pub fn desenhar_interface_com_layout(frame: &mut Frame, estado: &AppState) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(80), Constraint::Percentage(20)])
        .split(area);

    // chunks[0] representa o retângulo de cima
    // chunks[1] representa o retângulo de baixo

    let bloco_cima = Block::default()
        .title("Métricas Globais")
        .borders(Borders::ALL);

    let uso_cpu_atual = estado.calcular_uso_cpu_recente();
    let texto_paragrafo_cima = format!(
        " Monitoramento de Recursos Ativo\n\n\
      Uso de CPU Atual: {:.2}%\n\
      Total de Amostras: {} pontos",
        uso_cpu_atual,
        estado.historico_metricas.len()
    );

    let paragrafo_cima = Paragraph::new(texto_paragrafo_cima).block(bloco_cima);
    frame.render_widget(paragrafo_cima, chunks[0]);

    let bloco_baixo = Block::default()
        .title("Sumário e Comandos")
        .borders(Borders::ALL);
    let texto_paragrafo_baixo = format!("TExto em baixo");
    let paragrafo_baixo = Paragraph::new(texto_paragrafo_baixo).block(bloco_baixo);
    frame.render_widget(paragrafo_baixo, chunks[1]);
}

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
