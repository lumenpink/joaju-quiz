use crate::error::QuizError;
use crate::model::{Alternativa, OrdenacaoItem, Question, QuestionSpec, QuestionType, ShuffleMode};
use serde::Deserialize;
use serde_json::{Map, Value};
use yaml_rust2::{Yaml, YamlLoader};

#[derive(Debug, Deserialize)]
struct RawAlternativa {
    texto: String,
    #[serde(default)]
    imagem: Option<String>,
    #[serde(default)]
    correta: bool,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum RawOrdenacaoItem {
    Texto(String),
    Estruturado {
        texto: String,
        #[serde(default)]
        imagem: Option<String>,
    },
}

#[derive(Debug, Deserialize)]
struct RawQuestionFrontmatter {
    id: String,
    tipo: Option<String>,
    #[serde(default)]
    pontos: Option<u32>,
    #[serde(default)]
    tempo_segundos: Option<u32>,
    #[serde(default)]
    bonus_velocidade: Option<bool>,
    #[serde(default)]
    piso_percentual_tempo: Option<u8>,
    #[serde(default)]
    embaralhar: Option<Value>,
    #[serde(default)]
    alternativas: Option<Vec<RawAlternativa>>,
    #[serde(default)]
    correta: Option<bool>,
    #[serde(default)]
    aceitas: Option<Vec<String>>,
    #[serde(default = "default_true")]
    ignorar_acentos: bool,
    #[serde(default)]
    valor: Option<f64>,
    #[serde(default)]
    tolerancia: Option<f64>,
    #[serde(default)]
    unidade: Option<String>,
    #[serde(default)]
    itens: Option<Vec<RawOrdenacaoItem>>,
}

fn default_true() -> bool {
    true
}

/// Parses a question Markdown file with TOML (`+++`) or YAML (`---`) frontmatter
/// and performs fail-fast validation for all 7 question types.
pub fn parse_question_markdown(content: &str) -> Result<Question, QuizError> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err(QuizError::EmptyDocument);
    }

    let lines: Vec<&str> = content.lines().collect();
    let (fm_value, body_start) = extract_frontmatter(&lines)?;

    let raw: RawQuestionFrontmatter = serde_json::from_value(fm_value)
        .map_err(|e| QuizError::InvalidFrontmatter(e.to_string()))?;

    if raw.id.trim().is_empty() {
        return Err(QuizError::ValidationError(
            "Question 'id' cannot be empty".to_string(),
        ));
    }

    if let Some(piso) = raw.piso_percentual_tempo {
        if piso > 100 {
            return Err(QuizError::ValidationError(
                "'piso_percentual_tempo' must be between 0 and 100".to_string(),
            ));
        }
    }

    let tipo_str = raw.tipo.as_deref().ok_or(QuizError::MissingTipo)?;
    let tipo = parse_question_type(tipo_str)?;
    let embaralhar = parse_shuffle_mode(raw.embaralhar.as_ref())?;
    let spec = build_and_validate_spec(tipo, &raw)?;
    let (enunciado_md, explicacao_md) = split_body_and_explanation(&lines[body_start..]);

    if enunciado_md.is_empty() {
        return Err(QuizError::ValidationError(
            "Question statement ('enunciado') cannot be empty".to_string(),
        ));
    }

    Ok(Question {
        id: raw.id,
        tipo,
        pontos: raw.pontos,
        tempo_segundos: raw.tempo_segundos,
        bonus_velocidade: raw.bonus_velocidade,
        piso_percentual_tempo: raw.piso_percentual_tempo,
        embaralhar,
        enunciado_md,
        explicacao_md,
        spec,
    })
}

fn extract_frontmatter(lines: &[&str]) -> Result<(Value, usize), QuizError> {
    let first = lines.first().map(|l| l.trim()).unwrap_or("");
    let (delim, is_toml) = match first {
        "+++" => ("+++", true),
        "---" => ("---", false),
        _ => return Err(QuizError::MissingFrontmatter),
    };

    let end = lines
        .iter()
        .enumerate()
        .skip(1)
        .find_map(|(i, l)| (l.trim() == delim).then_some(i))
        .ok_or_else(|| QuizError::InvalidFrontmatter(format!("Unclosed frontmatter '{delim}'")))?;

    let raw = lines[1..end].join("\n");
    let value = if is_toml {
        let tv: toml::Value = toml::from_str(&raw)
            .map_err(|e| QuizError::InvalidFrontmatter(format!("TOML: {e}")))?;
        serde_json::to_value(tv).map_err(|e| QuizError::InvalidFrontmatter(e.to_string()))?
    } else {
        let docs = YamlLoader::load_from_str(&raw)
            .map_err(|e| QuizError::InvalidFrontmatter(format!("YAML: {e}")))?;
        let doc = docs
            .first()
            .ok_or_else(|| QuizError::InvalidFrontmatter("Empty YAML frontmatter".to_string()))?;
        yaml_to_json(doc)?
    };

    Ok((value, end + 1))
}

