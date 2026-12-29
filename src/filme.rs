//! O contrato central: cenas emitem marcas; o estilo materializa.

use crate::forma::Forma;
use crate::som::Som;
use crate::tela::Tela;
use std::ffi::OsStr;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

/// Papel da marca na composição. Quem escolhe cor, textura e relevo é o estilo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tom {
    /// O que se lê primeiro: letras, contornos fortes.
    Forte,
    /// Massa de apoio.
    Apoio,
    /// O ponto que chama o olho.
    Acento,
    /// Ausência de matéria: revela o suporte.
    Vazado,
    /// Tinta de número fixo na paleta do estilo, para quando uma marca exige a cor exata.
    Tinta(u8),
}

#[derive(Clone, Debug)]
pub struct Marca {
    /// Posição na folha. Estável entre quadros se a cena sempre emite as mesmas marcas.
    pub id: u32,
    pub forma: Forma,
    pub tom: Tom,
    /// Quanto da marca já existe, 0..1. O estilo decide o que isso significa.
    pub entrada: f32,
}

/// Algo que soa. Quem escolhe o timbre é o estilo.
#[derive(Clone, Debug, PartialEq)]
pub struct Toque {
    /// O que aconteceu: "porta", "passo". O estilo reconhece pelo nome.
    pub nome: &'static str,
    /// Segundos: desde o início da cena na `Folha`, desde o início do filme no `Roteiro`.
    pub quando: f32,
    /// 0..1.
    pub forca: f32,
}

/// Onde a cena registra suas marcas, de baixo para cima, e o que soa.
#[derive(Default)]
pub struct Folha {
    pub marcas: Vec<Marca>,
    pub toques: Vec<Toque>,
}

/// O filme inteiro visto pelo som.
#[derive(Clone, Debug, PartialEq)]
pub struct Roteiro {
    pub duracao: f32,
    /// Instante em que cada cena começa; o primeiro é 0.
    pub inicios: Vec<f32>,
    pub toques: Vec<Toque>,
}

impl Folha {
    pub fn marcar(&mut self, forma: Forma, tom: Tom, entrada: f32) {
        let id = self.marcas.len() as u32;
        self.marcas.push(Marca { id, forma, tom, entrada: entrada.clamp(0.0, 1.0) });
    }

    /// Avisa que algo soa em `quando`, no tempo da cena. Chame sempre, em qualquer instante e fora de `if` que
    /// dependa do tempo: a engine lê os toques uma vez só, com a cena em 0.
    pub fn tocar(&mut self, nome: &'static str, quando: f32, forca: f32) {
        self.toques.push(Toque { nome, quando, forca: forca.clamp(0.0, 1.0) });
    }
}

pub struct Cena {
    pub nome: &'static str,
    pub duracao: f32,
    /// Recebe a folha e o tempo da cena em segundos. Deve ser função pura do tempo.
    pub desenhar: fn(&mut Folha, f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quadro {
    /// Tempo dentro da cena, já na cadência do estilo.
    pub t: f32,
    pub cena: usize,
    /// Número do desenho no filme; muda na cadência do estilo, não no fps.
    pub desenho: u32,
}

pub trait Estilo: Sync {
    /// Desenhos novos por segundo. Abaixo do fps, cada desenho é segurado.
    fn cadencia(&self) -> f32;
    /// O material sobre o qual tudo acontece.
    fn suporte(&self, q: &Quadro, tela: &mut Tela);
    /// Uma marca virando matéria.
    fn marca(&self, q: &Quadro, m: &Marca, tela: &mut Tela);
    /// O que age sobre a imagem pronta (luz, relevo, lente).
    fn acabamento(&self, _q: &Quadro, _tela: &mut Tela) {}
    /// Segundos da passagem entre cenas; 0 é corte seco.
    fn duracao_passagem(&self) -> f32 {
        0.0
    }
    /// Passagem com `p` em 0..1. `tela` chega com a cena nova pronta.
    fn passagem(&self, _p: f32, _q: &Quadro, _antes: &Tela, _tela: &mut Tela) {}
    /// O som do filme inteiro: toques e trilha. `None` é filme mudo.
    fn som(&self, _r: &Roteiro) -> Option<Som> {
        None
    }
}

pub struct Filme {
    pub largura: usize,
    pub altura: usize,
    pub fps: u32,
    pub cenas: Vec<Cena>,
}

/// Um filme com um estilo e uma escala, pronto para gerar quadros em qualquer ordem.
pub struct Projetor<'a> {
    filme: &'a Filme,
    estilo: &'a dyn Estilo,
    escala: f32,
    finais: Vec<OnceLock<Tela>>,
}

impl<'a> Projetor<'a> {
    pub fn novo(filme: &'a Filme, estilo: &'a dyn Estilo, escala: f32) -> Self {
        let finais = filme.cenas.iter().map(|_| OnceLock::new()).collect();
        Self { filme, estilo, escala, finais }
    }

