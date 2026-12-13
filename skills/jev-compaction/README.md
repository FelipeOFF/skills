# jev-compaction

Compacta o histórico de um agente pelo Jev, o modelo da [TypeSafe](https://typesafe.ai). Para cada tool call antiga, o Jev diz se a call ainda importa e se o resultado inteiro ainda precisa ficar. O que não importa sai, o resultado que não precisa ficar inteiro vira uma cabeça curta com uma nota, e todo o resto fica literal. Não há resumo, e nada é reescrito.

É o porte em Rust do [fast-jev-compaction](https://github.com/tamaratran/fast-jev-compaction) que roda dentro do Trama, separado do runtime dele e com adaptadores para os formatos de API mais comuns.

## Instalar

```sh
npx skills add FelipeOFF/skills --skill jev-compaction
```

Requisitos:

- Rust 1.90+ com `cargo` (<https://rustup.rs>). A primeira execução de `scripts/jev-compact` compila o binário e o guarda em `~/.cache/jev-compaction/` (ou em `JEV_COMPACT_HOME`). As seguintes só o executam, e uma mudança no código da skill gera um build novo.
- Uma chave da TypeSafe em `TYPESAFE_API_KEY`.

Se preferir o binário no `PATH`:

```sh
cargo install --locked --path <pasta da skill>
```

## Usar

```sh
# O que sairia: decisões por call e estatísticas, sem gerar o transcript.
scripts/jev-compact --plan conversa.json

# O transcript compactado, no mesmo formato da entrada.
scripts/jev-compact conversa.json -o conversa.compactada.json

# Num pipe, só se valer a pena, e sem quebrar o pipe se o Jev falhar.
cat request.json | scripts/jev-compact --min-reduction 0.25 --keep-on-error -q > saida.json
```

A entrada é uma lista de mensagens ou o corpo inteiro de um request com `messages`. O resto do corpo (`model`, `system`, `tools`) volta intacto.

| Formato | Origem |
|---|---|
| `anthropic` | Messages API (`tool_use` / `tool_result`) |
| `openai` | Chat Completions e APIs compatíveis (`tool_calls` / mensagens `tool`) |
| `native` | o formato da lib (`role`, `text`, `toolUses`, `toolResults`) |

O formato é detectado sozinho. `--format` o fixa. Nos formatos de API, só os blocos das calls decididas mudam. Imagens, thinking, `cache_control` e campos extras passam como vieram.

`scripts/jev-compact --help` lista as opções. A [SKILL.md](./SKILL.md) traz a tabela completa, o relatório e exemplos de integração em Python, TypeScript e Rust.

## Como lib

```toml
[dependencies]
jev-compaction = { git = "https://github.com/FelipeOFF/skills", default-features = false }
```

`jev_compaction::compact` recebe as mensagens, quem responde às perguntas (`JevAsker`, com o `JevClient` HTTP pronto) e as opções. `jev_compaction::formats::Transcript` lê e devolve os formatos de API. A feature `cli`, ligada por padrão, só traz o `tokio` para o binário.

## Fidelidade ao original

Os testes em `tests/integration/recorded.rs` reproduzem 5.932 casos gravados da lib TypeScript no commit `e3f262a`: estado, compactação, request e cliente. O porte devolve o mesmo resultado em cada um, inclusive na medida das strings em unidades UTF-16 e na escrita dos números como o JavaScript. A única diferença é que a metade de um par substituto cortado vira U+FFFD. `tests/recording/` explica como regravar os casos.

```sh
cargo test
```

## Licença

MIT. A lib deriva do fast-jev-compaction, de tamaratran e colaboradores, também sob MIT. O aviso original está em [LICENSE-fast-jev-compaction](./LICENSE-fast-jev-compaction).