fn yaml_to_json(yaml: &Yaml) -> Result<Value, QuizError> {
    Ok(match yaml {
        Yaml::Null => Value::Null,
        Yaml::Boolean(b) => Value::Bool(*b),
        Yaml::Integer(i) => Value::Number((*i).into()),
        Yaml::Real(s) => {
            let f: f64 = s
                .parse()
                .map_err(|_| QuizError::InvalidFrontmatter(format!("Invalid float '{s}'")))?;
            serde_json::Number::from_f64(f)
                .map(Value::Number)
                .ok_or_else(|| QuizError::InvalidFrontmatter(format!("Non-finite float '{s}'")))?
        }
        Yaml::String(s) => Value::String(s.clone()),
        Yaml::Array(arr) => Value::Array(arr.iter().map(yaml_to_json).collect::<Result<_, _>>()?),
        Yaml::Hash(map) => {
            let mut out = Map::new();
            for (k, v) in map {
                let key = k.as_str().ok_or_else(|| {
                    QuizError::InvalidFrontmatter("Non-string YAML key".to_string())
                })?;
                out.insert(key.to_string(), yaml_to_json(v)?);
            }
            Value::Object(out)
        }
        _ => {
            return Err(QuizError::InvalidFrontmatter(
                "Unsupported YAML node".to_string(),
            ))
        }
    })
}

fn parse_question_type(raw: &str) -> Result<QuestionType, QuizError> {
    match raw.trim() {
        "multipla_escolha" => Ok(QuestionType::MultiplaEscolha),
        "multipla_selecao" => Ok(QuestionType::MultiplaSelecao),
        "verdadeiro_falso" => Ok(QuestionType::VerdadeiroFalso),
        "resposta_curta" => Ok(QuestionType::RespostaCurta),
        "numerica" => Ok(QuestionType::Numerica),
        "ordenacao" => Ok(QuestionType::Ordenacao),
        "enquete" => Ok(QuestionType::Enquete),
        other => Err(QuizError::InvalidTipo(other.to_string())),
    }
}

pub(crate) fn parse_shuffle_mode(val: Option<&Value>) -> Result<ShuffleMode, QuizError> {
    match val {
        None | Some(Value::Null) | Some(Value::Bool(false)) => Ok(ShuffleMode::Nao),
        Some(Value::Bool(true)) => Ok(ShuffleMode::Sessao),
        Some(Value::String(s)) => match s.as_str() {
            "nao" | "false" => Ok(ShuffleMode::Nao),
            "sessao" => Ok(ShuffleMode::Sessao),
            "participante" => Ok(ShuffleMode::Participante),
            other => Err(QuizError::ValidationError(format!(
                "Invalid 'embaralhar' value: '{other}'"
            ))),
        },
        _ => Err(QuizError::ValidationError(
            "'embaralhar' must be boolean or 'sessao' | 'participante'".to_string(),
        )),
    }
}

fn build_alternativas(raw: &[RawAlternativa]) -> Vec<Alternativa> {
    raw.iter()
        .enumerate()
        .map(|(idx, a)| Alternativa {
            indice_canonico: idx,
            texto: a.texto.clone(),
            imagem: a.imagem.clone(),
            correta: a.correta,
        })
        .collect()
}

