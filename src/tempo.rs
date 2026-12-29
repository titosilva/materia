//! Ferramentas de tempo. São funções puras: nenhuma é aplicada por padrão.

/// Progresso linear 0..1 entre `a` e `b`.
pub fn entre(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

pub fn suave(p: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

/// Rampa suave de `a` a `b`.
pub fn rampa(x: f32, a: f32, b: f32) -> f32 {
    suave((x - a) / (b - a))
}

/// Mola amortecida solta em t=0: vai de 0 a 1 passando do ponto.
/// `freq` em oscilações por segundo, `amort` em 0..1 (menor balança mais).
pub fn mola(t: f32, freq: f32, amort: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    let w = freq * std::f32::consts::TAU;
    let wd = w * (1.0 - amort * amort).max(1e-4).sqrt();
    1.0 - (-amort * w * t).exp() * ((wd * t).cos() + amort * w / wd * (wd * t).sin())
}
