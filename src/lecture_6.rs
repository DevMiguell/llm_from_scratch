#[derive(Debug, Clone)]
struct Attempt {
    reasoning: &'static str,
    answer: i32,
}

#[derive(Debug)]
struct EvaluatedAttempt {
    attempt: Attempt,
    reward: f32,
    advantage: f32,
}

fn generate_attempts() -> Vec<Attempt> {
    vec![
        Attempt {
            reasoning: "2026 - 2020 = 6",
            answer: 6,
        },
        Attempt {
            reasoning: "2025 - 2020 = 5",
            answer: 5,
        },
        Attempt {
            reasoning: "O urso nasceu em 2020, então em 2026 tem 6 anos",
            answer: 6,
        },
        Attempt {
            reasoning: "A resposta parece ser 4",
            answer: 4,
        },
    ]
}

// Reward verificável: a resposta final bate com o gabarito?
fn reward(attempt: &Attempt, correct_answer: i32) -> f32 {
    if attempt.answer == correct_answer {
        1.0
    } else {
        0.0
    }
}

// Pass@k simplificado: entre as k primeiras tentativas, alguma acertou?
fn pass_at_k(attempts: &[Attempt], correct_answer: i32, k: usize) -> bool {
    attempts
        .iter()
        .take(k)
        .any(|attempt| attempt.answer == correct_answer)
}

// Ideia inspirada em GRPO:
// compara cada tentativa com a média de reward do grupo.
fn evaluate_group(attempts: Vec<Attempt>, correct_answer: i32) -> Vec<EvaluatedAttempt> {
    let rewards: Vec<f32> = attempts
        .iter()
        .map(|attempt| reward(attempt, correct_answer))
        .collect();

    let avg_reward = rewards.iter().sum::<f32>() / rewards.len() as f32;

    attempts
        .into_iter()
        .zip(rewards)
        .map(|(attempt, reward)| EvaluatedAttempt {
            attempt,
            reward,
            advantage: reward - avg_reward,
        })
        .collect()
}

pub fn run() {
    let question = "O urso nasceu em 2020. Quantos anos ele tem em 2026?";
    let correct_answer = 6;

    let attempts = generate_attempts();

    println!("Pergunta: {}", question);
    println!("Gabarito: {}\n", correct_answer);

    for k in 1..=attempts.len() {
        println!("Pass@{} = {}", k, pass_at_k(&attempts, correct_answer, k));
    }

    println!("\nAvaliação do grupo:");

    let evaluated = evaluate_group(attempts, correct_answer);

    for item in evaluated {
        println!(
            "answer={} | reward={} | advantage={:+.2} | reasoning={}",
            item.attempt.answer,
            item.reward,
            item.advantage,
            item.attempt.reasoning
        );
    }
}