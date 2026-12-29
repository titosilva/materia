//! Tela em luz linear, com mistura subtrativa (tinta) e aditiva/opaca (luz, guache).

use crate::mascara::Mascara;
use crate::ruido::acaso;
use std::path::Path;

/// Cor RGB em luz linear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cor(pub [f32; 3]);

impl Cor {
    /// De hexadecimal sRGB: `Cor::hex(0xff5500)`.
    pub fn hex(h: u32) -> Self {
        Self([16, 8, 0].map(|d| {
            let c = ((h >> d) & 255) as f32 / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        }))
    }
    pub fn vezes(self, k: f32) -> Self {
        Self(self.0.map(|c| c * k))
    }
    /// Mistura de luz.
    pub fn misturar(self, o: Cor, p: f32) -> Self {
        Self([0, 1, 2].map(|i| self.0[i] + (o.0[i] - self.0[i]) * p))
    }
    /// Mistura de pigmento: média das absorções. Amarelo com ciano dá verde.
    pub fn misturar_tinta(self, o: Cor, p: f32) -> Self {
        Self([0, 1, 2].map(|i| self.0[i].max(0.002).powf(1.0 - p) * o.0[i].max(0.002).powf(p)))
    }
}

#[derive(Clone)]
pub struct Tela {
    pub w: usize,
    pub h: usize,
    /// Pixels por unidade de desenho. As cenas sempre usam unidades de desenho.
    pub escala: f32,
    pub px: Vec<Cor>,
}

impl Tela {
    pub fn nova(w: usize, h: usize, escala: f32) -> Self {
        Self { w, h, escala, px: vec![Cor([0.0; 3]); w * h] }
    }

    /// Visita os pixels tocados pela máscara: `f(x, y, cobertura, índice na máscara, pixel)`.
    pub fn aplicar(&mut self, m: &Mascara, mut f: impl FnMut(i32, i32, f32, usize, &mut Cor)) {
        for j in 0..m.h {
            let y = m.y0 + j as i32;
            for i in 0..m.w {
                let k = j * m.w + i;
                if m.cob[k] > 0.0 {
                    let x = m.x0 + i as i32;
                    f(x, y, m.cob[k].min(1.0), k, &mut self.px[y as usize * self.w + x as usize]);
                }
            }
        }
    }

    /// Visita todos os pixels.
    pub fn cada(&mut self, mut f: impl FnMut(i32, i32, &mut Cor)) {
        let w = self.w;
        for (i, p) in self.px.iter_mut().enumerate() {
            f((i % w) as i32, (i / w) as i32, p);
        }
    }

    /// Lê com bordas repetidas.
    pub fn ler(&self, x: i32, y: i32) -> Cor {
        let x = x.clamp(0, self.w as i32 - 1) as usize;
        let y = y.clamp(0, self.h as i32 - 1) as usize;
        self.px[y * self.w + x]
    }

    /// Bytes sRGB; o pontilhamento de ±½ nível evita faixas em degradês.
    pub fn rgb8(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.px.len() * 3);
        for (i, p) in self.px.iter().enumerate() {
            let d = acaso(i as u32, 77) - 0.5;
            for c in p.0 {
                let c = c.clamp(0.0, 1.0);
                let s = if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
                out.push((s * 255.0 + 0.5 + d).clamp(0.0, 255.0) as u8);
            }
        }
        out
    }

    pub fn salvar_png(&self, caminho: &Path) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(d) = caminho.parent() {
            std::fs::create_dir_all(d)?;
        }
        let arq = std::io::BufWriter::new(std::fs::File::create(caminho)?);
        let mut e = png::Encoder::new(arq, self.w as u32, self.h as u32);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        e.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        e.write_header()?.write_image_data(&self.rgb8())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pigmento_amarelo_com_ciano_da_verde() {
        let c = Cor::hex(0xffee00).misturar_tinta(Cor::hex(0x00aaee), 0.5).0;
        assert!(c[1] > c[0] * 3.0 && c[1] > c[2] * 3.0, "{c:?}");
    }

    #[test]
    fn srgb_ida_e_volta() {
        let mut t = Tela::nova(1, 1, 1.0);
        t.px[0] = Cor::hex(0x3c80c8);
        let b = t.rgb8();
        for (a, e) in b.iter().zip([0x3c_i32, 0x80, 0xc8]) {
            assert!((*a as i32 - e).abs() <= 1);
        }
    }
}
