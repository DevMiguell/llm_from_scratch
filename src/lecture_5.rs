use std::collections::HashMap;

#[derive(Debug)]
struct PreferencePair {
    prompt: &'static str,
    chosen: &'static str,
    rejected: &'static str,
}

#[derive(Debug)]
struct RewardModel {
    word_weights: HashMap<String, f32>,
}

fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace(".", " ")
        .replace(",", " ")
        .replace("?", " ")
        .split_whitespace()
        .map(|token| token.to_string())
        .collect()
}

impl RewardModel {
    fn new() -> Self {
        Self {
            word_weights: HashMap::new(),
        }
    }

    // Aprende preferências: palavras em respostas escolhidas ganham peso;
    // palavras em respostas rejeitadas perdem peso.
    fn train_pair(&mut self, pair: &PreferencePair) {
        for token in tokenize(pair.chosen) {
            *self.word_weights.entry(token).or_insert(0.0) += 1.0;
        }

        for token in tokenize(pair.rejected) {
            *self.word_weights.entry(token).or_insert(0.0) -= 1.0;
        }
    }

    // Score simplificado: soma os pesos das palavras da resposta.
    fn score(&self, response: &str) -> f32 {
        tokenize(response)
            .iter()
            .map(|token| self.word_weights.get(token).unwrap_or(&0.0))
            .sum()
    }

    // Best of N: avalia várias respostas e escolhe a de maior score.
    fn best_response<'a>(&self, candidates: &'a [&'a str]) -> Option<&'a str> {
        candidates
            .iter()
            .copied()
            .max_by(|a, b| {
                self.score(a)
                    .partial_cmp(&self.score(b))
                    .unwrap()
            })
    }
}

pub fn run() {
    let preference_data = vec![
        PreferencePair {
            prompt: "What can I do with my teddy bear?",
            chosen: "Take your teddy bear on a picnic in your backyard.",
            rejected: "Do not spend much time with your teddy bear.",
        },
        PreferencePair {
            prompt: "Can I wash my teddy bear?",
            chosen: "Use a gentle hand wash so your teddy bear stays safe.",
            rejected: "Put it in the washer on the strongest mode.",
        },
        PreferencePair {
            prompt: "Suggest a calm activity.",
            chosen: "Watch a cozy movie together with your teddy bear.",
            rejected: "Throw your teddy bear away and do something else.",
        },
    ];

    let mut reward_model = RewardModel::new();

    // Etapa parecida com reward modeling:
    // o modelo aprende sinais de preferência a partir de pares chosen/rejected.
    for pair in &preference_data {
        reward_model.train_pair(pair);
    }

    let prompt = "What can I do with my teddy bear?";

    let candidates = [
        "Do not spend much time with your teddy bear.",
        "Take your teddy bear on a picnic in your backyard.",
        "Put your teddy bear in the washer on the strongest mode.",
        "Watch a cozy movie together with your teddy bear.",
    ];

    println!("Prompt: {}\n", prompt);

    println!("Scores das respostas candidatas:");
    for response in &candidates {
        println!("score={:>5.1} | {}", reward_model.score(response), response);
    }

    if let Some(best) = reward_model.best_response(&candidates) {
        println!("\nBest of N escolheu:");
        println!("{}", best);
    }

    println!("\nPesos aprendidos:");
    let mut weights: Vec<_> = reward_model.word_weights.iter().collect();
    weights.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap());

    for (word, weight) in weights.iter().take(12) {
        println!("{:>10}: {}", word, weight);
    }
}