fn build_and_validate_spec(
    tipo: QuestionType,
    raw: &RawQuestionFrontmatter,
) -> Result<QuestionSpec, QuizError> {
    match tipo {
        QuestionType::MultiplaEscolha => {
            let alts = build_alternativas(raw.alternativas.as_deref().unwrap_or(&[]));
            if alts.len() < 2 {
                return Err(QuizError::ValidationError(
                    "multipla_escolha requires at least 2 alternatives".to_string(),
                ));
            }
            let correct_count = alts.iter().filter(|a| a.correta).count();
            if correct_count != 1 {
                return Err(QuizError::ValidationError(format!(
                    "multipla_escolha requires exactly 1 correct alternative, found {correct_count}"
                )));
            }
            Ok(QuestionSpec::MultiplaEscolha { alternativas: alts })
        }
        QuestionType::MultiplaSelecao => {
            let alts = build_alternativas(raw.alternativas.as_deref().unwrap_or(&[]));
            if alts.len() < 2 {
                return Err(QuizError::ValidationError(
                    "multipla_selecao requires at least 2 alternatives".to_string(),
                ));
            }
            if !alts.iter().any(|a| a.correta) {
                return Err(QuizError::ValidationError(
                    "multipla_selecao requires at least 1 correct alternative".to_string(),
                ));
            }
            Ok(QuestionSpec::MultiplaSelecao { alternativas: alts })
        }
        QuestionType::Enquete => {
            let alts = build_alternativas(raw.alternativas.as_deref().unwrap_or(&[]));
            if alts.len() < 2 {
                return Err(QuizError::ValidationError(
                    "enquete requires at least 2 alternatives".to_string(),
                ));
            }
            Ok(QuestionSpec::Enquete { alternativas: alts })
        }
        QuestionType::VerdadeiroFalso => {
            let correta = raw.correta.ok_or_else(|| {
                QuizError::ValidationError(
                    "verdadeiro_falso requires 'correta' boolean".to_string(),
                )
            })?;
            Ok(QuestionSpec::VerdadeiroFalso { correta })
        }
        QuestionType::RespostaCurta => {
            let aceitas = raw.aceitas.clone().unwrap_or_default();
            if aceitas.is_empty() || aceitas.iter().all(|s| s.trim().is_empty()) {
                return Err(QuizError::ValidationError(
                    "resposta_curta requires non-empty 'aceitas' list".to_string(),
                ));
            }
            Ok(QuestionSpec::RespostaCurta {
                aceitas,
                ignorar_acentos: raw.ignorar_acentos,
            })
        }
        QuestionType::Numerica => {
            let valor = raw.valor.ok_or_else(|| {
                QuizError::ValidationError("numerica requires 'valor' number".to_string())
            })?;
            let tolerancia = raw.tolerancia.unwrap_or(0.0);
            if tolerancia < 0.0 || !tolerancia.is_finite() || !valor.is_finite() {
                return Err(QuizError::ValidationError(
                    "numerica requires finite 'valor' and non-negative 'tolerancia'".to_string(),
                ));
            }
            Ok(QuestionSpec::Numerica {
                valor,
                tolerancia,
                unidade: raw.unidade.clone(),
            })
        }
        QuestionType::Ordenacao => {
            let raw_itens = raw.itens.as_deref().unwrap_or(&[]);
            if raw_itens.len() < 2 {
                return Err(QuizError::ValidationError(
                    "ordenacao requires at least 2 items".to_string(),
                ));
            }
            let itens = raw_itens
                .iter()
                .enumerate()
                .map(|(idx, item)| match item {
                    RawOrdenacaoItem::Texto(t) => OrdenacaoItem {
                        indice_canonico: idx,
                        texto: t.clone(),
                        imagem: None,
                    },
                    RawOrdenacaoItem::Estruturado { texto, imagem } => OrdenacaoItem {
                        indice_canonico: idx,
                        texto: texto.clone(),
                        imagem: imagem.clone(),
                    },
                })
                .collect();
            Ok(QuestionSpec::Ordenacao { itens })
        }
    }
}

fn split_body_and_explanation(lines: &[&str]) -> (String, Option<String>) {
    let mut enunciado = Vec::new();
    let mut explicacao = Vec::new();
    let mut in_explicacao = false;

    for &line in lines {
        let trimmed = line.trim();
        if !in_explicacao && trimmed.starts_with(":::") && trimmed[3..].trim() == "explicacao" {
            in_explicacao = true;
            continue;
        }
        if in_explicacao && trimmed == ":::" {
            in_explicacao = false;
            continue;
        }
        if in_explicacao {
            explicacao.push(line);
        } else {
            enunciado.push(line);
        }
    }

    let enunc = enunciado.join("\n").trim().to_string();
    let expl = explicacao.join("\n").trim().to_string();
    let expl_opt = (!expl.is_empty()).then_some(expl);
    (enunc, expl_opt)
}
