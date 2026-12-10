use crate::model::QuestionType;
use thiserror::Error;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum QuizError {
    #[error("Question document is empty")]
    EmptyDocument,

    #[error("Missing TOML (+++) or YAML (---) frontmatter")]
    MissingFrontmatter,

    #[error("Invalid frontmatter: {0}")]
    InvalidFrontmatter(String),

    #[error("Missing mandatory 'tipo' field in question frontmatter")]
    MissingTipo,

    #[error("Invalid question 'tipo': {0}")]
    InvalidTipo(String),

    #[error("Question validation error: {0}")]
    ValidationError(String),

    #[error("Response type mismatch: expected {esperado:?}, received {recebido:?}")]
    InvalidResponseType {
        esperado: QuestionType,
        recebido: QuestionType,
    },

    #[error("Invalid response payload: {0}")]
    InvalidResponsePayload(String),

    #[error("Invalid roteiro.toml: {0}")]
    InvalidRoteiro(String),
}
