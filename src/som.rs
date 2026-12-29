//! Som como sinal em mono: gerado por função, por corda dedilhada ou lido de um arquivo.
//! Como no resto da engine, nada tem timbre padrão: quem escolhe é o estilo.

use crate::ruido::desvio;
use std::io::Write;
use std::path::Path;
use std::process::Command;

/// Amostras por segundo.
pub const TAXA: u32 = 48_000;

#[derive(Clone, Debug, Default)]
pub struct Som {
    pub amostras: Vec<f32>,
}

impl Som {
    /// Silêncio com a duração dada, em segundos.
    pub fn silencio(duracao: f32) -> Self {
        Self { amostras: vec![0.0; amostra(duracao)] }
    }

    /// Sinal calculado: `f` recebe o tempo em segundos e devolve -1..1.
    pub fn de(duracao: f32, f: impl Fn(f32) -> f32) -> Self {
        Self { amostras: (0..amostra(duracao)).map(|i| f(i as f32 / TAXA as f32)).collect() }
    }

    /// Ruído branco determinístico.
    pub fn chiado(duracao: f32, semente: u32) -> Self {
        Self { amostras: (0..amostra(duracao)).map(|i| desvio(i as u32, semente)).collect() }
    }

    /// Corda dedilhada (Karplus-Strong). `brilho` em 0..1; `sustenta` é o tempo, em segundos, para cair 60 dB.
    pub fn corda(freq: f32, duracao: f32, brilho: f32, sustenta: f32, semente: u32) -> Self {
        let periodo = TAXA as f32 / freq;
        // O filtro abaixo atrasa meia amostra; a parte fracionária é interpolada, para afinar.
        let atraso = (periodo - 0.5).max(2.0);
        let (n, frac) = (atraso as usize, atraso.fract());
        let queda = 0.001_f32.powf(periodo / TAXA as f32 / sustenta);
        let mut y: Vec<f32> = Vec::with_capacity(amostra(duracao));
        let (mut filtro, corte) = (0.0, 0.08 + 0.92 * brilho.clamp(0.0, 1.0));
        let ler = |y: &[f32], i: usize, d: usize| if i >= d { y[i - d] } else { 0.0 };
        for i in 0..amostra(duracao) {
            let impulso = if i < n {
                filtro += corte * (desvio(i as u32, semente) - filtro);
                filtro
            } else {
                0.0
            };
            let em = |d: usize| ler(&y, i, d) * (1.0 - frac) + ler(&y, i, d + 1) * frac;
            y.push(impulso + queda * 0.5 * (em(n) + em(n + 1)));
        }
        Self { amostras: y }
    }

    /// Lê qualquer arquivo de áudio que o `ffmpeg` entenda.
    pub fn abrir(caminho: impl AsRef<Path>) -> Result<Self, String> {
        let c = caminho.as_ref();
        let saida = Command::new("ffmpeg")
            .args(["-loglevel", "error", "-i"])
            .arg(c)
            .args(["-f", "f32le", "-ac", "1", "-ar", &TAXA.to_string(), "-"])
            .output()
            .map_err(|e| format!("não consegui iniciar o ffmpeg: {e}"))?;
        if !saida.status.success() {
            return Err(format!("{}: {}", c.display(), String::from_utf8_lossy(&saida.stderr).trim()));
        }
        let amostras = saida.stdout.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();
        Ok(Self { amostras })
    }

    pub fn duracao(&self) -> f32 {
        self.amostras.len() as f32 / TAXA as f32
    }

    /// Soma `outro` a partir de `quando`, em segundos. O que passar das pontas é descartado.
    pub fn somar(&mut self, outro: &Som, quando: f32, ganho: f32) {
        let ini = (quando * TAXA as f32).round() as i64;
        for (i, a) in outro.amostras.iter().enumerate() {
            if let Some(s) = usize::try_from(ini + i as i64).ok().and_then(|i| self.amostras.get_mut(i)) {
                *s += a * ganho;
            }
        }
    }

    /// Multiplica por um envelope no tempo.
    pub fn moldar(mut self, f: impl Fn(f32) -> f32) -> Self {
        for (i, a) in self.amostras.iter_mut().enumerate() {
            *a *= f(i as f32 / TAXA as f32);
        }
        self
    }

