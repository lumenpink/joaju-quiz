//! Parser e avaliador de questões Markdown e roteiros para o ecossistema Joaju e Quati.

pub mod error;
pub mod model;
pub mod parser;

pub use error::QuizError;
pub use model::{
    Alternativa, OrdenacaoItem, Question, QuestionSpec, QuestionType, ShuffleMode,
};
pub use parser::parse_question_markdown;
