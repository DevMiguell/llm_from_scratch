#[derive(Debug)]
struct GenerationStep {
    step: usize,
    sequence: Vec<String>,
}

fn autoregressive_generate(target: &[&str]) -> Vec<GenerationStep> {
    let mut steps = Vec::new();
    let mut sequence = vec!["<BOS>".to_string()];

    // ARM: adiciona exatamente um token novo por passo.
    for (i, token) in target.iter().enumerate() {
        sequence.push(token.to_string());

        steps.push(GenerationStep {
            step: i + 1,
            sequence: sequence.clone(),
        });
    }

    steps
}

fn masked_diffusion_generate(target: &[&str]) -> Vec<GenerationStep> {
    let mut steps = Vec::new();

    // MDM: começamos com todas as posições mascaradas.
    let mut sequence = vec!["[MASK]".to_string(); target.len()];

    steps.push(GenerationStep {
        step: 0,
        sequence: sequence.clone(),
    });

    // Em cada etapa, o modelo "confia" em algumas posições e desmascara mais tokens.
    let reveal_schedule = vec![
        vec![0, 2],
        vec![1, 3],
        vec![4],
    ];

    for (step, positions) in reveal_schedule.iter().enumerate() {
        for &pos in positions {
            sequence[pos] = target[pos].to_string();
        }

        steps.push(GenerationStep {
            step: step + 1,
            sequence: sequence.clone(),
        });
    }

    steps
}

fn print_steps(title: &str, steps: &[GenerationStep]) {
    println!("{}", title);

    for step in steps {
        println!(
            "step {:>2}: {}",
            step.step,
            step.sequence.join(" ")
        );
    }

    println!();
}

pub fn run() {
    let target = ["A", "teddy", "bear", "is", "reading"];

    let arm_steps = autoregressive_generate(&target);
    let diffusion_steps = masked_diffusion_generate(&target);

    print_steps("=== AutoRegressive Modeling ===", &arm_steps);
    print_steps("=== Masked Diffusion Modeling ===", &diffusion_steps);

    println!("Resumo:");
    println!("ARM usou {} forward passes simulados.", arm_steps.len());
    println!("Diffusion usou {} forward passes simulados.", diffusion_steps.len() - 1);
}