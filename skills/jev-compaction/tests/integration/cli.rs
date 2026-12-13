//! O binário `jev-compact` de ponta a ponta, contra um System One falso em `127.0.0.1`: a
//! entrada pelo stdin, o transcript no mesmo formato, o relatório e os códigos de saída. Nenhum
//! request vai para a `TypeSafe`.

// Testes ficam fora da cobertura; falhas de asserção encerram o teste.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stderr)]

use std::io::Write as _;
use std::process::{Command, Stdio};

use serde_json::{Map, Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Lê um request inteiro (cabeçalho e corpo pelo `content-length`) e devolve o corpo.
async fn read_body(stream: &mut TcpStream) -> Value {
    let mut raw = Vec::new();
    let mut chunk = [0_u8; 4096];
    let head_end = loop {
        let read = stream.read(&mut chunk).await.unwrap();
        raw.extend_from_slice(&chunk[..read]);
        if let Some(at) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break at + 4;
        }
    };
    let head = String::from_utf8_lossy(&raw[..head_end]).to_ascii_lowercase();
    let length: usize = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length: "))
        .map_or(0, |value| value.trim().parse().unwrap());
    while raw.len() < head_end + length {
        let read = stream.read(&mut chunk).await.unwrap();
        raw.extend_from_slice(&chunk[..read]);
    }
    serde_json::from_slice(&raw[head_end..head_end + length]).unwrap()
}

/// Um System One que responde `noul` 0,9 às perguntas `call_*` e 0,1 às `result_*`: todo
/// resultado candidato sai truncado.
async fn serve() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/v1/systemone", listener.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            let body = read_body(&mut stream).await;
            let answers: Map<String, Value> = body["questions"]
                .as_object()
                .unwrap()
                .keys()
                .map(|name| {
                    let noul = if name.starts_with("call_") { 0.9 } else { 0.1 };
                    (name.clone(), json!({ "type": "noul", "noul": noul }))
                })
                .collect();
            let text = json!({ "answers": answers }).to_string();
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{text}",
                text.len()
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        }
    });
    url
}

/// Uma porta que ninguém escuta.
async fn closed_url() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/v1/systemone", listener.local_addr().unwrap());
    drop(listener);
    url
}

#[derive(Debug)]
struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Run {
    fn json(&self) -> Value {
        serde_json::from_str(&self.stdout).unwrap()
    }
}

/// Roda o binário fora do runtime, para o servidor falso seguir respondendo.
async fn run(args: &[&str], stdin: &str) -> Run {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    let stdin = stdin.to_owned();
    tokio::task::spawn_blocking(move || {
        let mut child = Command::new(env!("CARGO_BIN_EXE_jev-compact"))
            .args(&args)
            .env("TYPESAFE_API_KEY", "test-key")
            .env_remove("JEV_URL")
            .env_remove("JEV_MODEL")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // O processo pode sair antes de ler a entrada (argumento inválido): o pipe fechado não
        // é falha do teste.
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        let output = child.wait_with_output().unwrap();
        Run {
            code: output.status.code().unwrap(),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    })
    .await
    .unwrap()
}

/// O corpo de um request da Messages API, com um resultado longo para truncar.
fn request_body() -> Value {
    json!({
        "model": "claude-x",
        "system": "You are a coding agent.",
        "max_tokens": 1024,
        "messages": [
            { "role": "user", "content": "Fix the failing test." },
            { "role": "assistant", "content": [
                { "type": "tool_use", "id": "toolu_a", "name": "Read", "input": { "file_path": "src/a.ts" } }
            ] },
            { "role": "user", "content": [
                { "type": "tool_result", "tool_use_id": "toolu_a", "content": "export const a = 1;\n".repeat(50) }
            ] },
            { "role": "assistant", "content": [{ "type": "text", "text": "a.ts is fine." }] },
            { "role": "user", "content": "go ahead" }
        ]
    })
}

#[tokio::test(flavor = "current_thread")]
async fn a_request_body_comes_back_compacted_with_the_rest_intact() {
    let url = serve().await;
    let input = request_body();

    let run = run(&["--url", &url, "--preserve-recent=1"], &input.to_string()).await;

    assert_eq!(run.code, 0, "{}", run.stderr);
    let out = run.json();
    assert_eq!(out["model"], input["model"]);
    assert_eq!(out["system"], input["system"]);
    assert_eq!(out["max_tokens"], input["max_tokens"]);
    let keys: Vec<&String> = out.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["model", "system", "max_tokens", "messages"]);
    let messages = out["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 5);
    let result = messages[2]["content"][0]["content"].as_str().unwrap();
    assert!(result.ends_with("re-run the tool if needed]"), "{result}");
    assert!(
        run.stderr.contains("1 resultados truncados"),
        "{}",
        run.stderr
    );
}

#[tokio::test(flavor = "current_thread")]
async fn plan_writes_only_the_report_with_the_tool_use_ids() {
    let url = serve().await;

    let run = run(
        &["--url", &url, "--preserve-recent", "1", "--plan", "-q"],
        &request_body().to_string(),
    )
    .await;

    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stderr.is_empty());
    let report = run.json();
    assert_eq!(report["format"], "anthropic");
    assert_eq!(report["applied"], true);
    assert_eq!(report["decisions"][0]["toolUseId"], "toolu_a");
    assert_eq!(report["decisions"][0]["action"], "drop_result");
    assert_eq!(report["stats"]["requests"], 1);
}

