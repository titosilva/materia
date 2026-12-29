//! Um barco passa do mar ao rio, em recorte de papel.
//!
//! As cenas dizem o que existe; `Papel` decide que aparecer é uma folha pousando sobre as outras.
//! Compare com `--estilo rascunho`: são as mesmas cenas.

use materia::ruido::{fractal, Textura};
use materia::som::nota;
use materia::tempo::{entre, mola, suave};
use materia::{v, Cena, Cor, Estilo, Filme, Folha, Forma, Marca, Mascara, Quadro, Roteiro, Som, Tela, Tom, V};

const L: f32 = 1280.;
const A: f32 = 720.;

/// Faixa que ocupa a largura toda, com o topo em `alto(x)`.
fn faixa(alto: impl Fn(f32) -> f32) -> Forma {
    let mut pts: Vec<V> = (-2..=66).map(|i| i as f32 * 20.).map(|x| v(x, alto(x))).collect();
    pts.extend([v(L + 40., A + 60.), v(-40., A + 60.)]);
    Forma::poligono(&pts)
}

/// `p` é a linha d'água, no meio do casco.
fn barco(f: &mut Folha, p: V, balanco: f32, entrada: [f32; 3]) {
    let em = |g: Forma| g.girar(v(0., 0.), balanco).mover(p);
    f.marcar(em(Forma::ret(-5., -250., 10., 230.)), Tom::Forte, entrada[0]);
    f.marcar(em(Forma::poligono(&[v(14., -245.), v(130., -50.), v(14., -50.)])), Tom::Vazado, entrada[1]);
    f.marcar(em(Forma::poligono(&[v(-14., -215.), v(-14., -50.), v(-95., -50.)])), Tom::Acento, entrada[2]);
    f.marcar(em(Forma::poligono(&[v(-135., -34.), v(145., -34.), v(100., 40.), v(-95., 40.)])), Tom::Forte, entrada[0]);
}

fn mar(f: &mut Folha, t: f32) {
    for quando in [0.5, 0.8, 1., 1.2, 1.4, 1.7, 1.9] {
        f.tocar("folha", quando, 0.7);
    }
    let sobe = suave(entre(t, 0.2, 2.2));
    f.marcar(Forma::circulo(v(930., 520. - 260. * sobe), 105.), Tom::Acento, entre(t, 0.1, 0.5));
    let onda = |y: f32, passo: f32, vai: f32| faixa(move |x| y + 20. * ((x + vai * t) / passo).sin());
    f.marcar(onda(430., 75., 30.), Tom::Tinta(0), entre(t, 0.3, 0.8));
    let x = 260. + 110. * t;
    let bordo = 0.06 * (t * 2.2).sin();
    barco(f, v(x, 500. + 8. * (t * 2.2).cos()), bordo, [entre(t, 0.9, 1.4), entre(t, 1.2, 1.7), entre(t, 1.4, 1.9)]);
    f.marcar(onda(520., 95., -55.), Tom::Tinta(1), entre(t, 0.5, 1.));
    f.marcar(onda(620., 120., 80.), Tom::Tinta(2), entre(t, 0.7, 1.2));
}

fn rio(f: &mut Folha, t: f32) {
    for quando in [1.1, 1.3, 1.4, 1.6] {
        f.tocar("folha", quando, 0.7);
    }
    let monte = |x0: f32, y0: f32, k: f32| faixa(move |x| y0 + k * (x - x0).abs());
    f.marcar(Forma::circulo(v(330., 210.), 80.), Tom::Vazado, entre(t, 0.8, 1.3));
    f.marcar(monte(860., 170., 0.55), Tom::Tinta(0), entre(t, 0.9, 1.4));
    f.marcar(monte(360., 330., 0.4), Tom::Tinta(1), entre(t, 1.1, 1.6));
    for i in 0..7 {
        let (x, k) = (700. + i as f32 * 85., 0.8 + 0.3 * ((i * 5) % 3) as f32 / 2.);
        f.tocar("pinheiro", 1.55 + i as f32 * 0.12, 1.3 - k);
        let cresce = k * mola(t - 1.5 - i as f32 * 0.12, 1.6, 0.5).max(0.001);
        let pinheiro = Forma::poligono(&[v(0., -190.), v(52., 0.), v(-52., 0.)]);
        f.marcar(pinheiro.escalar(cresce).mover(v(x, 625.)), Tom::Tinta(2), entre(t, 1.4 + i as f32 * 0.12, 1.7 + i as f32 * 0.12));
    }
    barco(f, v(140. + 90. * t, 600.), 0.03 * (t * 2.).sin(), [entre(t, 0.8, 1.2); 3]);
    f.marcar(faixa(|x| 610. + 8. * ((x - 60. * t) / 60.).sin()), Tom::Tinta(3), entre(t, 0.7, 1.1));
}

struct Papel {
    fibra: Textura,
}

