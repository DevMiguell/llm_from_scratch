use std::collections::HashMap;

type NextTokenCounts = HashMap<String, usize>;

#[derive(Debug)]
struct BigramModel {
    transitions: HashMap<String, NextTokenCounts>,
}

fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace(".", " .")
        .replace("?", " ?")
        .replace(",", " ,")
        .split_whitespace()
        .map(|token| token.to_string())
        .collect()
}

impl BigramModel {
    fn new() -> Self {
        Self {
            transitions: HashMap::new(),
        }
    }

    // Treinamento simplificado: aprende "qual token costuma vir depois deste".
    fn train(&mut self, text: &str, weight: usize) {
        let mut tokens = vec!["<bos>".to_string()];
        tokens.extend(tokenize(text));
        tokens.push("<eos>".to_string());

        for pair in tokens.windows(2) {
            let current = pair[0].clone();
            let next = pair[1].clone();

            let next_counts = self
                .transitions
                .entry(current)
                .or_insert_with(HashMap::new);

            *next_counts.entry(next).or_insert(0) += weight;
        }
    }

    // Predição de próximo token: escolhe o token mais frequente após o token atual.
    fn predict_next(&self, current: &str) -> Option<String> {
        self.transitions
            .get(current)?
            .iter()
            .max_by_key(|(_, count)| *count)
            .map(|(token, _)| token.clone())
    }

    // Geração autoregressiva: prevê um token, adiciona ao contexto e repete.
    fn generate(&self, max_tokens: usize) -> Vec<String> {
        let mut output = Vec::new();
        let mut current = "<bos>".to_string();

        for _ in 0..max_tokens {
            let Some(next) = self.predict_next(&current) else {
                break;
            };

            if next == "<eos>" {
                break;
            }

            output.push(next.clone());
            current = next;
        }

        output
    }

    fn print_transitions_from(&self, token: &str) {
        println!("Possíveis próximos tokens depois de {:?}:", token);

        if let Some(next_counts) = self.transitions.get(token) {
            let mut items: Vec<_> = next_counts.iter().collect();
            items.sort_by_key(|(_, count)| std::cmp::Reverse(**count));

            for (next, count) in items {
                println!("  {:?} -> {}", next, count);
            }
        } else {
            println!("  nenhum dado");
        }
    }
}

pub fn run() {
    let mut model = BigramModel::new();

    let pretraining_corpus = [
        "a teddy bear is soft",
        "a teddy bear is cute",
        "a teddy bear is reading",
        "the bear is sleeping",
        "the bear is soft",
    ];

    // Pretraining: muitos textos gerais ensinam padrões básicos de linguagem.
    for text in pretraining_corpus {
        model.train(text, 1);
    }

    println!("=== Depois do pretraining ===");
    model.print_transitions_from("bear");

    let generated = model.generate(10);
    println!("Geração: {:?}\n", generated);

    let sft_examples = [
        "can i put my teddy bear in the washer ? no hand wash it",
        "can i wash my teddy bear ? no hand wash it",
        "should i put teddy bear in washer ? no hand wash it",
    ];

    // SFT: exemplos de comportamento desejado recebem peso maior.
    for text in sft_examples {
        model.train(text, 5);
    }

    println!("=== Depois do supervised finetuning ===");
    model.print_transitions_from("washer");

    let generated = model.generate(15);
    println!("Geração: {:?}", generated);
}