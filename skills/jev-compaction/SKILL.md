---
name: jev-compaction
description: Compacta o histórico de um agente pelo Jev, da TypeSafe. Tira as tool calls antigas e trunca os resultados que não importam mais, e todo o resto fica literal, sem resumo. Aceita o transcript da Messages API da Anthropic, da Chat Completions da OpenAI (e APIs compatíveis) ou o formato nativo da lib, solto ou dentro do corpo inteiro de um request. Traz o binário `jev-compact` (Rust, compila na primeira execução), a lib `jev_compaction` e um plugin do Claude Code que troca o resumo do `/compact` e da compactação automática pela compactação do Jev. Use quando a pessoa pedir para compactar, enxugar ou reduzir o contexto, o histórico ou o transcript de um agente, para cortar tokens de uma conversa cheia de tool calls, para pôr compactação num agent loop próprio ou num app com o SDK, ou quando falar em fast-jev-compaction ou em compactar com o Jev.
---

# jev-compaction

Porte em Rust do [fast-jev-compaction](https://github.com/tamaratran/fast-jev-compaction), o mesmo que roda dentro do Trama, empacotado para qualquer agente ou app.

A compactação não reescreve nada:

1. Pareia cada tool call com o resultado dela pelo id. A primeira mensagem e as `--preserve-recent` mais novas ficam fixas.
2. Manda ao Jev o histórico inteiro, com cada resultado trocado por uma nota curta, encolhido em estágios até caber em `--max-state-tokens`.
3. Para cada call que não é fixa, pergunta duas coisas: se a call ainda importa e se o resultado inteiro ainda precisa ficar. Os lotes de perguntas saem em paralelo.
4. Aplica o limiar a cada call. Ou o resultado fica, ou a call fica com o resultado truncado (cabeça de 300 caracteres e uma nota), ou a call e o resultado saem juntos.
5. Nenhum resultado fica sem a call dele. A mensagem que fica vazia sai, e a que nenhuma decisão tocou sai idêntica.

## Antes de usar

- **Onde ela serve:** em transcripts que você controla: um agent loop próprio, um app com o SDK da Anthropic ou da OpenAI, um histórico salvo em JSON. A skill sozinha não compacta a sessão em que você está rodando. No Claude Code, quem faz isso é o plugin desta mesma pasta (seção [No Claude Code](#no-claude-code)). Nos outros harnesses, ela serve como CLI e lib.
- **Custa dinheiro:** cada execução com calls candidatas faz um ou mais requests pagos ao System One da TypeSafe. Transcript sem calls candidatas não faz request.
- **O que sai, sai:** a cópia compactada perde o que foi tirado. Escreva o resultado num arquivo novo e não sobrescreva a entrada sem a pessoa pedir.
- **Chave:** vem de `TYPESAFE_API_KEY`. Nunca peça a chave no chat nem a imprima. Leia-a do gerenciador de segredos do projeto para o ambiente do comando.
- **Rust:** a primeira execução compila o binário e precisa do `cargo` (Rust 1.90+, <https://rustup.rs>). Ela leva um ou dois minutos. As seguintes reaproveitam o binário em `~/.cache/jev-compaction/`.

## Uso

O lançador fica em `scripts/jev-compact`, dentro da pasta desta skill (a pasta deste `SKILL.md`, por exemplo `~/.claude/skills/jev-compaction` ou `.agents/skills/jev-compaction`).

```sh
JEV="<pasta da skill>/scripts/jev-compact"

# 1. Veja o que sairia, sem gerar o transcript: decisões por call e estatísticas.
"$JEV" --plan conversa.json

# 2. Compacte para um arquivo novo.
"$JEV" conversa.json -o conversa.compactada.json

# Pelo stdin, só se valer a pena: abaixo de 25% de redução, devolve a entrada intacta.
cat request.json | "$JEV" --min-reduction 0.25 > request.compactado.json
```

Quando a pessoa pede para compactar um arquivo, rode `--plan` primeiro e mostre o resumo: quantas calls ficam, quantos resultados ficam truncados, quantas calls saem e a redução estimada. Depois gere o arquivo.

O resumo de cada execução vai para o stderr. `-q` o desliga.

## Formatos

A entrada é uma lista de mensagens ou um objeto com `messages`. Um corpo de request inteiro, com `model`, `system`, `tools` e o resto, volta com tudo isso intacto e na mesma ordem. `--format auto`, o padrão, detecta o formato pelo primeiro sinal claro.

| `--format` | Mensagens | Call | Resultado |
|---|---|---|---|
| `anthropic` | Messages API | bloco `tool_use` (`id`) | bloco `tool_result` (`tool_use_id`) |
| `openai` | Chat Completions e APIs compatíveis | item de `tool_calls` (`id`) | mensagem `tool` (`tool_call_id`) |
| `native` | formato da lib, que é o `SessionMessage` do Claude Code: `role`, `text`, `toolUses`, `toolResults` | `toolUses[].tool_use_id` | `toolResults[].tool_use_id` |

Em todos os formatos, a compactação edita as mensagens originais: a que nenhuma decisão tocou sai idêntica, com o `handle` do Claude Code no `native`. Imagens, blocos de thinking, `cache_control` e campos extras passam como vieram. Um resultado truncado vira uma string com a cabeça e a nota `[fast-jev-compaction truncated N chars of this tool result; re-run the tool if needed]`. Mensagens `system` e `developer` da OpenAI nunca mudam. Uma sequência de mensagens `tool` conta como uma mensagem só para `--preserve-recent`.

A Responses API da OpenAI e o JSONL de sessão do Claude Code ainda não são aceitos. Para eles, converta antes para um dos três formatos.

## Opções

| Opção | Padrão | Efeito |
|---|---|---|
| `--goal <texto>` | os 3 últimos prompts | a tarefa em andamento, que o Jev usa para julgar o que importa |
| `--keep-threshold <n>` | 0.5 | probabilidade mínima para manter a call ou o resultado |
| `--preserve-recent <n>` | 6 | mensagens mais novas que nunca mudam (a primeira também fica) |
| `--max-state-tokens <n>` | 25000 | teto do histórico mandado ao Jev; acima dele, falha |
| `--max-request-tokens <n>` | 30000 | teto de cada request (histórico mais um lote de perguntas) |
| `--truncate-head-chars <n>` | 300 | cabeça que fica de um resultado truncado |
| `--min-reduction <0..1>` | 0 | abaixo desta fração de caracteres tirados, devolve a entrada intacta |
| `--model <nome>` | `jev-latest` | modelo do System One (ou `JEV_MODEL`) |
| `--url <url>` | System One da TypeSafe | endpoint (ou `JEV_URL`) |
| `--timeout <s>` | 120 | prazo de cada request; 0 desliga |
| `-o, --output <arquivo>` | stdout | onde escrever o transcript |
| `--report <arquivo\|->` | nenhum | grava o relatório em JSON (`-` é o stderr) |
| `--plan` | | escreve só o relatório no stdout |
| `--patch` | | escreve `{messages, report}`: em `messages`, o índice de cada mensagem da entrada que fica intacta ou a mensagem refeita (para quem guarda a entrada, como o hook) |
| `--keep-on-error` | | se o Jev falhar, devolve a entrada intacta e sai com 0 |
| `--pretty`, `-q` | | JSON indentado; sem resumo no stderr |

Saída: `0` quando compactou ou devolveu a entrada intacta, `1` quando o Jev falhou (chave ausente, recusa, rede, histórico que não cabe), `2` para argumento ou entrada inválida.

O relatório tem `format`, `applied`, `skipped` (`below_min_reduction` ou `error`), `error`, `reductionRatio`, `stats` (mensagens e caracteres antes e depois, calls por destino, requests, ms) e `decisions`. Cada decisão traz `id`, `toolUseId`, `tool`, `keepCall`, `keepResult`, `action` (`keep`, `drop_result`, `drop_call`) e `reason`.

## Num agent loop

Chame o binário antes do request, quando o histórico passar do limite que você escolher. Na falha, siga com o histórico como está, ou caia para outro método. O Trama, por exemplo, cai para a compactação de referência e exige ao menos 25% de redução.

```python
import json, subprocess

def compactar(body: dict, jev: str) -> dict:
    run = subprocess.run(
        [jev, "--keep-on-error", "--min-reduction", "0.25", "-q"],
        input=json.dumps(body), capture_output=True, text=True, check=True,
    )
    return json.loads(run.stdout)
```

```ts
import { execFileSync } from "node:child_process";

const compactar = (body: object, jev: string) =>
  JSON.parse(execFileSync(jev, ["--keep-on-error", "--min-reduction", "0.25", "-q"], {
    input: JSON.stringify(body),
  }).toString());
```

Em Rust, use a lib direto:

```toml
[dependencies]
jev-compaction = { git = "https://github.com/FelipeOFF/skills", default-features = false }
```

```rust
use jev_compaction::formats::Transcript;
use jev_compaction::{compact, CompactOptions, HttpTransport, JevClient, JevClientOptions};

let transcript = Transcript::parse(None, messages)?; // Vec<serde_json::Value>
let client = JevClient::new(
    JevClientOptions { api_key: Some(key), ..Default::default() },
    HttpTransport::default(),
);
let options = CompactOptions::default();
let result = compact(transcript.messages(), &client, &options).await?;
let compacted = transcript.apply(&result, &options)?; // no formato original
```

`JevAsker` deixa trocar quem responde às perguntas (um proxy, um cache, um falso nos testes). `Transport` troca o cliente HTTP.

## No Claude Code

A mesma pasta é um plugin do Claude Code. Os hooks dele chamam o `jev-compact` pelo `$.process.run`, porque o ambiente dos hooks não tem Node nem WebAssembly. O comportamento é o do plugin fast-jev-compaction 0.3.0, com as mesmas opções:

- `session.compact`: no `/compact` e na compactação automática do engine, devolve as mensagens originais, menos o que o Jev mandou tirar. Se o Jev falhar, se faltar a chave, se o histórico não couber ou se a redução ficar abaixo de `minReductionRatio` (25%), volta ao resumo nativo.
- `turn.complete`: pede a compactação quando o contexto passa de `compactAtPercent` (60%). Só em sessão interativa: no app desktop, no `-p` e no SDK, o engine não deixa um hook compactar fora do `/compact`, e o hook não tenta. Ali o mesmo limiar sai de `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE=60` no `env` das settings, e a compactação automática do engine passa pelo Jev.
- `session.start`: compila o binário, se ele ainda não existe, para a primeira compactação não esperar o build.

Instalação e troca do fast-jev-compaction estão no [README](./README.md#no-claude-code).

