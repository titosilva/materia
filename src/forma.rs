//! Geometria vetorial. Curvas são achatadas em segmentos na construção.
//! Convenção: peças sólidas têm área positiva; furos, negativa (regra nonzero).

use std::f32::consts::{PI, TAU};
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct V {
    pub x: f32,
    pub y: f32,
}

pub const fn v(x: f32, y: f32) -> V {
    V { x, y }
}

impl Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        v(self.x + o.x, self.y + o.y)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, o: V) -> V {
        v(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, k: f32) -> V {
        v(self.x * k, self.y * k)
    }
}
impl V {
    pub fn norma(self) -> f32 {
        self.x.hypot(self.y)
    }
    pub fn girar(self, a: f32) -> V {
        let (s, c) = a.sin_cos();
        v(self.x * c - self.y * s, self.x * s + self.y * c)
    }
    fn normal(self) -> V {
        let n = self.norma().max(1e-9);
        v(-self.y / n, self.x / n)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Contorno {
    pub pts: Vec<V>,
    pub fechado: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Forma {
    pub contornos: Vec<Contorno>,
}

pub fn area(pts: &[V]) -> f32 {
    let n = pts.len();
    (0..n).map(|i| pts[i].x * pts[(i + 1) % n].y - pts[(i + 1) % n].x * pts[i].y).sum::<f32>() / 2.0
}

#[derive(Clone, Copy, PartialEq)]
pub enum Junta {
    Redonda,
    Viva,
}

impl Forma {
    pub fn nova() -> Self {
        Self::default()
    }

    /// Polígono sólido (a orientação é normalizada).
    pub fn poligono(pts: &[V]) -> Self {
        let mut pts = pts.to_vec();
        if area(&pts) < 0.0 {
            pts.reverse();
        }
        Self { contornos: vec![Contorno { pts, fechado: true }] }
    }

    pub fn linha(pts: &[V]) -> Self {
        Self { contornos: vec![Contorno { pts: pts.to_vec(), fechado: false }] }
    }

    pub fn ret(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self::poligono(&[v(x, y), v(x + w, y), v(x + w, y + h), v(x, y + h)])
    }

    /// Retângulo com cantos arredondados de raio `r`.
    pub fn ret_redondo(x: f32, y: f32, w: f32, h: f32, r: f32) -> Self {
        let r = r.min(w / 2.0).min(h / 2.0);
        let mut pts = vec![];
        for (i, c) in [v(x + w - r, y + h - r), v(x + r, y + h - r), v(x + r, y + r), v(x + w - r, y + r)]
            .into_iter()
            .enumerate()
        {
            let a = i as f32 * PI / 2.0;
            pts.extend(pontos_arco(c, r, a, a + PI / 2.0));
        }
        Self::poligono(&pts)
    }

    pub fn circulo(c: V, r: f32) -> Self {
        let mut pts = pontos_arco(c, r, 0.0, TAU);
        pts.pop();
        Self::poligono(&pts)
    }

    /// Arco aberto; ângulos em radianos, 0 aponta para a direita, y cresce para baixo.
    pub fn arco(c: V, r: f32, de: f32, ate: f32) -> Self {
        Self::linha(&pontos_arco(c, r, de, ate))
    }

    pub fn juntar(mut self, outra: Forma) -> Self {
        self.contornos.extend(outra.contornos);
        self
    }

    /// Subtrai `outra`, que deve estar contida em uma única camada desta forma.
    pub fn furar(mut self, outra: Forma) -> Self {
        for mut c in outra.contornos {
            c.pts.reverse();
            self.contornos.push(c);
        }
        self
    }

    pub fn mapear(mut self, f: impl Fn(V) -> V) -> Self {
        for c in &mut self.contornos {
            for p in &mut c.pts {
                *p = f(*p);
            }
        }
        self
    }
    pub fn mover(self, d: V) -> Self {
        self.mapear(|p| p + d)
    }
    pub fn escalar(self, k: f32) -> Self {
        self.mapear(|p| p * k)
    }
    pub fn girar(self, centro: V, a: f32) -> Self {
        self.mapear(|p| (p - centro).girar(a) + centro)
    }

    /// (mínimo, máximo); `None` se vazia.
    pub fn limites(&self) -> Option<(V, V)> {
        let mut pts = self.contornos.iter().flat_map(|c| c.pts.iter());
        let p = *pts.next()?;
        Some(pts.fold((p, p), |(a, b), p| (v(a.x.min(p.x), a.y.min(p.y)), v(b.x.max(p.x), b.y.max(p.y)))))
    }

    /// Transforma o traçado em área com a espessura `esp`.
    pub fn engrossar(&self, esp: f32, junta: Junta) -> Self {
        let r = esp / 2.0;
        let mut out = Self::nova();
        for c in &self.contornos {
            let mut pts = c.pts.clone();
            pts.dedup_by(|a, b| (*a - *b).norma() < 1e-4);
            if c.fechado && pts.len() > 2 && (pts[0] - pts[pts.len() - 1]).norma() < 1e-4 {
                pts.pop();
            }
            let n = pts.len();
            if n < 2 {
                continue;
            }
            let segs = if c.fechado { n } else { n - 1 };
            for i in 0..segs {
                let (a, b) = (pts[i], pts[(i + 1) % n]);
                let m = (b - a).normal() * r;
                out = out.juntar(Self::poligono(&[a + m, b + m, b - m, a - m]));
            }
            let vertices: Vec<usize> = match (c.fechado, junta) {
                (true, _) | (false, Junta::Redonda) => (0..n).collect(),
                (false, Junta::Viva) => (1..n - 1).collect(),
            };
            for i in vertices {
                let p = pts[i];
                if junta == Junta::Redonda {
                    out = out.juntar(Self::circulo(p, r));
                    continue;
                }
                let (n1, n2) = ((p - pts[(i + n - 1) % n]).normal(), (pts[(i + 1) % n] - p).normal());
                let cruz = n1.x * n2.y - n1.y * n2.x;
                let lado = if cruz > 0.0 { -r } else { r };
                let soma = n1 + n2;
                let q = soma.x * soma.x + soma.y * soma.y;
                if cruz.abs() < 1e-4 || q < 0.02 {
                    continue;
                }
                let ponta = p + soma * (2.0 * lado / q);
                out = out.juntar(Self::poligono(&[p, p + n1 * lado, ponta, p + n2 * lado]));
            }
        }
        out
    }

    /// Recorta cada contorno por um retângulo. Exato para peças convexas.
    pub fn recortar(&self, min: V, max: V) -> Self {
        let mut out = Self::nova();
        for c in &self.contornos {
            let mut pts = c.pts.clone();
            let dist: [&dyn Fn(V) -> f32; 4] =
                [&|p| p.x - min.x, &|p| max.x - p.x, &|p| p.y - min.y, &|p| max.y - p.y];
            for d in dist {
                let ant = std::mem::take(&mut pts);
                for i in 0..ant.len() {
                    let (a, b) = (ant[i], ant[(i + 1) % ant.len()]);
                    let (da, db) = (d(a), d(b));
                    if da >= 0.0 {
                        pts.push(a);
                    }
                    if (da >= 0.0) != (db >= 0.0) {
                        pts.push(a + (b - a) * (da / (da - db)));
                    }
                }
            }
            if pts.len() > 2 {
                out.contornos.push(Contorno { pts, fechado: true });
            }
        }
        out
    }

    pub fn comprimento(&self) -> f32 {
        self.contornos.iter().map(|c| abrir(c).windows(2).map(|s| (s[1] - s[0]).norma()).sum::<f32>()).sum()
    }

    /// O pedaço inicial do traçado, com `p` em 0..1 do comprimento total.
    pub fn trecho(&self, p: f32) -> Self {
        let mut resta = self.comprimento() * p.clamp(0.0, 1.0);
        let mut out = Self::nova();
        for c in &self.contornos {
            if resta <= 0.0 {
                break;
            }
            let pts = abrir(c);
            let mut novo = vec![pts[0]];
            for s in pts.windows(2) {
                let l = (s[1] - s[0]).norma();
                if l >= resta {
                    novo.push(s[0] + (s[1] - s[0]) * (resta / l.max(1e-9)));
                    resta = 0.0;
                    break;
                }
                novo.push(s[1]);
                resta -= l;
            }
            out.contornos.push(Contorno { pts: novo, fechado: false });
        }
        out
    }

    /// Subdivide segmentos longos, para deformações (tremor, papel dobrado) terem onde agir.
    pub fn subdividir(&self, passo: f32) -> Self {
        let contornos = self
            .contornos
            .iter()
            .map(|c| {
                let pts = abrir(c);
                let mut novo = vec![pts[0]];
                for s in pts.windows(2) {
                    let n = ((s[1] - s[0]).norma() / passo).ceil().max(1.0) as usize;
                    novo.extend((1..=n).map(|i| s[0] + (s[1] - s[0]) * (i as f32 / n as f32)));
                }
                if c.fechado {
                    novo.pop();
                }
                Contorno { pts: novo, fechado: c.fechado }
            })
            .collect();
        Self { contornos }
    }
}

/// Pontos do contorno com o fechamento explícito.
fn abrir(c: &Contorno) -> Vec<V> {
    let mut p = c.pts.clone();
    if c.fechado {
        p.push(p[0]);
    }
    p
}

fn pontos_arco(c: V, r: f32, de: f32, ate: f32) -> Vec<V> {
    let n = ((ate - de).abs() * r.max(1.0).sqrt() * 1.6).ceil().max(4.0) as usize;
    (0..=n)
        .map(|i| {
            let a = de + (ate - de) * i as f32 / n as f32;
            c + v(a.cos(), a.sin()) * r
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trecho_respeita_o_comprimento() {
        let f = Forma::ret(0.0, 0.0, 10.0, 20.0);
        assert!((f.comprimento() - 60.0).abs() < 1e-3);
        assert!((f.trecho(0.25).comprimento() - 15.0).abs() < 1e-3);
        assert!(f.trecho(0.0).contornos.is_empty());
    }

    #[test]
    fn junta_viva_preenche_o_canto() {
        let l = Forma::linha(&[v(0.0, 0.0), v(10.0, 0.0), v(10.0, 10.0)]).engrossar(2.0, Junta::Viva);
        assert_eq!(l.limites().unwrap(), (v(0.0, -1.0), v(11.0, 10.0)));
    }

    #[test]
    fn recorte_limita_a_forma() {
        let f = Forma::circulo(v(0.0, 0.0), 10.0).recortar(v(0.0, -20.0), v(5.0, 20.0));
        let (a, b) = f.limites().unwrap();
        assert!(a.x >= 0.0 && b.x <= 5.0);
    }
}
