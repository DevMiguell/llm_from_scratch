use std::collections::HashSet;

#[derive(Debug, Clone)]
struct Document {
    title: &'static str,
    content: &'static str,
}

#[derive(Debug)]
enum ToolCall {
    SearchKnowledgeBase { query: String },
    GetRoomTemperature,
}

fn tokenize(text: &str) -> HashSet<String> {
    text.to_lowercase()
        .replace(".", " ")
        .replace(",", " ")
        .replace("?", " ")
        .split_whitespace()
        .map(|token| token.to_string())
        .collect()
}

// Retrieval simplificado: mede overlap de palavras entre pergunta e documento.
fn retrieve<'a>(query: &str, docs: &'a [Document]) -> Option<&'a Document> {
    let query_tokens = tokenize(query);

    docs.iter()
        .max_by_key(|doc| {
            let doc_tokens = tokenize(doc.content);
            query_tokens.intersection(&doc_tokens).count()
        })
}

// Tool simulada: em um sistema real, isso poderia chamar sensor, API ou banco.
fn get_room_temperature() -> i32 {
    18
}

// "Roteador" simples: decide qual ferramenta usar com base no pedido.
fn choose_tool(user_input: &str) -> ToolCall {
    let input = user_input.to_lowercase();

    if input.contains("frio") || input.contains("temperatura") {
        ToolCall::GetRoomTemperature
    } else {
        ToolCall::SearchKnowledgeBase {
            query: user_input.to_string(),
        }
    }
}

// Agent simplificado: observa o pedido, escolhe uma ação e responde com o resultado.
fn agent_response(user_input: &str, docs: &[Document]) -> String {
    let tool_call = choose_tool(user_input);

    match tool_call {
        ToolCall::GetRoomTemperature => {
            let temperature = get_room_temperature();

            if temperature < 20 {
                format!(
                    "A temperatura está em {}°C. Parece frio; melhor pegar uma coberta.",
                    temperature
                )
            } else {
                format!(
                    "A temperatura está em {}°C. Parece confortável.",
                    temperature
                )
            }
        }

        ToolCall::SearchKnowledgeBase { query } => {
            match retrieve(&query, docs) {
                Some(doc) => format!(
                    "Encontrei um trecho relevante em '{}':\n{}",
                    doc.title,
                    doc.content
                ),
                None => "Não encontrei informação relevante na base.".to_string(),
            }
        }
    }
}

pub fn run() {
    let docs = vec![
        Document {
            title: "Manual de lavagem",
            content: "Ursos de pelúcia devem ser lavados à mão com água fria e sabão suave.",
        },
        Document {
            title: "Atividades recomendadas",
            content: "Uma boa atividade é assistir a um filme ou fazer um piquenique com o urso.",
        },
        Document {
            title: "Cuidados no frio",
            content: "Se o ambiente estiver frio, use uma pequena coberta para manter o urso aquecido.",
        },
    ];

    let questions = vec![
        "Como devo lavar meu urso de pelúcia?",
        "Meu urso está com frio, faça algo.",
    ];

    for question in questions {
        println!("Usuário: {}", question);
        println!("Agente: {}\n", agent_response(question, &docs));
    }
}