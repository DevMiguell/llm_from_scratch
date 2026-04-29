use std::cmp::{max, min};

fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace(".", " .")
        .split_whitespace()
        .map(|token| token.to_string())
        .collect()
}

// Embeddings falsos e pequenos.
// Em um LLM real, esses vetores são aprendidos durante o treinamento.
fn token_embedding(token: &str) -> Vec<f32> {
    match token {
        "bear" => vec![0.80, 0.10, 0.70, 0.20],
        "reads" => vec![0.20, 0.90, 0.10, 0.60],
        "." => vec![0.00, 0.00, 0.10, 0.10],
        _ => vec![0.10, 0.10, 0.10, 0.10],
    }
}

// Embedding posicional sinusoidal simplificado.
// Ele adiciona informação de "onde o token apareceu" na sequência.
fn positional_encoding(position: usize, dim: usize) -> Vec<f32> {
    let mut encoding = vec![0.0; dim];

    for i in (0..dim).step_by(2) {
        let exponent = i as f32 / dim as f32;
        let denominator = 10000_f32.powf(exponent);
        let angle = position as f32 / denominator;

        encoding[i] = angle.sin();

        if i + 1 < dim {
            encoding[i + 1] = angle.cos();
        }
    }

    encoding
}

fn add_vectors(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b.iter()).map(|(x, y)| x + y).collect()
}

// Layer Normalization simplificada.
// A ideia é estabilizar a escala do vetor antes de ele seguir para próximas camadas.
fn layer_norm(values: &[f32]) -> Vec<f32> {
    let mean = values.iter().sum::<f32>() / values.len() as f32;

    let variance = values
        .iter()
        .map(|x| {
            let diff = x - mean;
            diff * diff
        })
        .sum::<f32>()
        / values.len() as f32;

    let epsilon = 1e-6;
    let std = (variance + epsilon).sqrt();

    values.iter().map(|x| (x - mean) / std).collect()
}

// Sliding Window Attention simplificada.
// Em vez de cada token olhar para todos, ele só olha para vizinhos próximos.
fn attention_window(index: usize, total_tokens: usize, window_size: usize) -> Vec<usize> {
    let start = max(index as isize - window_size as isize, 0) as usize;
    let end = min(index + window_size, total_tokens - 1);

    (start..=end).collect()
}

pub fn run() {
    let text = "bear reads bear.";

    let tokens = tokenize(text);
    let dim = 4;

    println!("Texto: {}", text);
    println!("Tokens: {:?}\n", tokens);

    for (position, token) in tokens.iter().enumerate() {
        let token_vec = token_embedding(token);
        let pos_vec = positional_encoding(position, dim);

        // Na prática do Transformer: representação = token + posição.
        let position_aware_vec = add_vectors(&token_vec, &pos_vec);

        // Normalização antes/depois de subcamadas ajuda a manter o modelo estável.
        let normalized_vec = layer_norm(&position_aware_vec);

        // Exemplo de atenção local: quais tokens este token poderia enxergar?
        let visible_positions = attention_window(position, tokens.len(), 1);
        let visible_tokens: Vec<&String> = visible_positions.iter().map(|&i| &tokens[i]).collect();

        println!("Token: {:?} na posição {}", token, position);
        println!("  token embedding:      {:?}", token_vec);
        println!("  position embedding:   {:?}", pos_vec);
        println!("  token + posição:      {:?}", position_aware_vec);
        println!("  após layer norm:      {:?}", normalized_vec);
        println!("  janela de atenção:    {:?}\n", visible_tokens);
    }
}
