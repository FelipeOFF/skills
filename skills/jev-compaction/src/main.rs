//! `jev-compact`: compacta o transcript de um agente pelo Jev, de um arquivo ou do stdin para o
//! stdout, no mesmo formato em que ele entrou.

use std::fmt::Write as _;
use std::io::{self, Read as _, Write as _};
use std::process::ExitCode;
use std::time::Duration;

use jev_compaction::formats::{Entry, Format, Transcript};
use jev_compaction::{
    CompactOptions, CompactResult, HttpTransport, JevClient, JevClientOptions, compact,
};
use serde_json::{Map, Value};

const USAGE: &str = "\
jev-compact: tira do transcript de um agente as tool calls antigas que o Jev (TypeSafe) diz que
não importam mais, e trunca os resultados que não precisam ficar inteiros. O resto fica literal.

Uso: jev-compact [opções] [ARQUIVO]

Lê o JSON de ARQUIVO (ou do stdin) e escreve o transcript compactado no stdout, no mesmo
formato. A entrada é uma lista de mensagens ou um objeto com `messages` (o corpo de um request
inteiro, com system, tools e o resto, que passam intactos).

Formato:
  --format <auto|native|anthropic|openai>   padrão auto
      native     o formato da lib (role, text, toolUses, toolResults)
      anthropic  Messages API (blocos tool_use e tool_result)
      openai     Chat Completions (tool_calls e mensagens tool)

Compactação (padrões da lib entre parênteses):
  --goal <texto>                a tarefa em andamento (os três últimos prompts)
  --keep-threshold <n>          probabilidade mínima para manter (0.5)
  --preserve-recent <n>         mensagens mais novas que nunca mudam (6)
  --max-state-tokens <n>        teto do histórico mandado ao Jev (25000)
  --max-request-tokens <n>      teto de cada request ao Jev (30000)
  --truncate-head-chars <n>     cabeça que fica de um resultado truncado (300)
  --min-reduction <0..1>        abaixo desta redução, devolve a entrada intacta (0)

Jev:
  --model <nome>                o modelo (JEV_MODEL; jev-latest)
  --url <url>                   o endpoint do System One (JEV_URL)
  --timeout <segundos>          prazo de cada request; 0 desliga (120)
  A chave vem de TYPESAFE_API_KEY.

Saída:
  -o, --output <arquivo>        escreve o transcript no arquivo em vez do stdout
  --report <arquivo|->          grava as decisões e as estatísticas em JSON (- é o stderr)
  --plan                        escreve só o relatório no stdout, sem o transcript
  --patch                       escreve {messages, report} no stdout: em messages, o índice
                                de cada mensagem da entrada que fica intacta ou a mensagem
                                refeita por extenso (para quem guarda a entrada, como um hook)
  --keep-on-error               se o Jev falhar, devolve a entrada intacta e sai com 0
  --pretty                      JSON indentado
  -q, --quiet                   sem o resumo no stderr
  -h, --help | -V, --version

Saída 0: compactou ou devolveu intacto. 1: o Jev falhou. 2: argumento ou entrada inválida.
";

/// O que sai no stdout (ou no `--output`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Emit {
    /// O transcript compactado, no formato da entrada.
    #[default]
    Transcript,
    /// Só o relatório.
    Plan,
    /// As entradas (índice da mensagem intacta ou mensagem refeita) e o relatório.
    Patch,
}

/// Para onde e como sai o resultado.
#[derive(Debug, Default)]
struct Output {
    /// O arquivo do transcript; sem ele, o stdout.
    file: Option<String>,
    /// O arquivo do relatório; `-` é o stderr.
    report: Option<String>,
    emit: Emit,
    pretty: bool,
    quiet: bool,
}

/// Os argumentos da linha de comando.
#[derive(Debug)]
struct Args {
    input: Option<String>,
    format: Option<Format>,
    options: CompactOptions,
    model: Option<String>,
    url: Option<String>,
    timeout: Option<Duration>,
    min_reduction: f64,
    keep_on_error: bool,
    output: Output,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            input: None,
            format: None,
            options: CompactOptions::default(),
            model: None,
            url: None,
            timeout: Some(Duration::from_secs(120)),
            min_reduction: 0.0,
            keep_on_error: false,
            output: Output::default(),
        }
    }
}

#[derive(Debug)]
enum Command {
    Run(Box<Args>),
    Help,
    Version,
}

fn number(flag: &str, value: &str) -> Result<f64, String> {
    value
        .parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or_else(|| format!("{flag} precisa de um número, veio `{value}`"))
}

