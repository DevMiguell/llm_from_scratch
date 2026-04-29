// Tokenização: transforma texto cru em unidades menores que o modelo consegue processar.
fn tokenize(text: &str) -> Vec<String> {
    text
        .to_lowercase()
        .replace(".", " .")
        .replace(",", " ,")
        .split_whitespace()
        .map(|token| token.to_string())
        .collect()
}

fn main() {
    let text = "A cute teddy bear is reading.";

    // Primeiro passo em um modelo de linguagem: texto → tokens.
    let tokens = tokenize(text);

    println!("Texto original: {}", text);
    println!("Tokens: {:?}", tokens);
}