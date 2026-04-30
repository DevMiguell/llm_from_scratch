use std::cmp::Ordering;

#[derive(Debug, Clone)]
struct TokenProb {
    token: &'static str,
    logit: f32,
}

fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace(".", " .")
        .split_whitespace()
        .map(|token| token.to_string())
        .collect()
}

// Modelo de brinquedo: dado o último token, retorna "logits" para o próximo.
// Logit = score bruto antes de virar probabilidade.
fn next_token_logits(last_token: &str) -> Vec<TokenProb> {
    match last_token {
        "<bos>" => vec![
            TokenProb { token: "a", logit: 3.0 },
            TokenProb { token: "the", logit: 2.0 },
            TokenProb { token: "my", logit: 1.5 },
        ],
        "a" | "the" | "my" => vec![
            TokenProb { token: "cute", logit: 3.2 },
            TokenProb { token: "sleepy", logit: 2.4 },
            TokenProb { token: "small", logit: 1.8 },
        ],
        "cute" | "sleepy" | "small" => vec![
            TokenProb { token: "teddy", logit: 3.5 },
            TokenProb { token: "bear", logit: 2.0 },
            TokenProb { token: "cat", logit: 0.5 },
        ],
        "teddy" => vec![
            TokenProb { token: "bear", logit: 4.0 },
            TokenProb { token: "friend", logit: 1.2 },
            TokenProb { token: "toy", logit: 1.0 },
        ],
        "bear" => vec![
            TokenProb { token: "is", logit: 3.0 },
            TokenProb { token: "reads", logit: 1.7 },
            TokenProb { token: ".", logit: 0.8 },
        ],
        "is" => vec![
            TokenProb { token: "reading", logit: 3.0 },
            TokenProb { token: "sleeping", logit: 2.7 },
            TokenProb { token: "happy", logit: 2.2 },
        ],
        "reading" | "sleeping" | "happy" | "reads" => vec![
            TokenProb { token: ".", logit: 3.0 },
            TokenProb { token: "<eos>", logit: 1.0 },
        ],
        "." => vec![
            TokenProb { token: "<eos>", logit: 4.0 },
        ],
        _ => vec![
            TokenProb { token: "<eos>", logit: 1.0 },
        ],
    }
}

// Softmax transforma logits em probabilidades.
// Temperature baixa deixa a escolha mais conservadora.
// Temperature alta deixa a distribuição mais espalhada.
fn softmax(logits: &[TokenProb], temperature: f32) -> Vec<(&'static str, f32)> {
    let adjusted: Vec<f32> = logits
        .iter()
        .map(|item| item.logit / temperature)
        .collect();

    let max_logit = adjusted
        .iter()
        .cloned()
        .fold(f32::NEG_INFINITY, f32::max);

    let exp_values: Vec<f32> = adjusted
        .iter()
        .map(|value| (value - max_logit).exp())
        .collect();

    let sum: f32 = exp_values.iter().sum();

    logits
        .iter()
        .zip(exp_values.iter())
        .map(|(item, exp_value)| (item.token, exp_value / sum))
        .collect()
}

// Greedy decoding: escolhe sempre o token mais provável.
fn choose_greedy(probs: &[(&'static str, f32)]) -> &'static str {
    probs
        .iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal))
        .map(|(token, _)| *token)
        .unwrap()
}

// Top-k simplificado: restringe aos k mais prováveis e escolhe o melhor deles.
// Em um sistema real, normalmente haveria amostragem dentro do top-k.
fn choose_top_k(probs: &[(&'static str, f32)], k: usize) -> &'static str {
    let mut sorted = probs.to_vec();

    sorted.sort_by(|a, b| {
        b.1.partial_cmp(&a.1).unwrap_or(Ordering::Equal)
    });

    sorted
        .into_iter()
        .take(k)
        .next()
        .map(|(token, _)| token)
        .unwrap()
}

fn generate(strategy: &str, temperature: f32, max_tokens: usize) -> Vec<&'static str> {
    let mut output = vec!["<bos>"];

    for _ in 0..max_tokens {
        let last_token = output.last().unwrap();
        let logits = next_token_logits(last_token);
        let probs = softmax(&logits, temperature);

        println!("\nContexto atual: {:?}", output);
        println!("Probabilidades: {:?}", probs);

        let next = match strategy {
            "top_k" => choose_top_k(&probs, 2),
            _ => choose_greedy(&probs),
        };

        if next == "<eos>" {
            break;
        }

        output.push(next);
    }

    output
}

pub fn run() {
    let prompt = "A";
    let tokens = tokenize(prompt);

    println!("Prompt original: {}", prompt);
    println!("Tokens do prompt: {:?}", tokens);

    println!("\n--- Geração com greedy decoding ---");
    let greedy_output = generate("greedy", 1.0, 10);
    println!("\nResultado greedy: {:?}", greedy_output);

    println!("\n--- Geração com temperature mais alta ---");
    let warmer_output = generate("greedy", 1.8, 10);
    println!("\nResultado com temperature 1.8: {:?}", warmer_output);

    println!("\n--- Geração com top-k ---");
    let top_k_output = generate("top_k", 1.0, 10);
    println!("\nResultado top-k: {:?}", top_k_output);
}