    pub fn duracao(&self) -> f32 {
        self.filme.cenas.iter().map(|c| c.duracao).sum()
    }

    pub fn roteiro(&self) -> Roteiro {
        let (mut inicio, mut inicios, mut toques) = (0.0, vec![], vec![]);
        for c in &self.filme.cenas {
            let mut folha = Folha::default();
            (c.desenhar)(&mut folha, 0.0);
            toques.extend(folha.toques.into_iter().map(|t| Toque { quando: t.quando + inicio, ..t }));
            inicios.push(inicio);
            inicio += c.duracao;
        }
        Roteiro { duracao: inicio, inicios, toques }
    }

    /// O som do estilo, com a duração exata do filme e os picos contidos.
    pub fn som(&self) -> Option<Som> {
        let feito = self.estilo.som(&self.roteiro())?;
        let mut s = Som::silencio(self.duracao());
        s.somar(&feito, 0.0, 1.0);
        Some(s.limitar())
    }

    /// Dimensões em pixels, arredondadas para par (exigência do yuv420p).
    fn tamanho(&self) -> (usize, usize) {
        let f = |n: usize| ((n as f32 * self.escala / 2.0).round() as usize * 2).max(2);
        (f(self.filme.largura), f(self.filme.altura))
    }

    /// Localiza o desenho visível no instante `t` do filme.
    pub fn quadro_em(&self, t: f32) -> Quadro {
        let cad = self.estilo.cadencia();
        // A folga evita que o arredondamento de t atrase um desenho.
        let desenho = (t.max(0.0) * cad + 1e-3).floor();
        let mut resto = desenho / cad;
        let ult = self.filme.cenas.len() - 1;
        for (cena, c) in self.filme.cenas.iter().enumerate() {
            if resto < c.duracao - 1e-3 || cena == ult {
                return Quadro { t: resto.clamp(0.0, c.duracao), cena, desenho: desenho as u32 };
            }
            resto -= c.duracao;
        }
        unreachable!("filme sem cenas")
    }

    fn cena(&self, q: &Quadro) -> Tela {
        let (w, h) = self.tamanho();
        let mut tela = Tela::nova(w, h, self.escala);
        let mut folha = Folha::default();
        (self.filme.cenas[q.cena].desenhar)(&mut folha, q.t);
        self.estilo.suporte(q, &mut tela);
        for m in folha.marcas.iter().filter(|m| m.entrada > 0.0) {
            self.estilo.marca(q, m, &mut tela);
        }
        self.estilo.acabamento(q, &mut tela);
        tela
    }

    pub fn desenhar(&self, q: &Quadro) -> Tela {
        let mut tela = self.cena(q);
        let d = self.estilo.duracao_passagem();
        if q.cena > 0 && q.t < d {
            let ant = q.cena - 1;
            let antes = self.finais[ant].get_or_init(|| {
                // O último desenho que foi de fato visto na cena anterior.
                let inicio: f32 = self.filme.cenas[..q.cena].iter().map(|c| c.duracao).sum();
                let cad = self.estilo.cadencia();
                self.cena(&self.quadro_em(((inicio * cad - 1e-2).ceil() - 1.0) / cad))
            });
            self.estilo.passagem(q.t / d, q, antes, &mut tela);
        }
        tela
    }

    /// Renderiza tudo em paralelo e codifica em H.264 pelo `ffmpeg` do sistema.
    pub fn gravar(&self, saida: &Path) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(d) = saida.parent() {
            std::fs::create_dir_all(d)?;
        }
        let (w, h) = self.tamanho();
        let fps = self.filme.fps;
        // O ffmpeg já recebe a imagem pela entrada padrão, então o som vai por arquivo.
        let trilha = self.som().map(|s| (s, saida.with_extension("som.wav")));
        if let Some((s, arq)) = &trilha {
            s.salvar_wav(arq)?;
        }
        let r = self.codificar(saida, (w, h), fps, trilha.as_ref().map(|t| t.1.as_path()));
        if let Some((_, arq)) = &trilha {
            std::fs::remove_file(arq)?;
        }
        r
    }

