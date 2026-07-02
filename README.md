# LLM From Scratch 🦀

Implementação em **Rust**, do zero (sem frameworks de ML), dos principais conceitos por trás dos Large Language Models — feita enquanto eu acompanhava o curso **CME295 (Stanford, Fall 2025)**.

A ideia é simples: em vez de só assistir às aulas, eu recriei cada conceito em código puro para entender de verdade o que acontece "por baixo do capô" de modelos como o GPT.

## O que tem aqui

Cada lecture é um módulo independente que implementa uma peça do quebra-cabeça:

| Lecture | Conceito |
|---|---|
| 1 | Tokenização — de texto cru a tokens |
| 2 | Embeddings + positional encoding |
| 3 | Logits, probabilidades e amostragem do próximo token |
| 4 | Modelo bigram (treino e geração de texto simplificados) |
| 5 | Reward model — preferências (chosen vs. rejected) para RLHF |
| 6 | Reasoning com recompensa e vantagem (estilo GRPO) |
| 7 | RAG e tool calling (retrieval simplificado) |
| 8 | LLM-as-judge — avaliação automática de respostas |
| 9 | Geração autoregressiva vs. diffusion (masked diffusion) |

Tudo escrito com estruturas de dados simples (`HashMap`, `Vec`, structs) para deixar a lógica de cada técnica bem explícita — sem tensores, sem magia, só o algoritmo.

## Como rodar

```bash
cargo run -- 1   # ou l1, lecture_1
cargo run -- 2
...
cargo run -- 9
```

## Por que fiz isso

Estudar teoria de LLMs é uma coisa; implementar cada peça — tokenizador, atenção posicional, reward model, GRPO, RAG — é outra bem diferente. Este projeto é meu registro desse processo de aprendizado, construindo do zero para fixar o que realmente importa em cada etapa do pipeline de um LLM moderno.
