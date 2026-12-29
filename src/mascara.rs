//! Rasterizador: forma vetorial -> cobertura 0..1 por pixel, com antialiasing.

use crate::forma::Forma;

#[derive(Clone, Debug)]
pub struct Mascara {
    pub x0: i32,
    pub y0: i32,
    pub w: usize,
    pub h: usize,
    pub cob: Vec<f32>,
}

/// Sublinhas por pixel. Na horizontal a cobertura é exata.
const SUB: usize = 5;

impl Mascara {
    /// Rasteriza (regra nonzero) dentro de uma tela `larg` x `alt`, com `folga` pixels
    /// extras em volta para efeitos que vazam da borda.
    pub fn de(forma: &Forma, larg: usize, alt: usize, folga: i32) -> Self {
        let vazia = Self { x0: 0, y0: 0, w: 0, h: 0, cob: vec![] };
        let Some((a, b)) = forma.limites() else { return vazia };
        let x0 = (a.x.floor() as i32 - folga).max(0);
        let y0 = (a.y.floor() as i32 - folga).max(0);
        let x1 = (b.x.ceil() as i32 + folga).min(larg as i32);
        let y1 = (b.y.ceil() as i32 + folga).min(alt as i32);
        if x1 <= x0 || y1 <= y0 {
            return vazia;
        }
        let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
        let mut cruz: Vec<Vec<(f32, i32)>> = vec![vec![]; h * SUB];
        let s = SUB as f32;
        for c in &forma.contornos {
            for i in 0..c.pts.len() {
                let (p, q) = (c.pts[i], c.pts[(i + 1) % c.pts.len()]);
                let (cima, baixo, sinal) = if p.y < q.y { (p, q, 1) } else { (q, p, -1) };
                if cima.y == baixo.y {
                    continue;
                }
                // Sublinha k amostra em y = y0 + (k + 0.5) / SUB; intervalo semiaberto.
                let k0 = ((cima.y - y0 as f32) * s - 0.5).ceil().max(0.0) as usize;
                let k1 = ((baixo.y - y0 as f32) * s - 0.5).ceil().clamp(0.0, (h * SUB) as f32) as usize;
                let inc = (baixo.x - cima.x) / (baixo.y - cima.y);
                for (k, linha) in cruz.iter_mut().enumerate().take(k1).skip(k0) {
                    let y = y0 as f32 + (k as f32 + 0.5) / s;
                    linha.push((cima.x + (y - cima.y) * inc - x0 as f32, sinal));
                }
            }
        }
        let mut cob = vec![0.0; w * h];
        for (k, linha) in cruz.iter_mut().enumerate() {
            linha.sort_by(|a, b| a.0.total_cmp(&b.0));
            let saida = &mut cob[(k / SUB) * w..(k / SUB + 1) * w];
            let (mut giro, mut ini) = (0, 0.0);
            for &(x, sinal) in linha.iter() {
                if giro == 0 {
                    ini = x;
                }
                giro += sinal;
                if giro == 0 {
                    vao(saida, ini, x, 1.0 / s);
                }
            }
        }
        Self { x0, y0, w, h, cob }
    }

    /// Desfoque de caixa em duas passadas; serve para medir distância da borda.
    pub fn borrar(&self, r: usize) -> Self {
        let mut m = self.clone();
        if r == 0 {
            return m;
        }
        let k = 1.0 / (2 * r + 1) as f32;
        let passar = |src: &[f32], dst: &mut [f32], ini: usize, n: usize, passo: usize| {
            let ler = |i: isize| if i < 0 || i >= n as isize { 0.0 } else { src[ini + i as usize * passo] };
            let mut soma: f32 = (0..=r as isize).map(ler).sum();
            for i in 0..n {
                dst[ini + i * passo] = soma * k;
                soma += ler(i as isize + r as isize + 1) - ler(i as isize - r as isize);
            }
        };
        let mut tmp = m.cob.clone();
        for y in 0..m.h {
            passar(&self.cob, &mut tmp, y * m.w, m.w, 1);
        }
        for x in 0..m.w {
            passar(&tmp, &mut m.cob, x, m.h, m.w);
        }
        m
    }
}

fn vao(linha: &mut [f32], a: f32, b: f32, peso: f32) {
    let (a, b) = (a.max(0.0), b.min(linha.len() as f32));
    if b <= a {
        return;
    }
    let (i, j) = (a as usize, b as usize);
    if i == j {
        linha[i] += (b - a) * peso;
        return;
    }
    linha[i] += (i as f32 + 1.0 - a) * peso;
    for p in &mut linha[i + 1..j] {
        *p += peso;
    }
    if j < linha.len() {
        linha[j] += (b - j as f32) * peso;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forma::v;

    fn area(f: &Forma) -> f32 {
        Mascara::de(f, 100, 100, 0).cob.iter().sum()
    }

    #[test]
    fn cobertura_bate_com_a_area() {
        assert!((area(&Forma::ret(10.25, 10.0, 20.5, 30.0)) - 615.0).abs() < 0.1);
        let c = area(&Forma::circulo(v(50.0, 50.0), 30.0));
        assert!((c / (std::f32::consts::PI * 900.0) - 1.0).abs() < 0.01, "{c}");
    }

    #[test]
    fn sobreposicao_nao_soma_e_furo_subtrai() {
        let r = Forma::ret(10.0, 10.0, 20.0, 20.0);
        assert!((area(&r.clone().juntar(r.clone())) - 400.0).abs() < 0.1);
        assert!((area(&r.furar(Forma::ret(15.0, 15.0, 10.0, 10.0))) - 300.0).abs() < 0.1);
    }

    #[test]
    fn formas_fora_da_tela_nao_quebram() {
        assert_eq!(area(&Forma::ret(-50.0, -50.0, 20.0, 20.0)), 0.0);
        assert!((area(&Forma::ret(-10.0, -10.0, 200.0, 20.0)) - 1000.0).abs() < 0.1);
    }
}