    /// Deixa passar o que está abaixo de `hz` (6 dB por oitava).
    pub fn graves(mut self, hz: f32) -> Self {
        let k = 1.0 - (-std::f32::consts::TAU * hz / TAXA as f32).exp();
        let mut y = 0.0;
        for a in &mut self.amostras {
            y += k * (*a - y);
            *a = y;
        }
        self
    }

    /// Deixa passar o que está acima de `hz`.
    pub fn agudos(mut self, hz: f32) -> Self {
        let baixo = self.clone().graves(hz);
        self.amostras.iter_mut().zip(baixo.amostras).for_each(|(a, b)| *a -= b);
        self
    }

    /// Segura os picos sem estalar: até 0,55 nada muda, e dali em diante o sinal se aproxima de
    /// 0,8. A sobra é para a conversão em analógico ou AAC, que pode passar das amostras.
    pub fn limitar(mut self) -> Self {
        for a in &mut self.amostras {
            let x = a.abs();
            if x > 0.55 {
                *a = a.signum() * (0.55 + 0.25 * ((x - 0.55) / 0.25).tanh());
            }
        }
        self
    }

    /// WAV mono de 16 bits.
    pub fn salvar_wav(&self, caminho: &Path) -> std::io::Result<()> {
        let bytes = self.amostras.len() as u32 * 2;
        let mut b = Vec::with_capacity(44 + bytes as usize);
        b.extend(b"RIFF");
        b.extend((36 + bytes).to_le_bytes());
        b.extend(b"WAVEfmt ");
        b.extend(16u32.to_le_bytes());
        b.extend([1, 0, 1, 0]); // PCM, um canal
        b.extend(TAXA.to_le_bytes());
        b.extend((TAXA * 2).to_le_bytes());
        b.extend([2, 0, 16, 0]);
        b.extend(b"data");
        b.extend(bytes.to_le_bytes());
        for a in &self.amostras {
            b.extend(((a.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
        }
        std::fs::File::create(caminho)?.write_all(&b)
    }
}

fn amostra(t: f32) -> usize {
    (t.max(0.0) * TAXA as f32).round() as usize
}

/// Frequência de uma nota MIDI: 69 é o lá de 440 Hz.
pub fn nota(midi: i32) -> f32 {
    440.0 * 2.0_f32.powf((midi - 69) as f32 / 12.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Energia do sinal em uma frequência.
    fn energia(s: &Som, hz: f32) -> f32 {
        let (mut a, mut b) = (0.0, 0.0);
        for (i, x) in s.amostras.iter().enumerate() {
            let (sen, cos) = (std::f32::consts::TAU * hz * i as f32 / TAXA as f32).sin_cos();
            a += x * sen;
            b += x * cos;
        }
        a.hypot(b)
    }

    #[test]
    fn corda_sai_afinada() {
        for midi in [38, 62, 86] {
            let f = nota(midi);
            let s = Som::corda(f, 1.0, 0.8, 2.0, 1);
            let certa = energia(&s, f);
            assert!(certa > energia(&s, f * 1.02) && certa > energia(&s, f / 1.02), "nota {midi}");
        }
    }

    #[test]
    fn soma_no_tempo_certo_e_corta_nas_pontas() {
        let um = Som::de(0.5, |_| 1.0);
        let mut s = Som::silencio(1.0);
        s.somar(&um, 0.75, 0.5);
        s.somar(&um, -0.25, 0.5);
        let em = |t: f32| s.amostras[(t * TAXA as f32) as usize];
        assert_eq!((em(0.1), em(0.5), em(0.9)), (0.5, 0.0, 0.5));
        assert_eq!(s.duracao(), 1.0);
    }

    #[test]
    fn limite_segura_o_pico_e_preserva_o_resto() {
        let s = Som { amostras: vec![0.3, -5.0, 5.0] }.limitar();
        assert_eq!(s.amostras[0], 0.3);
        assert!(s.amostras.iter().all(|a| a.abs() < 0.801));
    }
}