fn fraction(flag: &str, value: &str) -> Result<f64, String> {
    let x = number(flag, value)?;
    if (0.0..=1.0).contains(&x) {
        Ok(x)
    } else {
        Err(format!("{flag} precisa ficar entre 0 e 1, veio {value}"))
    }
}

fn timeout(value: &str) -> Result<Option<Duration>, String> {
    let seconds = number("--timeout", value)?;
    if seconds == 0.0 {
        return Ok(None);
    }
    Duration::try_from_secs_f64(seconds)
        .map(Some)
        .map_err(|_| format!("--timeout precisa de segundos não negativos, veio {value}"))
}

/// As opções que levam um valor (`--opção valor` ou `--opção=valor`).
const VALUE_FLAGS: &[&str] = &[
    "-o",
    "--output",
    "--format",
    "--goal",
    "--keep-threshold",
    "--preserve-recent",
    "--max-state-tokens",
    "--max-request-tokens",
    "--truncate-head-chars",
    "--min-reduction",
    "--model",
    "--url",
    "--timeout",
    "--report",
];

/// Aplica uma opção com valor aos argumentos.
fn set(args: &mut Args, flag: &str, value: String) -> Result<(), String> {
    let options = &mut args.options;
    match flag {
        "-o" | "--output" => args.output.file = Some(value),
        "--format" => {
            args.format = match value.as_str() {
                "auto" => None,
                name => Some(Format::parse(name).ok_or_else(|| {
                    format!("--format aceita auto, native, anthropic ou openai, veio `{name}`")
                })?),
            };
        }
        "--goal" => options.goal = Some(value),
        "--keep-threshold" => options.keep_threshold = Some(number(flag, &value)?),
        "--preserve-recent" => options.preserve_recent_messages = Some(number(flag, &value)?),
        "--max-state-tokens" => options.max_state_tokens = Some(number(flag, &value)?),
        "--max-request-tokens" => options.max_request_tokens = Some(number(flag, &value)?),
        "--truncate-head-chars" => options.truncate_head_chars = Some(number(flag, &value)?),
        "--min-reduction" => args.min_reduction = fraction(flag, &value)?,
        "--model" => args.model = Some(value),
        "--url" => args.url = Some(value),
        "--timeout" => args.timeout = timeout(&value)?,
        "--report" => args.output.report = Some(value),
        _ => return Err(format!("opção desconhecida: {flag}")),
    }
    Ok(())
}

fn parse_args(raw: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let mut args = Args::default();
    let mut raw = raw.into_iter();
    while let Some(arg) = raw.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "--plan" => args.output.emit = Emit::Plan,
            "--patch" => args.output.emit = Emit::Patch,
            "--keep-on-error" => args.keep_on_error = true,
            "--pretty" => args.output.pretty = true,
            "-q" | "--quiet" => args.output.quiet = true,
            "-" => args.input = None,
            flag if flag.starts_with('-') => {
                let name = flag.split_once('=').map_or(flag, |(name, _)| name);
                if !VALUE_FLAGS.contains(&name) {
                    return Err(format!("opção desconhecida: {name}"));
                }
                let (flag, value) = if let Some((flag, value)) = flag.split_once('=') {
                    (flag.to_owned(), value.to_owned())
                } else {
                    let value = raw
                        .next()
                        .ok_or_else(|| format!("{flag} precisa de um valor"))?;
                    (flag.to_owned(), value)
                };
                set(&mut args, &flag, value)?;
            }
            path => {
                if args.input.is_some() {
                    return Err(format!("mais de um arquivo de entrada: {path}"));
                }
                args.input = Some(path.to_owned());
            }
        }
    }
    args.model = args.model.or_else(|| non_empty_env("JEV_MODEL"));
    args.url = args.url.or_else(|| non_empty_env("JEV_URL"));
    Ok(Command::Run(Box::new(args)))
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// Por que o comando parou: argumento ou entrada inválida (2) ou falha do Jev (1).
#[derive(Debug)]
enum Failure {
    Input(String),
    Jev(String),
}

impl Failure {
    fn code(&self) -> ExitCode {
        match self {
            Self::Input(_) => ExitCode::from(2),
            Self::Jev(_) => ExitCode::from(1),
        }
    }

    fn message(&self) -> &str {
        match self {
            Self::Input(message) | Self::Jev(message) => message,
        }
    }
}

/// Onde as mensagens estavam na entrada: a raiz, ou o `messages` de um objeto.
#[derive(Debug)]
enum Envelope {
    Bare,
    Body(Map<String, Value>),
}

