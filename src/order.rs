use crate::model::{Alternativa, OrdenacaoItem, ShuffleMode};
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::SeedableRng;
use serde::{Deserialize, Serialize};

/// An option or ordering item prepared for client display, preserving `indice_canonico`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpcaoApresentada {
    pub indice_canonico: usize,
    pub indice_apresentado: usize,
    pub texto: String,
    pub imagem: Option<String>,
}

/// Builds the display list for question alternatives, preserving file order by default
/// or shuffling deterministically when `ShuffleMode` is `Sessao` or `Participante`.
pub fn apresentar_opcoes(
    alternativas: &[Alternativa],
    mode: ShuffleMode,
    seed: u64,
) -> Vec<OpcaoApresentada> {
    let items = alternativas
        .iter()
        .map(|a| (a.indice_canonico, a.texto.as_str(), a.imagem.as_deref()))
        .collect();
    build_display_list(items, mode, seed)
}

/// Builds the display list for `ordenacao` items, preserving file order or shuffling
/// deterministically while retaining each item's `indice_canonico`.
pub fn apresentar_itens_ordenacao(
    itens: &[OrdenacaoItem],
    mode: ShuffleMode,
    seed: u64,
) -> Vec<OpcaoApresentada> {
    let list = itens
        .iter()
        .map(|i| (i.indice_canonico, i.texto.as_str(), i.imagem.as_deref()))
        .collect();
    build_display_list(list, mode, seed)
}

fn build_display_list(
    mut items: Vec<(usize, &str, Option<&str>)>,
    mode: ShuffleMode,
    seed: u64,
) -> Vec<OpcaoApresentada> {
    if mode != ShuffleMode::Nao {
        let mut rng = StdRng::seed_from_u64(seed);
        items.shuffle(&mut rng);
    }

    items
        .into_iter()
        .enumerate()
        .map(|(disp_idx, (canon_idx, texto, imagem))| OpcaoApresentada {
            indice_canonico: canon_idx,
            indice_apresentado: disp_idx,
            texto: texto.to_string(),
            imagem: imagem.map(str::to_string),
        })
        .collect()
}