    fn codificar(&self, saida: &Path, (w, h): (usize, usize), fps: u32, som: Option<&Path>) -> Result<(), Box<dyn std::error::Error>> {
        let mut ff = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24"])
            .args(["-s", &format!("{w}x{h}"), "-r", &fps.to_string(), "-i", "-"])
            .args(som.iter().flat_map(|s| [OsStr::new("-i"), s.as_os_str()]))
            .args(["-vf", "scale=out_color_matrix=bt709:out_range=tv", "-c:v", "libx264", "-crf", "19"])
            .args(["-preset", "medium", "-pix_fmt", "yuv420p", "-colorspace", "bt709"])
            .args(["-color_primaries", "bt709", "-color_trc", "bt709", "-movflags", "+faststart"])
            .args(som.iter().flat_map(|_| ["-c:a", "aac", "-b:a", "192k"]))
            .arg(saida)
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| format!("não consegui iniciar o ffmpeg: {e}"))?;
        let mut cano = ff.stdin.take().expect("stdin pedido acima");

        // Desenhos distintos e por quantos quadros cada um fica na tela.
        let total = (self.duracao() * fps as f32).round() as u32;
        let mut fila: Vec<(Quadro, u32)> = vec![];
        for i in 0..total {
            let q = self.quadro_em(i as f32 / fps as f32);
            match fila.last_mut() {
                Some((u, n)) if u.desenho == q.desenho => *n += 1,
                _ => fila.push((q, 1)),
            }
        }
        let nucleos = std::thread::available_parallelism().map_or(4, |n| n.get());
        let mut feitos = 0;
        for lote in fila.chunks(nucleos) {
            let prontos: Vec<Vec<u8>> = std::thread::scope(|s| {
                let hs: Vec<_> = lote.iter().map(|(q, _)| s.spawn(move || self.desenhar(q).rgb8())).collect();
                hs.into_iter().map(|h| h.join().expect("falha ao renderizar")).collect()
            });
            for (bytes, (_, n)) in prontos.iter().zip(lote) {
                for _ in 0..*n {
                    cano.write_all(bytes)?;
                }
            }
            feitos += lote.len();
            eprint!("\r{feitos}/{} desenhos", fila.len());
        }
        eprintln!();
        drop(cano);
        if !ff.wait()?.success() {
            return Err("o ffmpeg falhou".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{v, Rascunho};

    fn filme() -> Filme {
        fn cena(f: &mut Folha, t: f32) {
            f.marcar(Forma::circulo(v(50.0, 50.0), 20.0), Tom::Forte, t);
            f.tocar("tique", 0.5, 2.0);
        }
        Filme {
            largura: 100,
            altura: 100,
            fps: 24,
            cenas: vec![
                Cena { nome: "a", duracao: 1.0, desenhar: cena },
                Cena { nome: "b", duracao: 1.5, desenhar: cena },
            ],
        }
    }

    #[test]
    fn tempo_cai_na_cena_certa() {
        let (f, e) = (filme(), Rascunho);
        let p = Projetor::novo(&f, &e, 1.0);
        assert_eq!(p.quadro_em(0.0).cena, 0);
        assert_eq!(p.quadro_em(0.99).cena, 0);
        let q = p.quadro_em(1.0);
        assert_eq!((q.cena, q.t), (1, 0.0));
        assert_eq!(p.quadro_em(99.0).cena, 1);
    }

    #[test]
    fn toques_vao_para_o_tempo_do_filme() {
        let (f, e) = (filme(), Rascunho);
        let r = Projetor::novo(&f, &e, 1.0).roteiro();
        let tique = |quando| Toque { nome: "tique", quando, forca: 1.0 };
        assert_eq!(r, Roteiro { duracao: 2.5, inicios: vec![0.0, 1.0], toques: vec![tique(0.5), tique(1.5)] });
    }

    #[test]
    fn render_e_deterministico() {
        let (f, e) = (filme(), Rascunho);
        let q = Projetor::novo(&f, &e, 1.0).quadro_em(1.7);
        let a = Projetor::novo(&f, &e, 1.0).desenhar(&q).rgb8();
        assert_eq!(a, Projetor::novo(&f, &e, 1.0).desenhar(&q).rgb8());
    }
}
