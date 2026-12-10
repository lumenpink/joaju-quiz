use crate::error::QuizError;
use crate::model::ShuffleMode;
use crate::parser::parse_shuffle_mode;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A single step in `roteiro.toml` interleaving slides and questions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum EtapaRoteiro {
    Slides {
        arquivo: String,
        #[serde(default)]
        faixa: Option<String>,
    },
    Questao {
        arquivo: String,
    },
}

/// Lesson manifest (`roteiro.toml`) parsed for a Quati session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Roteiro {
    pub titulo: String,
    pub tempo_segundos_padrao: Option<u32>,
    pub embaralhar_padrao: ShuffleMode,
    pub etapas: Vec<EtapaRoteiro>,
}

#[derive(Debug, Deserialize)]
struct RawRoteiro {
    titulo: String,
    #[serde(default)]
    tempo_segundos_padrao: Option<u32>,
    #[serde(default)]
    embaralhar_padrao: Option<Value>,
    #[serde(default)]
    etapas: Vec<EtapaRoteiro>,
}

/// Parses and validates a `roteiro.toml` lesson manifest.
pub fn parse_roteiro_toml(input: &str) -> Result<Roteiro, QuizError> {
    let raw: RawRoteiro =
        toml::from_str(input).map_err(|e| QuizError::InvalidRoteiro(e.to_string()))?;

    if raw.titulo.trim().is_empty() {
        return Err(QuizError::InvalidRoteiro(
            "Roteiro 'titulo' cannot be empty".to_string(),
        ));
    }

    if raw.etapas.is_empty() {
        return Err(QuizError::InvalidRoteiro(
            "Roteiro must contain at least one [[etapas]] entry".to_string(),
        ));
    }

    for (idx, etapa) in raw.etapas.iter().enumerate() {
        match etapa {
            EtapaRoteiro::Slides { arquivo, faixa } => {
                if arquivo.trim().is_empty() {
                    return Err(QuizError::InvalidRoteiro(format!(
                        "Etapa {idx} has empty 'arquivo'"
                    )));
                }
                if let Some(f) = faixa {
                    parse_faixa(f)?;
                }
            }
            EtapaRoteiro::Questao { arquivo } => {
                if arquivo.trim().is_empty() {
                    return Err(QuizError::InvalidRoteiro(format!(
                        "Etapa {idx} has empty 'arquivo'"
                    )));
                }
            }
        }
    }

    let embaralhar_padrao = parse_shuffle_mode(raw.embaralhar_padrao.as_ref())
        .map_err(|e| QuizError::InvalidRoteiro(e.to_string()))?;

    Ok(Roteiro {
        titulo: raw.titulo,
        tempo_segundos_padrao: raw.tempo_segundos_padrao,
        embaralhar_padrao,
        etapas: raw.etapas,
    })
}

/// Validates and parses a 1-based inclusive slide range like `"1..4"`.
pub fn parse_faixa(faixa: &str) -> Result<(usize, usize), QuizError> {
    let (start_s, end_s) = faixa.trim().split_once("..").ok_or_else(|| {
        QuizError::InvalidRoteiro(format!("Invalid slide range '{faixa}', expected 'N..M'"))
    })?;

    let start: usize = start_s
        .trim()
        .parse()
        .map_err(|_| QuizError::InvalidRoteiro(format!("Invalid range start in '{faixa}'")))?;
    let end: usize = end_s
        .trim()
        .parse()
        .map_err(|_| QuizError::InvalidRoteiro(format!("Invalid range end in '{faixa}'")))?;

    if start == 0 || start > end {
        return Err(QuizError::InvalidRoteiro(format!(
            "Invalid slide range '{faixa}': must satisfy 1 <= start <= end"
        )));
    }

    Ok((start, end))
}
