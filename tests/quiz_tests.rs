use joaju_quiz::{parse_question_markdown, QuestionSpec, QuestionType, QuizError, ShuffleMode};

#[test]
fn test_missing_tipo_fails_fast() {
    let md = r#"+++
id = "q-sem-tipo"
+++

Enunciado qualquer.
"#;
    let err = parse_question_markdown(md).unwrap_err();
    assert!(matches!(err, QuizError::MissingTipo));
}

#[test]
fn test_toml_and_yaml_frontmatter_both_parse_multipla_escolha() {
    let md_toml = r#"+++
id = "fis-01"
tipo = "multipla_escolha"
pontos = 1000
tempo_segundos = 45

[[alternativas]]
texto = "100 m"
correta = false

[[alternativas]]
texto = "200 m"
imagem = "ativos/graf.webp"
correta = true
+++

Um veículo a 72 km/h percorre em 10 s:

::: explicacao
Como $72 / 3.6 = 20\text{ m/s}$, temos $d = 20 \cdot 10 = 200\text{ m}$.
:::
"#;

    let q_toml = parse_question_markdown(md_toml).expect("TOML question should parse");
    assert_eq!(q_toml.id, "fis-01");
    assert_eq!(q_toml.tipo, QuestionType::MultiplaEscolha);
    assert_eq!(q_toml.embaralhar, ShuffleMode::Nao);
    assert!(q_toml.explicacao_md.is_some());

    let md_yaml = r#"---
id: "fis-01"
tipo: "multipla_escolha"
pontos: 1000
tempo_segundos: 45
alternativas:
  - texto: "100 m"
    correta: false
  - texto: "200 m"
    imagem: "ativos/graf.webp"
    correta: true
---

Um veículo a 72 km/h percorre em 10 s:
"#;

    let q_yaml = parse_question_markdown(md_yaml).expect("YAML question should parse");
    assert_eq!(q_yaml.tipo, QuestionType::MultiplaEscolha);
    match q_yaml.spec {
        QuestionSpec::MultiplaEscolha { alternativas } => {
            assert_eq!(alternativas.len(), 2);
            assert_eq!(alternativas[0].indice_canonico, 0);
            assert_eq!(alternativas[1].indice_canonico, 1);
            assert!(alternativas[1].correta);
        }
        _ => panic!("expected MultiplaEscolha"),
    }
}

#[test]
fn test_all_7_question_types_fail_fast_validation() {
    // multipla_escolha with 2 correct options must fail
    let bad_mc = r#"+++
id = "bad-mc"
tipo = "multipla_escolha"
[[alternativas]]
texto = "A"
correta = true
[[alternativas]]
texto = "B"
correta = true
+++
Enunciado
"#;
    assert!(matches!(
        parse_question_markdown(bad_mc).unwrap_err(),
        QuizError::ValidationError(_)
    ));

    // numerica with negative tolerance must fail
    let bad_num = r#"+++
id = "bad-num"
tipo = "numerica"
valor = 10.0
tolerancia = -0.5
+++
Enunciado
"#;
    assert!(matches!(
        parse_question_markdown(bad_num).unwrap_err(),
        QuizError::ValidationError(_)
    ));

    // all 7 valid types
    let types_md = [
        r#"+++
id = "q1"
tipo = "multipla_escolha"
[[alternativas]]
texto = "A"
correta = true
[[alternativas]]
texto = "B"
correta = false
+++
Enunciado 1"#,
        r#"+++
id = "q2"
tipo = "multipla_selecao"
[[alternativas]]
texto = "A"
correta = true
[[alternativas]]
texto = "B"
correta = true
+++
Enunciado 2"#,
        r#"+++
id = "q3"
tipo = "verdadeiro_falso"
correta = true
+++
Enunciado 3"#,
        r#"+++
id = "q4"
tipo = "resposta_curta"
aceitas = ["MRU", "Movimento Retilíneo Uniforme"]
+++
Enunciado 4"#,
        r#"+++
id = "q5"
tipo = "numerica"
valor = 20.5
tolerancia = 0.5
unidade = "m/s"
+++
Enunciado 5"#,
        r#"+++
id = "q6"
tipo = "ordenacao"
itens = ["Primeiro", "Segundo", "Terceiro"]
+++
Enunciado 6"#,
        r#"+++
id = "q7"
tipo = "enquete"
[[alternativas]]
texto = "Concordo"
[[alternativas]]
texto = "Discordo"
+++
Enunciado 7"#,
    ];

    for md in types_md {
        parse_question_markdown(md).expect("valid question type should parse");
    }
}
