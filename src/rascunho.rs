//! Estilo de trabalho: lápis azul no papel. Rápido, serve para acertar roteiro e
//! ritmo antes de o filme ter um estilo próprio. Não é para entregar.

use crate::filme::{Estilo, Marca, Quadro, Tom};
use crate::forma::{v, Junta};
use crate::mascara::Mascara;
use crate::ruido::desvio;
use crate::tela::{Cor, Tela};

pub struct Rascunho;

impl Estilo for Rascunho {
    fn cadencia(&self) -> f32 {
        12.0
    }
    fn suporte(&self, _q: &Quadro, tela: &mut Tela) {
        tela.px.fill(Cor::hex(0xf4f5f7));
    }
    fn marca(&self, q: &Quadro, m: &Marca, tela: &mut Tela) {
        let (cor, esp) = match m.tom {
            Tom::Forte => (0x1f3f9e, 5.0),
            Tom::Apoio => (0x9db2e6, 3.0),
            Tom::Acento => (0xd23b2a, 5.0),
            Tom::Vazado => (0xb9bec9, 3.0),
            Tom::Tinta(_) => (0x1f3f9e, 3.0),
        };
        let s = (q.desenho / 3).wrapping_mul(31) + m.id;
        let d = v(desvio(s, 1), desvio(s, 2)) * 1.2;
        let traco = m.forma.trecho(m.entrada).mover(d).engrossar(esp, Junta::Redonda).escalar(tela.escala);
        let mask = Mascara::de(&traco, tela.w, tela.h, 0);
        let cor = Cor::hex(cor);
        tela.aplicar(&mask, |_, _, c, _, px| *px = px.misturar(cor, c * 0.85));
    }
}
