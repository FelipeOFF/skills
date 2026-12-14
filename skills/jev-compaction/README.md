# jev-compaction

Compacta o histórico de um agente pelo Jev, o modelo da [TypeSafe](https://typesafe.ai). Para cada tool call antiga, o Jev diz se a call ainda importa e se o resultado inteiro ainda precisa ficar. O que não importa sai, o resultado que não precisa ficar inteiro vira uma cabeça curta com uma nota, e todo o resto fica literal. Não há resumo, e nada é reescrito.

É o porte em Rust do [fast-jev-compaction](https://github.com/tamaratran/fast-jev-compaction) que roda dentro do Trama, separado do runtime dele e com adaptadores para os formatos de API mais comuns.

## Instalar

Escolha pelo lugar onde vai usar:

| Onde | O que entra | Seção |
|---|---|---|
| Claude Code | o plugin, que troca o resumo do `/compact` e da compactação automática, e a skill | [No Claude Code](#no-claude-code) |
| Codex, Cursor, OpenCode e outros agentes | a skill e o `jev-compact` | [Em outros agentes](#em-outros-agentes) |
| Seu programa ou o terminal | o binário ou a lib Rust | [Só o binário](#só-o-binário) e [Como lib](#como-lib) |

Em todos os casos:

- Rust 1.90+ com `cargo` (<https://rustup.rs>). A primeira execução compila o binário (cerca de dois minutos) e o guarda em `~/.cache/jev-compaction/`, ou em `JEV_COMPACT_HOME`. As seguintes só o executam, e uma atualização do código gera um build novo.
- Uma chave da TypeSafe em `TYPESAFE_API_KEY`.

### No Claude Code

**1. Ligue os hooks de função.** Eles ainda são early access. Ponha a variável no `env` do `~/.claude/settings.json`:

```json
{
  "env": { "CLAUDE_CODE_ENABLE_FUNCTION_HOOKS": "1" }
}
```

Ou exporte no shell antes de abrir o Claude Code: `export CLAUDE_CODE_ENABLE_FUNCTION_HOOKS=1`. Depois, feche e abra o Claude Code.

**2. Instale.** Os dois jeitos gravam a mesma instalação, no escopo do usuário.

Dentro do Claude Code, com o programa aberto, digite no prompt:

```text
/plugin marketplace add FelipeOFF/skills
/plugin install jev-compaction@felipeoff-skills
/reload-plugins
```

O `/reload-plugins` liga o plugin na sessão aberta. No Claude Code 2.1.275 ou mais novo, os dois primeiros comandos viram um: `/plugin install jev-compaction --marketplace FelipeOFF/skills`. O `/plugin` sem argumento abre a tela de plugins, e a aba Installed mostra o que está instalado.

Fora do Claude Code, no terminal:

```sh
claude plugin marketplace add FelipeOFF/skills
claude plugin install jev-compaction@felipeoff-skills
claude plugin list
```

Vale a partir da próxima sessão que você abrir.

**3. A chave.** O plugin a procura na opção `apiKey`, em `TYPESAFE_API_KEY` no ambiente e no `env` das settings, nessa ordem.

#### Opções

São as do fast-jev-compaction, com os mesmos nomes e padrões:

| Opção | Padrão | Efeito |
|---|---:|---|
| `keepThreshold` | `0.5` | probabilidade mínima para manter a call ou o resultado |
| `preserveRecentMessages` | `6` | mensagens mais novas que nunca mudam |
| `compactAtPercent` | `60` | percentual do contexto que dispara a compactação automática |
| `minReductionRatio` | `0.25` | abaixo desta redução, fica o resumo nativo |
| `maxStateTokens` | `25000` | teto do histórico mandado ao Jev |
| `maxRequestTokens` | `30000` | teto de cada request ao Jev |
| `truncateHeadChars` | `300` | cabeça que fica de um resultado truncado |
| `model` | `jev-latest` | modelo do Jev |
| `apiKey` | | a chave da TypeSafe, guardada como segredo |

Dentro do Claude Code: `/plugin configure jev-compaction@felipeoff-skills`.

Fora, no terminal:

```sh
# Mostra as opções e quais estão definidas.
claude plugin configure jev-compaction@felipeoff-skills

# Grava valores; as opções que ficam de fora mantêm o valor.
echo '{"compactAtPercent": "70", "keepThreshold": "0.4"}' \
  | claude plugin configure jev-compaction@felipeoff-skills --values-stdin

# Ou já na instalação.
claude plugin install jev-compaction@felipeoff-skills --config compactAtPercent=70
```

Reinicie o Claude Code depois de mudar uma opção.

#### Atualizar

Dentro do Claude Code: `/plugin`, aba Installed. Fora, no terminal:

```sh
claude plugin marketplace update felipeoff-skills
claude plugin update jev-compaction@felipeoff-skills
```

A atualização vale depois de reiniciar o Claude Code. O build novo do binário roda na primeira sessão.

#### Trocar o fast-jev-compaction

Os dois respondem ao mesmo `session.compact`; deixe só um ligado.

Dentro do Claude Code:

```text
/plugin disable fast-jev-compaction@fast-jev-compaction
/plugin install jev-compaction@felipeoff-skills
/reload-plugins
```

Fora, no terminal:

```sh
claude plugin disable fast-jev-compaction@fast-jev-compaction
claude plugin install jev-compaction@felipeoff-skills
```

Se você mudou opções do fast-jev-compaction, repita no `jev-compaction@felipeoff-skills`: elas ficam guardadas por plugin. Para voltar, desligue o `jev-compaction@felipeoff-skills` e ligue o `fast-jev-compaction@fast-jev-compaction`, com `/plugin disable` e `/plugin enable` dentro ou com `claude plugin disable` e `claude plugin enable` fora.

#### O que ele faz

| Hook | Efeito |
|---|---|
| `session.compact` | No `/compact` e na compactação automática do engine, devolve as mensagens originais, menos o que o Jev mandou tirar, sem resumo. Volta ao resumo nativo se o Jev falhar, se faltar a chave, se o histórico não couber ou se a redução ficar abaixo de `minReductionRatio`. |
| `turn.complete` | Pede a compactação quando o contexto passa de `compactAtPercent`. Só em sessão interativa: no app desktop, no `claude -p` e no SDK, o engine recusa a compactação pedida por um hook, e o hook fica quieto. Para o mesmo limiar ali, veja [No app desktop e no SDK](#no-app-desktop-e-no-sdk). |
| `session.start` | Compila o binário se ele ainda não existe. Se a primeira compactação chegar antes do fim do build, ela espera. |

#### No app desktop e no SDK

O app desktop roda o Claude Code pelo SDK, sem sessão interativa, como o `claude -p`. Ali o `turn.complete` não pede a compactação, mas a compactação automática do engine passa pelo `session.compact` e é feita pelo Jev do mesmo jeito. Para ela começar no mesmo ponto que na CLI, ponha o limiar do engine no `env` do `~/.claude/settings.json`, com o mesmo valor de `compactAtPercent`:

```json
{
  "env": { "CLAUDE_AUTOCOMPACT_PCT_OVERRIDE": "60" }
}
```

A variável vale também na CLI: o engine compacta aos 60% antes do `turn.complete` pedir, sempre pelo Jev. Vale a partir da próxima sessão.

O hook manda o transcript ao `jev-compact` pelo stdin e recebe só o patch (`--patch`): o índice de cada mensagem que fica intacta e as mensagens refeitas. A mensagem intacta volta como o objeto do engine, com o `handle`, e o Claude Code a mantém inteira, com imagens e thinking. O patch fica muito abaixo do limite de 4 MiB da saída do `$.process.run`.

### Em outros agentes

Fora do Claude Code, a pasta entra como skill pelo [`skills`](https://github.com/vercel-labs/skills):

```sh
# No projeto atual, escolhendo os agentes na hora.
npx skills add FelipeOFF/skills --skill jev-compaction

# Global, em agentes específicos, sem perguntas.
npx skills add FelipeOFF/skills --skill jev-compaction --global -a codex -a cursor -y
```

O agente usa a skill quando você pede para compactar um transcript, e ela chama o `scripts/jev-compact`. A skill não troca o contexto da sessão em andamento: isso só o plugin do Claude Code faz. No Claude Code, o `npx skills add` instala só a skill, sem o plugin.

### Só o binário

Para chamar o `jev-compact` do seu programa ou do terminal sem um agente, rode o lançador da pasta (`scripts/jev-compact`), que compila na primeira vez, ou instale o binário no `PATH`:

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
