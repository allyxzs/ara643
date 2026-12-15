//! Gráfico SVG determinístico gerado pelo próprio agente (demo).

use crate::nucleo;

pub fn grafico_svg() -> String {
    let livro = nucleo::livro_demo();
    let mut por_signatario: Vec<(&str, usize, &str)> = vec![
        ("Marina Duarte", 0, "#8e2f26"),
        ("Rui Almeida", 0, "#31572c"),
    ];
    for r in &livro {
        if let Some(p) = por_signatario.iter_mut().find(|p| p.0 == r.signatario) {
            p.1 += 1;
        }
    }
    let linhas: Vec<(&str, usize, &str)> = por_signatario
        .into_iter()
        .chain([
            ("verificadas", livro.len(), "#31572c"),
            ("adulteração detectada", 1, "#b03a2e"),
        ])
        .collect();
    let maior = linhas.iter().map(|l| l.1).max().unwrap_or(1).max(1);
    let mut barras = String::new();
    let mut y = 108;
    for (nome, valor, cor) in &linhas {
        let largura = 380 * valor / maior;
        barras.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-size=\"15\" fill=\"#33261a\">{nome}</text>\n\
             <rect x=\"250\" y=\"{y}\" width=\"{largura}\" height=\"22\" rx=\"4\" fill=\"{cor}\"/>\n\
             <text x=\"{}\" y=\"{}\" font-size=\"15\" fill=\"#33261a\">{valor}</text>\n",
            y + 16,
            262 + largura,
            y + 16
        ));
        y += 38;
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"400\" \
         viewBox=\"0 0 720 400\" font-family=\"Georgia, serif\">\n\
         <rect width=\"720\" height=\"400\" fill=\"#f6ecd7\"/>\n\
         <text x=\"40\" y=\"46\" font-size=\"24\" fill=\"#33261a\">ARA 643 — Assinatura Digital</text>\n\
         <text x=\"40\" y=\"74\" font-size=\"15\" fill=\"#7a6750\">demo local: {} assinaturas no livro · \
         cadeia de hashes válida · não é ICP-Brasil</text>\n\
         {barras}\
         <circle cx=\"612\" cy=\"326\" r=\"34\" fill=\"#a93226\"/>\n\
         <circle cx=\"612\" cy=\"326\" r=\"25\" fill=\"none\" stroke=\"#7b241c\" stroke-width=\"3\"/>\n\
         <text x=\"612\" y=\"335\" font-size=\"22\" fill=\"#f6ecd7\" text-anchor=\"middle\">★</text>\n\
         </svg>\n",
        livro.len()
    )
}