impl Papel {
    fn novo() -> Self {
        Self { fibra: Textura::nova(512, |x, y| fractal(x / 3., y / 9., 3, 7)) }
    }
    fn grao(&self, x: i32, y: i32) -> f32 {
        0.86 + 0.28 * self.fibra.ler(x, y)
    }
}

impl Estilo for Papel {
    /// Animação feita à mão, folha por folha.
    fn cadencia(&self) -> f32 {
        12.
    }
    fn suporte(&self, _: &Quadro, tela: &mut Tela) {
        let cor = Cor::hex(0xf6d9ae);
        tela.cada(|x, y, px| *px = cor.vezes(self.grao(x, y)));
    }
    fn marca(&self, _: &Quadro, m: &Marca, tela: &mut Tela) {
        let cor = Cor::hex(match m.tom {
            Tom::Forte => 0x4a2338,
            Tom::Apoio => 0xc98f6b,
            Tom::Acento => 0xe4572e,
            Tom::Vazado => 0xfff6e6,
            Tom::Tinta(n) => [0x7fb7b2, 0x3f8c91, 0x1f5f6b, 0x123f4d][n as usize % 4],
        });
        // Quanto falta pousar: a folha desce, e a sombra se aproxima dela.
        let alto = 1. - suave(m.entrada);
        let e = tela.escala;
        let folha = m.forma.clone().mover(v(0., -46. * alto)).escalar(e);
        let raio = ((5. + 16. * alto) * e).max(1.);
        let sombra = folha.clone().mover(v(5. + 14. * alto, 8. + 60. * alto) * e);
        let mask = Mascara::de(&sombra, tela.w, tela.h, raio as i32 * 2 + 2).borrar(raio as usize);
        tela.aplicar(&mask, |_, _, c, _, px| *px = px.vezes(1. - c * 0.5 * (1. - 0.6 * alto)));
        let mask = Mascara::de(&folha, tela.w, tela.h, 0);
        // Cada folha usa um pedaço diferente da fibra.
        let d = m.id as i32 * 97;
        tela.aplicar(&mask, |x, y, c, _, px| *px = px.misturar(cor.vezes(self.grao(x + d, y - d)), c * m.entrada.min(0.2) * 5.));
    }
    fn duracao_passagem(&self) -> f32 {
        0.7
    }
    /// A cena antiga é puxada para o lado, como a folha de cima de um bloco.
    fn passagem(&self, p: f32, _: &Quadro, antes: &Tela, tela: &mut Tela) {
        let (w, sai) = (tela.w as i32, (suave(p) * (tela.w as f32 + 60. * tela.escala)) as i32);
        let largura = 40. * tela.escala;
        tela.cada(|x, y, px| {
            if x + sai < w {
                *px = antes.ler(x + sai, y);
            } else {
                let d = (x + sai - w) as f32 / largura;
                *px = px.vezes(1. - 0.45 * (1. - d).max(0.).powi(2));
            }
        });
    }
    /// Mar ao fundo, papel que pousa e uma corda para cada pinheiro.
    fn som(&self, r: &Roteiro) -> Option<Som> {
        let mut s = Som::silencio(r.duracao);
        let mar = Som::chiado(r.duracao, 1).graves(500.).graves(900.);
        s.somar(&mar.moldar(|t| (0.55 + 0.45 * (t * 1.6).sin()) * entre(t, 0., 0.6) * entre(r.duracao - t, 0., 1.)), 0., 0.5);
        let mut pinheiros = [62, 66, 69, 74, 71, 78, 81].into_iter();
        for (i, t) in r.toques.iter().enumerate() {
            match t.nome {
                "folha" => {
                    let folha = Som::chiado(0.12, i as u32 + 10).agudos(1500.).moldar(|t| entre(t, 0., 0.004) * (-t * 45.).exp());
                    s.somar(&folha, t.quando, 0.5 * t.forca);
                }
                "pinheiro" => {
                    let n = pinheiros.next().unwrap_or(74);
                    s.somar(&Som::corda(nota(n), 2., 0.5, 1.8, i as u32), t.quando, 0.5 * t.forca);
                }
                _ => {}
            }
        }
        for virada in &r.inicios[1..] {
            let puxa = Som::chiado(0.7, 99).agudos(700.).graves(4000.).moldar(|t| (std::f32::consts::PI * t / 0.7).sin().powi(2));
            s.somar(&puxa, *virada, 0.35);
        }
        Some(s.moldar(|_| 2.2))
    }
}

fn main() {
    let filme = Filme {
        largura: L as usize,
        altura: A as usize,
        fps: 24,
        cenas: vec![Cena { nome: "mar", duracao: 4., desenhar: mar }, Cena { nome: "rio", duracao: 4.5, desenhar: rio }],
    };
    materia::cli::executar(&filme, &[("papel", &Papel::novo()), ("rascunho", &materia::Rascunho)]);
}
