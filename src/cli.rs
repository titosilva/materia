//! Linha de comando compartilhada pelos filmes.

use crate::filme::{Estilo, Filme, Projetor};
use crate::tela::{Cor, Tela};
use std::path::Path;

const USO: &str = "uso:
  video [saida.mp4]             renderiza o filme
  quadro <segundos> [saida.png] um instante
  prancha [saida.png]           folha de contato do filme inteiro
  som [saida.wav]               só o som, para acertar sem esperar a imagem
opções: --estilo <nome>  --escala <n>  (1 = tamanho final; 0.5 para prévia)";

/// `estilos[0]` é o padrão.
pub fn executar(filme: &Filme, estilos: &[(&str, &dyn Estilo)]) {
    if let Err(e) = rodar(filme, estilos, std::env::args().skip(1).collect()) {
        eprintln!("erro: {e}");
        std::process::exit(1);
    }
}

fn rodar(filme: &Filme, estilos: &[(&str, &dyn Estilo)], args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    let (mut pos, mut nome, mut escala) = (vec![], estilos[0].0.to_string(), 1.0_f32);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--estilo" => nome = it.next().ok_or(USO)?,
            "--escala" => escala = it.next().ok_or(USO)?.parse()?,
            _ if a.starts_with("--") => return Err(USO.into()),
            _ => pos.push(a),
        }
    }
    if !(0.05..=4.0).contains(&escala) {
        return Err("--escala deve ficar entre 0.05 e 4".into());
    }
    let estilo = estilos.iter().find(|e| e.0 == nome).map(|e| e.1).ok_or_else(|| {
        format!("estilo '{nome}' não existe; há: {}", estilos.iter().map(|e| e.0).collect::<Vec<_>>().join(", "))
    })?;
    let proj = |escala| Projetor::novo(filme, estilo, escala);
    let arg = |i: usize, padrao: &str| pos.get(i).cloned().unwrap_or(padrao.into());
    let saida = match pos.first().map(String::as_str) {
        Some("video") => {
            let s = arg(1, &format!("saida/{nome}.mp4"));
            proj(escala).gravar(Path::new(&s))?;
            s
        }
        Some("quadro") => {
            let t: f32 = pos.get(1).ok_or(USO)?.parse()?;
            let s = arg(2, "saida/quadro.png");
            let p = proj(escala);
            p.desenhar(&p.quadro_em(t)).salvar_png(Path::new(&s))?;
            s
        }
        Some("prancha") => {
            let s = arg(1, "saida/prancha.png");
            prancha(&proj(escala * 0.25))?.salvar_png(Path::new(&s))?;
            s
        }
        Some("som") => {
            let s = arg(1, &format!("saida/{nome}.wav"));
            let som = proj(escala).som().ok_or_else(|| format!("o estilo '{nome}' é mudo"))?;
            if let Some(d) = Path::new(&s).parent() {
                std::fs::create_dir_all(d)?;
            }
            som.salvar_wav(Path::new(&s))?;
            s
        }
        _ => return Err(USO.into()),
    };
    println!("{saida}");
    Ok(())
}

/// Um quadro por segundo, em fileiras de 8.
fn prancha(p: &Projetor) -> Result<Tela, Box<dyn std::error::Error>> {
    let n = p.duracao().ceil() as usize;
    let telas: Vec<Tela> = (0..n).map(|i| p.desenhar(&p.quadro_em(i as f32 + 0.5))).collect();
    let (w, h, vao) = (telas[0].w, telas[0].h, 8);
    let cols = n.min(8);
    let mut out = Tela::nova(cols * (w + vao) + vao, n.div_ceil(8) * (h + vao) + vao, 1.0);
    out.px.fill(Cor::hex(0x202020));
    for (i, t) in telas.iter().enumerate() {
        let (x, y) = (vao + i % 8 * (w + vao), vao + i / 8 * (h + vao));
        for l in 0..h {
            let d = (y + l) * out.w + x;
            out.px[d..d + w].copy_from_slice(&t.px[l * w..(l + 1) * w]);
        }
    }
    Ok(out)
}