#[tokio::test(flavor = "current_thread")]
async fn below_the_minimum_reduction_the_input_comes_back_untouched() {
    let url = serve().await;
    let input = request_body();

    let run = run(
        &[
            "--url",
            &url,
            "--preserve-recent=1",
            "--min-reduction=0.99",
            "--report=-",
        ],
        &input.to_string(),
    )
    .await;

    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.json(), input);
    assert!(
        run.stderr.contains("\"skipped\":\"below_min_reduction\""),
        "{}",
        run.stderr
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_jev_failure_exits_1_unless_the_input_may_pass_through() {
    let url = closed_url().await;
    let input = request_body();

    let failed = run(&["--url", &url, "--preserve-recent=1"], &input.to_string()).await;
    assert_eq!(failed.code, 1);
    assert!(failed.stdout.is_empty());
    assert!(
        failed.stderr.contains("falha ao falar com o Jev"),
        "{}",
        failed.stderr
    );

    let kept = run(
        &["--url", &url, "--preserve-recent=1", "--keep-on-error"],
        &input.to_string(),
    )
    .await;
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert_eq!(kept.json(), input);
}

#[tokio::test(flavor = "current_thread")]
async fn without_candidate_calls_no_key_or_request_is_needed() {
    let url = closed_url().await;
    let input = json!([{ "role": "user", "content": "hi" }]);

    let run = run(&["--url", &url], &input.to_string()).await;

    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.json(), input);
}

#[tokio::test(flavor = "current_thread")]
async fn bad_arguments_and_bad_input_exit_2() {
    let unknown = run(&["--nope"], "[]").await;
    assert_eq!(unknown.code, 2);
    assert!(unknown.stderr.contains("opção desconhecida"));

    let threshold = run(&["--keep-threshold", "muito"], "[]").await;
    assert_eq!(threshold.code, 2);

    let not_json = run(&[], "{").await;
    assert_eq!(not_json.code, 2);
    assert!(not_json.stderr.contains("não é um JSON válido"));

    let no_messages = run(&[], "{\"model\":\"x\"}").await;
    assert_eq!(no_messages.code, 2);
}

#[tokio::test(flavor = "current_thread")]
async fn patch_names_the_untouched_messages_by_index() {
    let url = serve().await;
    let input = request_body();

    let run = run(
        &["--url", &url, "--preserve-recent=1", "--patch", "-q"],
        &input.to_string(),
    )
    .await;

    assert_eq!(run.code, 0, "{}", run.stderr);
    let out = run.json();
    let messages = out["messages"].as_array().unwrap();
    assert_eq!(messages[0], 0);
    assert_eq!(messages[1], 1);
    assert!(
        messages[2]["content"][0]["content"]
            .as_str()
            .unwrap()
            .ends_with("re-run the tool if needed]")
    );
    assert_eq!(messages[3], 3);
    assert_eq!(messages[4], 4);
    assert_eq!(out["report"]["applied"], true);
    assert_eq!(out["report"]["decisions"][0]["toolUseId"], "toolu_a");
}

#[tokio::test(flavor = "current_thread")]
async fn a_patch_that_changes_nothing_lists_every_index() {
    let url = closed_url().await;
    let input = request_body();

    let skipped = run(
        &[
            "--url",
            &url,
            "--preserve-recent=1",
            "--patch",
            "--keep-on-error",
            "-q",
        ],
        &input.to_string(),
    )
    .await;

    assert_eq!(skipped.code, 0, "{}", skipped.stderr);
    let out = skipped.json();
    assert_eq!(out["messages"], json!([0, 1, 2, 3, 4]));
    assert_eq!(out["report"]["skipped"], "error");
    assert_eq!(out["report"]["applied"], false);
}
