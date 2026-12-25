use application::roadmaps::PromptLlm;

/// Uma mudança no texto ou no schema é uma versão nova, avaliada pelo EVAL-01.
pub fn prompt_roadmap() -> PromptLlm {
    PromptLlm {
        versao: "v2".to_string(),
        instrucoes: include_str!("../../prompts/roadmap/v2.md").to_string(),
        schema: include_str!("../../schemas/roadmap.v1.json").to_string(),
    }
}

pub fn prompt_fase() -> PromptLlm {
    PromptLlm {
        versao: "v1".to_string(),
        instrucoes: include_str!("../../prompts/fase/v1.md").to_string(),
        schema: include_str!("../../schemas/fase.v1.json").to_string(),
    }
}

/// Avaliado pelo EVAL-02.
pub fn prompt_bloqueios() -> PromptLlm {
    PromptLlm {
        versao: "v1".to_string(),
        instrucoes: include_str!("../../prompts/bloqueios/v1.md").to_string(),
        schema: include_str!("../../schemas/bloqueios.v1.json").to_string(),
    }
}

#[cfg(test)]
mod testes {
    use application::bloqueios::interpretar_bloqueios;
    use application::bloqueios::leitura::{MaterialDaAnalise, SkillAnalisada};
    use application::roadmaps::interpretar;
    use domain::bloqueios::ErroDeteccao;
    use serde_json::{Value, json};

    use super::*;

    fn schema() -> Value {
        serde_json::from_str(&prompt_roadmap().schema).unwrap()
    }

    /// OpenAI em modo estrito e Anthropic exigem objetos fechados, com tudo obrigatório.
    fn conferir(no: &Value) {
        if no["type"] == "object" {
            let propriedades = no["properties"].as_object().unwrap();
            assert_eq!(no["additionalProperties"], json!(false));
            assert_eq!(no["required"].as_array().unwrap().len(), propriedades.len());
            for filho in propriedades.values() {
                conferir(filho);
            }
        }
        if no["type"] == "array" {
            conferir(&no["items"]);
        }
    }

    #[test]
    fn o_schema_segue_as_regras_dos_provedores() {
        conferir(&schema());
    }

    #[test]
    fn a_fase_sozinha_tem_o_mesmo_formato_da_fase_do_roadmap() {
        let fase: Value = serde_json::from_str(&prompt_fase().schema).unwrap();

        assert_eq!(fase, schema()["properties"]["phases"]["items"]);
    }

    #[test]
    fn o_schema_de_bloqueios_segue_as_regras_e_o_parser_o_entende() {
        let schema: Value = serde_json::from_str(&prompt_bloqueios().schema).unwrap();
        conferir(&schema);
        let severidades = &schema["properties"]["blockers"]["items"]["properties"]["severity"];
        let material = MaterialDaAnalise {
            skills: vec![SkillAnalisada {
                id: Default::default(),
                nome: "a".to_string(),
            }],
            ..Default::default()
        };

        for severidade in severidades["enum"].as_array().unwrap() {
            let resposta = json!({ "blockers": [{
                "originRef": "s1", "severity": severidade, "summary": "b",
                "noteRefs": [], "suggestions": ["c"],
            }] });
            let erro = interpretar_bloqueios(&resposta.to_string(), &material).unwrap_err();

            assert_eq!(erro.to_string(), ErroDeteccao::SemEvidencia.to_string());
        }
    }

    /// Cada valor de `enum` do schema precisa ser entendido pelo parser.
    #[test]
    fn o_parser_aceita_todos_os_valores_do_schema() {
        let schema = schema();
        let fase = &schema["properties"]["phases"]["items"]["properties"];
        let tarefa = &fase["tasks"]["items"]["properties"];
        let skill = &fase["skills"]["items"]["properties"];

        for tipo in tarefa["type"]["enum"].as_array().unwrap() {
            for kind in skill["kind"]["enum"].as_array().unwrap() {
                for categoria in skill["category"]["anyOf"][0]["enum"].as_array().unwrap() {
                    let resposta = json!({ "phases": [{
                        "title": "a", "objective": "b", "estimatedWeeks": null, "topics": [],
                        "tasks": [{ "title": "c", "type": tipo, "required": true }],
                        "skills": [{ "name": "d", "kind": kind, "category": categoria, "tasks": [0] }],
                    }] });

                    assert!(interpretar(&resposta.to_string()).is_ok(), "{resposta}");
                }
            }
        }
    }
}
