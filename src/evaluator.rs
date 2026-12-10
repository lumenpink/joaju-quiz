use crate::error::QuizError;
use crate::model::{Question, QuestionSpec, QuestionType};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Tagged response payload matching `SPEC-005` (`POST /api/sessao/{id}/responder`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum RespostaSubmetida {
    MultiplaEscolha { indices_canonicos: Vec<usize> },
    MultiplaSelecao { indices_canonicos: Vec<usize> },
    VerdadeiroFalso { valor: bool },
    RespostaCurta { texto: String },
    Numerica { valor: String },
    Ordenacao { ordem_indices_canonicos: Vec<usize> },
    Enquete { indices_canonicos: Vec<usize> },
}

impl RespostaSubmetida {
    /// Returns the `QuestionType` corresponding to this response variant.
    pub fn tipo(&self) -> QuestionType {
        match self {
            Self::MultiplaEscolha { .. } => QuestionType::MultiplaEscolha,
            Self::MultiplaSelecao { .. } => QuestionType::MultiplaSelecao,
            Self::VerdadeiroFalso { .. } => QuestionType::VerdadeiroFalso,
            Self::RespostaCurta { .. } => QuestionType::RespostaCurta,
            Self::Numerica { .. } => QuestionType::Numerica,
            Self::Ordenacao { .. } => QuestionType::Ordenacao,
            Self::Enquete { .. } => QuestionType::Enquete,
        }
    }
}

/// Deterministic grading result (`None` for polls without scoring).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResultadoAvaliacao {
    pub correta: Option<bool>,
}

/// Validates response type/cardinality fail-fast and grades the submission.
pub fn avaliar_resposta(
    questao: &Question,
    resposta: &RespostaSubmetida,
) -> Result<ResultadoAvaliacao, QuizError> {
    if resposta.tipo() != questao.tipo {
        return Err(QuizError::InvalidResponseType {
            esperado: questao.tipo,
            recebido: resposta.tipo(),
        });
    }

    match (&questao.spec, resposta) {
        (
            QuestionSpec::MultiplaEscolha { alternativas },
            RespostaSubmetida::MultiplaEscolha { indices_canonicos },
        ) => {
            if indices_canonicos.len() != 1 {
                return Err(QuizError::InvalidResponsePayload(
                    "multipla_escolha requires exactly 1 index".to_string(),
                ));
            }
            let chosen = indices_canonicos[0];
            let alt = alternativas.get(chosen).ok_or_else(|| {
                QuizError::InvalidResponsePayload(format!("Index {chosen} out of bounds"))
            })?;
            Ok(ResultadoAvaliacao {
                correta: Some(alt.correta),
            })
        }
        (
            QuestionSpec::Enquete { alternativas },
            RespostaSubmetida::Enquete { indices_canonicos },
        ) => {
            if indices_canonicos.len() != 1 {
                return Err(QuizError::InvalidResponsePayload(
                    "enquete requires exactly 1 index".to_string(),
                ));
            }
            let chosen = indices_canonicos[0];
            if chosen >= alternativas.len() {
                return Err(QuizError::InvalidResponsePayload(format!(
                    "Index {chosen} out of bounds"
                )));
            }
            Ok(ResultadoAvaliacao { correta: None })
        }
        (
            QuestionSpec::MultiplaSelecao { alternativas },
            RespostaSubmetida::MultiplaSelecao { indices_canonicos },
        ) => {
            if indices_canonicos.is_empty() {
                return Err(QuizError::InvalidResponsePayload(
                    "multipla_selecao requires at least 1 index".to_string(),
                ));
            }
            let mut chosen_set = BTreeSet::new();
            for &idx in indices_canonicos {
                if idx >= alternativas.len() {
                    return Err(QuizError::InvalidResponsePayload(format!(
                        "Index {idx} out of bounds"
                    )));
                }
                chosen_set.insert(idx);
            }
            let expected_set: BTreeSet<usize> = alternativas
                .iter()
                .filter(|a| a.correta)
                .map(|a| a.indice_canonico)
                .collect();
            Ok(ResultadoAvaliacao {
                correta: Some(chosen_set == expected_set),
            })
        }
        (
            QuestionSpec::VerdadeiroFalso { correta },
            RespostaSubmetida::VerdadeiroFalso { valor },
        ) => Ok(ResultadoAvaliacao {
            correta: Some(*valor == *correta),
        }),
        (
            QuestionSpec::RespostaCurta {
                aceitas,
                ignorar_acentos,
            },
            RespostaSubmetida::RespostaCurta { texto },
        ) => {
            let norm_sub = normalize_text(texto, *ignorar_acentos);
            let is_match = !norm_sub.is_empty()
                && aceitas
                    .iter()
                    .any(|a| normalize_text(a, *ignorar_acentos) == norm_sub);
            Ok(ResultadoAvaliacao {
                correta: Some(is_match),
            })
        }
        (
            QuestionSpec::Numerica {
                valor,
                tolerancia,
                unidade,
            },
            RespostaSubmetida::Numerica { valor: raw_input },
        ) => {
            let parsed = parse_numeric_answer(raw_input, unidade.as_deref())?;
            Ok(ResultadoAvaliacao {
                correta: Some((parsed - *valor).abs() <= *tolerancia),
            })
        }
        (
            QuestionSpec::Ordenacao { itens },
            RespostaSubmetida::Ordenacao {
                ordem_indices_canonicos,
            },
        ) => {
            if ordem_indices_canonicos.len() != itens.len() {
                return Err(QuizError::InvalidResponsePayload(
                    "ordenacao requires a full permutation of all item indices".to_string(),
                ));
            }
            let unique: BTreeSet<usize> = ordem_indices_canonicos.iter().copied().collect();
            if unique.len() != itens.len() || unique.iter().any(|&i| i >= itens.len()) {
                return Err(QuizError::InvalidResponsePayload(
                    "ordenacao contains duplicate or out-of-bounds indices".to_string(),
                ));
            }
            let is_exact = ordem_indices_canonicos
                .iter()
                .enumerate()
                .all(|(pos, &canon)| pos == canon);
            Ok(ResultadoAvaliacao {
                correta: Some(is_exact),
            })
        }
        _ => Err(QuizError::InvalidResponseType {
            esperado: questao.tipo,
            recebido: resposta.tipo(),
        }),
    }
}

/// Normalizes short text answers (trim, lowercase, whitespace collapse, optional diacritic folding).
pub fn normalize_text(input: &str, strip_diacritics: bool) -> String {
    let folded: String = input
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if strip_diacritics {
                fold_pt_diacritic(c)
            } else {
                c
            }
        })
        .collect();

    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn fold_pt_diacritic(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        _ => c,
    }
}

fn parse_numeric_answer(raw: &str, unidade: Option<&str>) -> Result<f64, QuizError> {
    let mut cleaned = raw.trim().to_string();
    if let Some(unit) = unidade {
        let unit_trimmed = unit.trim();
        if !unit_trimmed.is_empty()
            && cleaned
                .to_lowercase()
                .ends_with(&unit_trimmed.to_lowercase())
        {
            let new_len = cleaned.len() - unit_trimmed.len();
            cleaned.truncate(new_len);
        }
    }

    let normalized = cleaned.trim().replace(',', ".");
    let val: f64 = normalized.parse().map_err(|_| {
        QuizError::InvalidResponsePayload(format!("Invalid numeric value: '{raw}'"))
    })?;

    if !val.is_finite() {
        return Err(QuizError::InvalidResponsePayload(
            "Numeric value must be finite".to_string(),
        ));
    }

    Ok(val)
}