impl Envelope {
    fn split(value: Value) -> Result<(Self, Vec<Value>), Failure> {
        match value {
            Value::Array(messages) => Ok((Self::Bare, messages)),
            Value::Object(mut body) => match body.get_mut("messages") {
                Some(Value::Array(messages)) => {
                    let messages = std::mem::take(messages);
                    Ok((Self::Body(body), messages))
                }
                _ => Err(Failure::Input(
                    "o objeto de entrada não tem uma lista em `messages`".to_owned(),
                )),
            },
            _ => Err(Failure::Input(
                "a entrada precisa ser uma lista de mensagens ou um objeto com `messages`"
                    .to_owned(),
            )),
        }
    }

    fn join(self, messages: Vec<Value>) -> Value {
        match self {
            Self::Bare => Value::Array(messages),
            Self::Body(mut body) => {
                body.insert("messages".to_owned(), Value::Array(messages));
                Value::Object(body)
            }
        }
    }
}

fn read_input(path: Option<&str>) -> Result<String, Failure> {
    let mut text = String::new();
    let read = match path {
        Some(path) => std::fs::File::open(path).and_then(|mut file| file.read_to_string(&mut text)),
        None => io::stdin().read_to_string(&mut text),
    };
    read.map_err(|error| {
        Failure::Input(format!(
            "não consegui ler {}: {error}",
            path.unwrap_or("o stdin")
        ))
    })?;
    Ok(text)
}

fn client(args: &Args) -> Result<JevClient<HttpTransport>, Failure> {
    let mut builder = reqwest::Client::builder();
    if let Some(timeout) = args.timeout {
        builder = builder.timeout(timeout);
    }
    let http = builder
        .build()
        .map_err(|error| Failure::Jev(format!("não consegui montar o cliente HTTP: {error}")))?;
    let options = JevClientOptions {
        api_key: non_empty_env("TYPESAFE_API_KEY"),
        model: args.model.clone(),
        base_url: args.url.clone(),
    };
    Ok(JevClient::new(options, HttpTransport::new(http)))
}

/// O relatório de uma execução: as decisões por call, com o `tool_use_id`, e as estatísticas.
fn report(
    transcript: &Transcript,
    args: &Args,
    result: Option<&CompactResult>,
    skipped: Option<&str>,
    error: Option<&str>,
) -> Value {
    let mut out = Map::new();
    out.insert("format".to_owned(), transcript.format().as_str().into());
    out.insert(
        "applied".to_owned(),
        (skipped.is_none() && error.is_none()).into(),
    );
    out.insert(
        "skipped".to_owned(),
        skipped.map_or(Value::Null, Value::from),
    );
    out.insert("error".to_owned(), error.map_or(Value::Null, Value::from));
    if let Some(result) = result {
        let ids = transcript.tool_use_ids(&args.options);
        let decisions = result
            .decisions
            .iter()
            .map(|decision| {
                let mut value = serde_json::to_value(decision).unwrap_or(Value::Null);
                if let (Some(object), Some(id)) = (value.as_object_mut(), ids.get(&decision.id)) {
                    object.insert("toolUseId".to_owned(), Value::from(id.as_str()));
                }
                value
            })
            .collect();
        out.insert("reductionRatio".to_owned(), result.reduction_ratio().into());
        out.insert(
            "stats".to_owned(),
            serde_json::to_value(&result.stats).unwrap_or(Value::Null),
        );
        out.insert("decisions".to_owned(), Value::Array(decisions));
    }
    Value::Object(out)
}

fn summary(format: Format, result: &CompactResult, skipped: Option<&str>) -> String {
    let stats = &result.stats;
    let percent = result.reduction_ratio() * 100.0;
    let mut line = format!(
        "jev-compact: {} calls em {} ({} fixas): {} mantidas, {} resultados truncados, {} removidas; {percent:.0}% dos caracteres saíram em {} request(s), {} ms",
        stats.calls,
        format.as_str(),
        stats.pinned,
        stats.kept,
        stats.results_dropped,
        stats.calls_dropped,
        stats.requests,
        stats.ms
    );
    if let Some(reason) = skipped {
        let _ = write!(line, "; {reason}: transcript devolvido intacto");
    }
    line
}

fn to_json(value: &Value, pretty: bool) -> String {
    let text = if pretty {
        serde_json::to_string_pretty(value)
    } else {
        serde_json::to_string(value)
    };
    // Um `Value` sempre serializa.
    text.unwrap_or_default()
}

