//! Matéria: engine de vídeo em que a cena diz *o que* existe e o estilo decide
//! *como* aquilo vira pixel. Não há fade, slide nem easing padrão: `entrada` é só
//! "quanto desta marca já existe", e cada estilo traduz isso para o seu material.

pub mod cli;
pub mod filme;
pub mod fonte;
pub mod forma;
pub mod mascara;
pub mod rascunho;
pub mod ruido;
pub mod som;
pub mod tela;
pub mod tempo;

pub use filme::{Cena, Estilo, Filme, Folha, Marca, Quadro, Roteiro, Tom, Toque};
pub use fonte::Fonte;
pub use forma::{v, Forma, V};
pub use mascara::Mascara;
pub use rascunho::Rascunho;
pub use som::Som;
pub use tela::{Cor, Tela};
