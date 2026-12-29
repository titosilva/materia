# Matéria

Engine de vídeo em Rust. Você descreve cenas em código, e um **estilo** decide como cada coisa vira pixel.
Render por CPU, sem navegador nem HTML; o único programa externo é o `ffmpeg`, que codifica o MP4.

*A small CPU video engine in Rust: scenes say what exists, a style decides how it becomes pixels. The API and docs are in Portuguese.*

![A mesma cena em recorte de papel e em rascunho](docs/estilos.png)

As duas imagens saem das mesmas cenas, em [`examples/papel.rs`](examples/papel.rs). Só o estilo muda.

## Experimentar

Precisa do Rust e, para gerar vídeo, do `ffmpeg`.

```bash
cargo run --release --example papel -- video
```

| Comando | Resultado |
|---|---|
| `video [saida.mp4]` | o filme inteiro |
| `quadro <segundos> [saida.png]` | um instante |
| `prancha [saida.png]` | um quadro por segundo, lado a lado |
| `som [saida.wav]` | só o som |

Opções: `--estilo <nome>` e `--escala 0.5` (prévia). Sem caminho, a saída vai para `saida/`.

## Usar no seu projeto

```toml
[dependencies]
materia = { git = "https://github.com/titosilva/materia" }
```

O `materia` do crates.io é outro projeto.

```rust
use materia::{tempo::entre, v, Cena, Filme, Folha, Forma, Rascunho, Tom};

fn sol(f: &mut Folha, t: f32) {
    f.marcar(Forma::circulo(v(640., 360.), 120.), Tom::Acento, entre(t, 0.2, 1.));
}

fn main() {
    let filme = Filme { largura: 1280, altura: 720, fps: 24, cenas: vec![Cena { nome: "sol", duracao: 2., desenhar: sol }] };
    materia::cli::executar(&filme, &[("rascunho", &Rascunho)]);
}
```

1. **Escreva as cenas.** Cada uma é uma função pura do tempo. Emita sempre as mesmas marcas na mesma ordem, com
   `entrada` 0 no que ainda não apareceu: o `id` da marca vem da ordem.
2. **Acerte o ritmo** com `Rascunho`, que é rápido e não tenta ser bonito.
3. **Escreva o estilo**, implementando `Estilo`.

## A ideia

Vídeo gerado por código costuma se repetir porque as decisões visuais já vêm prontas: cartão arredondado,
fade com easing, fonte da moda. Aqui a engine não toma essas decisões.

| Quem | Decide | Não decide |
|---|---|---|
| **Cena** | que formas existem, onde, quando, com que papel (`Tom`); o que soa e quando | cor, textura, efeito de entrada, timbre |
| **Estilo** | como cada marca vira pixel, em que cadência, como se passa de cena, que som tudo tem | o conteúdo |
| **Engine** | geometria, antialiasing, tinta, acaso determinístico, paralelismo, codificação | qualquer coisa de aparência |

A peça central é `Marca::entrada` (0 a 1): "quanto disto já existe". Não significa opacidade. No papel, é a folha
pousando; no rascunho, quanto do traço foi desenhado. Em outro estilo, pode ser argila assentando ou bordado sendo
costurado.

### Som

Segue a mesma divisão. A cena avisa o que aconteceu, e o estilo dá o som:

```rust
// na cena: chame sempre, sem depender de `t`
f.tocar("porta", 1.2, 0.8);

// no estilo
fn som(&self, r: &Roteiro) -> Option<Som> {
    let mut s = Som::silencio(r.duracao);
    for t in r.toques.iter().filter(|t| t.nome == "porta") {
        s.somar(&Som::corda(110., 1., 0.3, 0.8, 1), t.quando, t.forca);
    }
    Some(s)
}
```

O `Roteiro` também traz o início de cada cena, para a trilha acompanhar os cortes. `Som` nasce de uma função, de ruído,
de corda dedilhada ou de um arquivo (`Som::abrir`). Sem `som`, o filme sai mudo.

### Achar um estilo

- Parta de um **material ou ofício**, não de adjetivos ("moderno", "clean").
- Responda pelo material: o que é aparecer? O que é trocar de cena? Que defeito ele tem? Quantos desenhos por
  segundo ele pede?
- Se já existe uma marca, use `Tom::Tinta(n)` para as cores exatas e tire o movimento dos elementos dela.

## Módulos

| Módulo | Conteúdo |
|---|---|
| `forma` | polígonos, arcos, traço com espessura, recorte, trecho parcial |
| `mascara` | rasterizador com antialiasing e desfoque |
| `tela` | luz linear, mistura de luz e de pigmento, PNG |
| `ruido` | acaso determinístico e texturas |
| `som` | sinal, corda dedilhada, filtros, leitura e WAV |
| `tempo` | progresso, mola; nada é aplicado por padrão |
| `fonte` | texto de TTF/OTF como forma |
| `filme` | `Cena`, `Marca`, `Estilo`, render paralelo e codificação |
| `rascunho` | estilo de trabalho, só para acertar o roteiro |
| `cli` | os comandos acima, para o `main` do seu filme |

## Limites atuais

- Som em mono.
- Sem fotos ou vídeo como entrada: tudo é forma vetorial.
- Sem GPU: estilos com muito cálculo por pixel ficam lentos em 1080p.
- API ainda instável: pode mudar sem aviso.

## Licença

[MIT](LICENSE).