fn write_to(target: Option<&str>, text: &str) -> Result<(), Failure> {
    let result = match target {
        None => {
            let mut stdout = io::stdout().lock();
            stdout
                .write_all(text.as_bytes())
                .and_then(|()| stdout.write_all(b"\n"))
                .and_then(|()| stdout.flush())
        }
        Some("-") => {
            let mut stderr = io::stderr().lock();
            stderr
                .write_all(text.as_bytes())
                .and_then(|()| stderr.write_all(b"\n"))
        }
        Some(path) => std::fs::write(path, format!("{text}\n")),
    };
    result.map_err(|error| {
        Failure::Input(format!(
            "não consegui escrever em {}: {error}",
            target.unwrap_or("o stdout")
        ))
    })
}

fn note(args: &Args, line: &str) {
    if !args.output.quiet {
        let _ = writeln!(io::stderr(), "{line}");
    }
}

/// Todas as mensagens da entrada, intactas.
fn untouched(transcript: &Transcript) -> Vec<Entry> {
    (0..transcript.original().len()).map(Entry::Same).collect()
}

/// As entradas como a saída `--patch` as escreve: o índice ou a mensagem refeita.
fn patch_value(entries: Vec<Entry>) -> Value {
    Value::Array(
        entries
            .into_iter()
            .map(|entry| match entry {
                Entry::Same(index) => Value::from(index),
                Entry::Rebuilt(message) => message,
            })
            .collect(),
    )
}

/// O que sai no fim, pelo `Emit`, e o relatório à parte.
fn emit(
    args: &Args,
    envelope: Envelope,
    transcript: &Transcript,
    entries: Vec<Entry>,
    report: Value,
) -> Result<(), Failure> {
    if let Some(target) = &args.output.report {
        write_to(Some(target), &to_json(&report, args.output.pretty))?;
    }
    let main = match args.output.emit {
        Emit::Plan => report,
        Emit::Patch => {
            let mut out = Map::new();
            out.insert("messages".to_owned(), patch_value(entries));
            out.insert("report".to_owned(), report);
            Value::Object(out)
        }
        Emit::Transcript => {
            let messages = entries
                .into_iter()
                .map(|entry| match entry {
                    Entry::Same(index) => transcript.original()[index].clone(),
                    Entry::Rebuilt(message) => message,
                })
                .collect();
            envelope.join(messages)
        }
    };
    write_to(
        args.output.file.as_deref(),
        &to_json(&main, args.output.pretty),
    )
}

async fn execute(args: &Args) -> Result<(), Failure> {
    let text = read_input(args.input.as_deref())?;
    let input: Value = serde_json::from_str(&text)
        .map_err(|error| Failure::Input(format!("a entrada não é um JSON válido: {error}")))?;
    let (envelope, messages) = Envelope::split(input)?;
    let transcript = Transcript::parse(args.format, messages)
        .map_err(|error| Failure::Input(error.to_string()))?;
    let client = client(args)?;
    let result = match compact(transcript.messages(), &client, &args.options).await {
        Ok(result) => result,
        Err(error) if args.keep_on_error => {
            let message = error.to_string();
            note(
                args,
                &format!("jev-compact: {message}; transcript devolvido intacto"),
            );
            let report = report(&transcript, args, None, Some("error"), Some(&message));
            return emit(args, envelope, &transcript, untouched(&transcript), report);
        }
        Err(error) => return Err(Failure::Jev(error.to_string())),
    };
    let ratio = result.reduction_ratio();
    let skipped = (ratio < args.min_reduction).then(|| {
        format!(
            "redução de {:.0}% abaixo do mínimo de {:.0}%",
            ratio * 100.0,
            args.min_reduction * 100.0
        )
    });
    let entries = if skipped.is_some() {
        untouched(&transcript)
    } else {
        transcript.entries(&result, &args.options)
    };
    note(
        args,
        &summary(transcript.format(), &result, skipped.as_deref()),
    );
    let report = report(
        &transcript,
        args,
        Some(&result),
        skipped.as_ref().map(|_| "below_min_reduction"),
        None,
    );
    emit(args, envelope, &transcript, entries, report)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args = match parse_args(std::env::args().skip(1)) {
        Ok(Command::Run(args)) => args,
        Ok(Command::Help) => {
            let _ = io::stdout().write_all(USAGE.as_bytes());
            return ExitCode::SUCCESS;
        }
        Ok(Command::Version) => {
            let _ = writeln!(io::stdout(), "jev-compact {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            let _ = writeln!(
                io::stderr(),
                "jev-compact: {message}\nUse --help para ver as opções."
            );
            return ExitCode::from(2);
        }
    };
    match execute(&args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            let _ = writeln!(io::stderr(), "jev-compact: {}", failure.message());
            failure.code()
        }
    }
}
