use serde::{Deserialize, Serialize};

/// All 7 supported question types in Joaju Quiz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionType {
    MultiplaEscolha,
    MultiplaSelecao,
    VerdadeiroFalso,
    RespostaCurta,
    Numerica,
    Ordenacao,
    Enquete,
}

/// Option ordering mode for a question or session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ShuffleMode {
    #[default]
    Nao,
    Sessao,
    Participante,
}

/// A single alternative without a fixed letter identifier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alternativa {
    pub indice_canonico: usize,
    pub texto: String,
    pub imagem: Option<String>,
    pub correta: bool,
}

/// A single item in an ordering question, stored in canonical order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrdenacaoItem {
    pub indice_canonico: usize,
    pub texto: String,
    pub imagem: Option<String>,
}

/// Type-specific validated payload of a question.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum QuestionSpec {
    MultiplaEscolha {
        alternativas: Vec<Alternativa>,
    },
    MultiplaSelecao {
        alternativas: Vec<Alternativa>,
    },
    VerdadeiroFalso {
        correta: bool,
    },
    RespostaCurta {
        aceitas: Vec<String>,
        ignorar_acentos: bool,
    },
    Numerica {
        valor: f64,
        tolerancia: f64,
        unidade: Option<String>,
    },
    Ordenacao {
        itens: Vec<OrdenacaoItem>,
    },
    Enquete {
        alternativas: Vec<Alternativa>,
    },
}

/// Parsed and validated question model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Question {
    pub id: String,
    pub tipo: QuestionType,
    pub pontos: Option<u32>,
    pub tempo_segundos: Option<u32>,
    pub bonus_velocidade: Option<bool>,
    pub piso_percentual_tempo: Option<u8>,
    pub embaralhar: ShuffleMode,
    pub enunciado_md: String,
    pub explicacao_md: Option<String>,
    pub spec: QuestionSpec,
}
