//! Parser e avaliador de questões Markdown e roteiros para o ecossistema Joaju e Quati.

pub mod error;
pub mod evaluator;
pub mod model;
pub mod order;
pub mod parser;
pub mod roteiro;

pub use error::QuizError;
pub use evaluator::{avaliar_resposta, normalize_text, RespostaSubmetida, ResultadoAvaliacao};
pub use model::{Alternativa, OrdenacaoItem, Question, QuestionSpec, QuestionType, ShuffleMode};
pub use order::{apresentar_itens_ordenacao, apresentar_opcoes, OpcaoApresentada};
pub use parser::parse_question_markdown;
pub use roteiro::{parse_faixa, parse_roteiro_toml, EtapaRoteiro, Roteiro};
