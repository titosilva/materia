//! Acaso determinístico: o mesmo quadro sai sempre igual, em qualquer ordem de render.

/// Número pseudoaleatório em 0..1 a partir de dois inteiros.
pub fn acaso(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_mul(0x85eb_ca77).rotate_left(13);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

/// Idem, em -1..1.
pub fn desvio(a: u32, b: u32) -> f32 {
    acaso(a, b) * 2.0 - 1.0
}

fn no(x: i32, y: i32, semente: u32) -> f32 {
    acaso((x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663), semente)
}

/// Ruído suave em 0..1; a feição tem cerca de 1 unidade.
pub fn ruido(x: f32, y: f32, semente: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (s(x - xi), s(y - yi));
    let (xi, yi) = (xi as i32, yi as i32);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(
        l(no(xi, yi, semente), no(xi + 1, yi, semente), fx),
        l(no(xi, yi + 1, semente), no(xi + 1, yi + 1, semente), fx),
        fy,
    )
}

/// Soma de oitavas de `ruido`, normalizada em 0..1.
pub fn fractal(x: f32, y: f32, oitavas: u32, semente: u32) -> f32 {
    let (mut soma, mut amp, mut tot, mut k) = (0.0, 1.0, 0.0, 1.0);
    for o in 0..oitavas {
        soma += ruido(x * k, y * k, semente.wrapping_add(o * 101)) * amp;
        tot += amp;
        amp *= 0.5;
        k *= 2.03;
    }
    soma / tot
}

/// Textura pré-calculada que se repete espelhada, sem emenda visível. Use para ruído lido em todo pixel.
pub struct Textura {
    lado: usize,
    dados: Vec<f32>,
}

impl Textura {
    /// `lado` deve ser potência de 2.
    pub fn nova(lado: usize, f: impl Fn(f32, f32) -> f32) -> Self {
        assert!(lado.is_power_of_two());
        let dados = (0..lado * lado).map(|i| f((i % lado) as f32, (i / lado) as f32)).collect();
        Self { lado, dados }
    }
    pub fn ler(&self, x: i32, y: i32) -> f32 {
        let l = self.lado as i32;
        let dobrar = |a: i32| {
            let a = a & (2 * l - 1);
            (if a < l { a } else { 2 * l - 1 - a }) as usize
        };
        self.dados[dobrar(y) * self.lado + dobrar(x)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn textura_nao_tem_emenda() {
        let t = Textura::nova(16, |x, y| x + 100.0 * y);
        for i in -40..40 {
            assert!((t.ler(i, 3) - t.ler(i + 1, 3)).abs() <= 1.0);
            assert!((t.ler(3, i) - t.ler(3, i + 1)).abs() <= 100.0);
        }
    }
}
