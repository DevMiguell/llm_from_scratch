#[derive(Debug)]
struct ModelResponse {
    text: &'static str,
}

#[derive(Debug)]
struct JudgeResult {
    rationale: String,
    score: u8,
}

#[derive(Debug)]
struct FactCheck {
    claim: &'static str,
    is_true: bool,
    importance: f32,
}

// Judge pointwise simplificado.
// A ideia é transformar critérios subjetivos em uma decisão reproduzível.
fn judge_relevance(prompt: &str, response: &ModelResponse) -> JudgeResult {
    let prompt_lower = prompt.to_lowercase();
    let response_lower = response.text.to_lowercase();

    let mentions_topic = prompt_lower
        .split_whitespace()
        .any(|word| response_lower.contains(word));

    if mentions_topic {
        JudgeResult {
            rationale: "A resposta menciona termos relacionados ao pedido.".to_string(),
            score: 1,
        }
    } else {
        JudgeResult {
            rationale: "A resposta parece não tratar do pedido principal.".to_string(),
            score: 0,
        }
    }
}

// Factualidade simplificada: cada claim tem peso e verdadeiro/falso.
// O score final é a soma dos pesos dos fatos corretos.
fn factuality_score(facts: &[FactCheck]) -> f32 {
    facts
        .iter()
        .map(|fact| if fact.is_true { fact.importance } else { 0.0 })
        .sum()
}

// Pass^k: em agents, queremos consistência.
// Aqui medimos se todas as k primeiras tentativas foram bem-sucedidas.
fn pass_power_k(results: &[bool], k: usize) -> bool {
    results
        .iter()
        .take(k)
        .all(|success| *success)
}

pub fn run() {
    let prompt = "Explique como lavar um urso de pelúcia.";

    let response = ModelResponse {
        text: "Lave o urso de pelúcia à mão com água fria e sabão suave.",
    };

    println!("=== LLM-as-a-Judge pointwise ===");
    let judge_result = judge_relevance(prompt, &response);

    println!("Prompt: {}", prompt);
    println!("Resposta: {}", response.text);
    println!("Rationale: {}", judge_result.rationale);
    println!("Score: {}\n", judge_result.score);

    println!("=== Factualidade por claims ===");

    let facts = vec![
        FactCheck {
            claim: "Ursos de pelúcia podem ser lavados à mão.",
            is_true: true,
            importance: 0.5,
        },
        FactCheck {
            claim: "Água fria reduz risco de dano em materiais delicados.",
            is_true: true,
            importance: 0.3,
        },
        FactCheck {
            claim: "Todo urso de pelúcia pode ir na secadora em alta temperatura.",
            is_true: false,
            importance: 0.2,
        },
    ];

    for fact in &facts {
        println!(
            "claim={:?} | true={} | importance={}",
            fact.claim,
            fact.is_true,
            fact.importance
        );
    }

    println!("Factuality score: {:.2}\n", factuality_score(&facts));

    println!("=== Consistência de agent com Pass^k ===");

    let agent_runs = vec![true, true, false, true];

    for k in 1..=agent_runs.len() {
        println!("Pass^{} = {}", k, pass_power_k(&agent_runs, k));
    }
}