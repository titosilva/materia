//! Texto de arquivos TTF/OTF como forma vetorial (com kerning, ligaduras e acentos).

use crate::forma::{v, Contorno, Forma, V};
use rustybuzz::ttf_parser::{GlyphId, OutlineBuilder};
use std::path::Path;

pub struct Fonte {
    dados: Vec<u8>,
}

impl Fonte {
    pub fn abrir(caminho: impl AsRef<Path>) -> Result<Self, String> {
        let c = caminho.as_ref();
        Self::de_bytes(std::fs::read(c).map_err(|e| format!("{}: {e}", c.display()))?)
    }

    pub fn de_bytes(dados: Vec<u8>) -> Result<Self, String> {
        rustybuzz::Face::from_slice(&dados, 0).ok_or("arquivo de fonte inválido")?;
        Ok(Self { dados })
    }

    /// Uma linha de texto com a linha de base em y=0, começando em x=0. Devolve também a largura.
    pub fn linha(&self, texto: &str, corpo: f32) -> (Forma, f32) {
        let face = rustybuzz::Face::from_slice(&self.dados, 0).expect("validada em de_bytes");
        let k = corpo / face.units_per_em() as f32;
        let mut buf = rustybuzz::UnicodeBuffer::new();
        buf.push_str(texto);
        let glifos = rustybuzz::shape(&face, &[], buf);
        let mut pena = Pena { k, org: v(0.0, 0.0), ult: v(0.0, 0.0), forma: Forma::nova() };
        for (i, p) in glifos.glyph_infos().iter().zip(glifos.glyph_positions()) {
            let org = pena.org;
            pena.org = org + v(p.x_offset as f32, -p.y_offset as f32) * k;
            face.outline_glyph(GlyphId(i.glyph_id as u16), &mut pena);
            pena.org = org + v(p.x_advance as f32 * k, 0.0);
        }
        (pena.forma, pena.org.x)
    }
}

struct Pena {
    k: f32,
    org: V,
    ult: V,
    forma: Forma,
}

impl Pena {
    fn p(&self, x: f32, y: f32) -> V {
        self.org + v(x, -y) * self.k
    }
    fn curva(&mut self, tam: f32, f: impl Fn(f32) -> V) {
        let n = (tam.sqrt() * 1.2).ceil().clamp(2.0, 64.0) as usize;
        for i in 1..=n {
            self.por(f(i as f32 / n as f32));
        }
    }
    fn por(&mut self, p: V) {
        self.ult = p;
        if let Some(c) = self.forma.contornos.last_mut() {
            c.pts.push(p);
        }
    }
}

impl OutlineBuilder for Pena {
    fn move_to(&mut self, x: f32, y: f32) {
        self.ult = self.p(x, y);
        self.forma.contornos.push(Contorno { pts: vec![self.ult], fechado: true });
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.por(self.p(x, y));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, b, c) = (self.ult, self.p(x1, y1), self.p(x, y));
        self.curva((b - a).norma() + (c - b).norma(), |t| {
            let u = 1.0 - t;
            a * (u * u) + b * (2.0 * u * t) + c * (t * t)
        });
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, c, d) = (self.ult, self.p(x1, y1), self.p(x2, y2), self.p(x, y));
        self.curva((b - a).norma() + (c - b).norma() + (d - c).norma(), |t| {
            let u = 1.0 - t;
            a * (u * u * u) + b * (3.0 * u * u * t) + c * (3.0 * u * t * t) + d * (t * t * t)
        });
    }
    fn close(&mut self) {}
}
