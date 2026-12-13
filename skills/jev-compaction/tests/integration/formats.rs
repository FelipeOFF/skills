//! Os adaptadores de formato: a visão da lib que cada um monta e as decisões aplicadas no formato
//! original, com um Jev falso que responde por nome de pergunta.

// Testes ficam fora da cobertura; falhas de asserção encerram o teste.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stderr)]

use std::collections::HashMap;

use jev_compaction::formats::{Entry, Format, FormatError, Transcript, detect};
use jev_compaction::{
    CallAction, CompactOptions, CompactionState, JevAsker, JevError, JevQuestions, JevResponse,
    compact,
};
use serde_json::{Map, Value, json};

/// Responde cada pergunta pelo nome (`call_t1`, `result_t1`, …); a que falta fica em 1.
struct Scripted(HashMap<&'static str, f64>);

impl JevAsker for Scripted {
    async fn ask(
        &self,
        _state: &CompactionState,
        questions: &JevQuestions,
    ) -> Result<JevResponse, JevError> {
        let answers: Map<String, Value> = questions
            .keys()
            .map(|name| {
                let noul = self.0.get(name.as_str()).copied().unwrap_or(1.0);
                (name.clone(), json!({ "type": "noul", "noul": noul }))
            })
            .collect();
        Ok(JevResponse::from_answers(answers))
    }
}

/// t1 perde o resultado, t2 e t3 saem inteiras.
fn verdicts() -> Scripted {
    Scripted(HashMap::from([
        ("call_t1", 0.9),
        ("result_t1", 0.1),
        ("call_t2", 0.1),
        ("result_t2", 0.1),
        ("call_t3", 0.2),
        ("result_t3", 0.2),
    ]))
}

fn options() -> CompactOptions {
    CompactOptions {
        preserve_recent_messages: Some(1.0),
        ..CompactOptions::default()
    }
}

fn long_output() -> String {
    "export const a = 1;\n".repeat(50)
}

fn messages(value: Value) -> Vec<Value> {
    value.as_array().unwrap().clone()
}

async fn compacted(format: Option<Format>, input: &[Value]) -> (Transcript, Vec<Value>) {
    let transcript = Transcript::parse(format, input.to_vec()).unwrap();
    let result = compact(transcript.messages(), &verdicts(), &options())
        .await
        .unwrap();
    let out = transcript.apply(&result, &options()).unwrap();
    (transcript, out)
}

fn anthropic() -> Vec<Value> {
    messages(json!([
        { "role": "user", "content": "Fix the failing test." },
        { "role": "assistant", "content": [
            { "type": "thinking", "thinking": "look first", "signature": "sig" },
            { "type": "text", "text": "Let me look." },
            { "type": "tool_use", "id": "toolu_a", "name": "Read", "input": { "file_path": "src/a.ts" } },
            { "type": "tool_use", "id": "toolu_b", "name": "Grep", "input": { "pattern": "a" } }
        ] },
        { "role": "user", "content": [
            { "type": "tool_result", "tool_use_id": "toolu_a", "content": long_output(),
              "cache_control": { "type": "ephemeral" } },
            { "type": "tool_result", "tool_use_id": "toolu_b", "content": [
                { "type": "text", "text": "src/a.ts:1" },
                { "type": "image", "source": { "type": "base64", "media_type": "image/png", "data": "AA==" } }
            ] }
        ] },
        { "role": "assistant", "content": [
            { "type": "thinking", "thinking": "run it", "signature": "sig2" },
            { "type": "tool_use", "id": "toolu_c", "name": "Bash", "input": { "command": "npm test" } }
        ] },
        { "role": "user", "content": [
            { "type": "tool_result", "tool_use_id": "toolu_c", "content": "ok", "is_error": false }
        ] },
        { "role": "assistant", "content": [{ "type": "text", "text": "Done." }] },
        { "role": "user", "content": "thanks" }
    ]))
}

#[tokio::test(flavor = "current_thread")]
async fn anthropic_blocks_are_edited_in_place() {
    let input = anthropic();
    let (transcript, out) = compacted(None, &input).await;

    assert_eq!(transcript.format(), Format::Anthropic);
    assert_eq!(transcript.messages().len(), 7);
    assert_eq!(transcript.messages()[1].text, "Let me look.");
    assert_eq!(
        transcript.messages()[2].tool_results.as_ref().unwrap()[1].text,
        "src/a.ts:1\n[image]"
    );

    // As mensagens 3 e 4 só tinham a call removida (e thinking): saem.
    assert_eq!(out.len(), 5);
    assert_eq!(out[0], input[0]);
    let blocks = out[1]["content"].as_array().unwrap();
    assert_eq!(blocks.len(), 3, "thinking, texto e a call que fica");
    assert_eq!(blocks[0]["type"], "thinking");
    assert_eq!(blocks[2]["id"], "toolu_a");
    let results = out[2]["content"].as_array().unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["tool_use_id"], "toolu_a");
    assert_eq!(results[0]["cache_control"], json!({ "type": "ephemeral" }));
    let text = results[0]["content"].as_str().unwrap();
    assert!(text.starts_with("export const a = 1;"));
    assert!(text.ends_with(
        "[fast-jev-compaction truncated 700 chars of this tool result; re-run the tool if needed]"
    ));
    assert_eq!(out[3], input[5]);
    assert_eq!(out[4], input[6]);
}

fn openai() -> Vec<Value> {
    let call = |id: &str, name: &str, arguments: &str| json!({ "id": id, "type": "function", "function": { "name": name, "arguments": arguments } });
    messages(json!([
        { "role": "system", "content": "You are a coding agent." },
        { "role": "user", "content": "Fix the failing test." },
        { "role": "assistant", "content": null, "tool_calls": [
            call("call_a", "read", "{\"path\":\"src/a.ts\"}"),
            call("call_b", "grep", "not json")
        ] },
        { "role": "tool", "tool_call_id": "call_a", "content": long_output() },
        { "role": "tool", "tool_call_id": "call_b", "content": [{ "type": "text", "text": "src/a.ts:1" }] },
        { "role": "assistant", "content": "", "tool_calls": [call("call_c", "bash", "{\"command\":\"npm test\"}")] },
        { "role": "tool", "tool_call_id": "call_c", "content": "ok" },
        { "role": "assistant", "content": "Done." },
        { "role": "user", "content": "thanks" }
    ]))
}

#[tokio::test(flavor = "current_thread")]
async fn openai_tool_calls_and_tool_messages_are_edited_in_place() {
    let input = openai();
    let (transcript, out) = compacted(None, &input).await;

    assert_eq!(transcript.format(), Format::OpenAi);
    // O system fica fora da visão e os dois resultados seguidos viram uma mensagem.
    assert_eq!(transcript.messages().len(), 7);
    let first = &transcript.messages()[1].tool_uses;
    assert_eq!(first[0].input, json!({ "path": "src/a.ts" }));
    assert_eq!(first[1].input, json!("not json"));
    assert_eq!(
        transcript.messages()[2]
            .tool_results
            .as_ref()
            .unwrap()
            .len(),
        2
    );

    assert_eq!(out.len(), 6);
    assert_eq!(out[0], input[0]);
    assert_eq!(out[1], input[1]);
    let calls = out[2]["tool_calls"].as_array().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["id"], "call_a");
    assert_eq!(out[3]["tool_call_id"], "call_a");
    assert!(
        out[3]["content"]
            .as_str()
            .unwrap()
            .ends_with("re-run the tool if needed]")
    );
    assert_eq!(out[4], input[7]);
    assert_eq!(out[5], input[8]);
}

#[tokio::test(flavor = "current_thread")]
async fn native_matches_what_the_lib_returns() {
    let input = messages(json!([
        { "role": "user", "text": "Fix the failing test.", "toolUses": [] },
        { "role": "assistant", "text": "", "toolUses": [
            { "tool_use_id": "toolu_1", "tool": "Read", "input": { "file_path": "src/a.ts" } }
        ] },
        { "role": "user", "text": "", "toolUses": [], "toolResults": [
            { "tool_use_id": "toolu_1", "text": long_output() }
        ] },
        { "role": "user", "text": "go ahead", "toolUses": [] }
    ]));
    let transcript = Transcript::parse(None, input).unwrap();
    assert_eq!(transcript.format(), Format::Native);

    let result = compact(transcript.messages(), &verdicts(), &options())
        .await
        .unwrap();
    let out = transcript.apply(&result, &options()).unwrap();

    // O resultado refeito leva `isError: false`, como o `toSessionMessages` do plugin original o
    // grava; a lib deixa a chave de fora quando ela não veio. O resto é o que a lib devolve.
    let mut expected = serde_json::to_value(&result.messages).unwrap();
    expected[2]["toolResults"][0]["isError"] = json!(false);
    assert_eq!(Value::Array(out), expected);
}

#[tokio::test(flavor = "current_thread")]
async fn a_short_result_is_kept_as_it_was() {
    let input = messages(json!([
        { "role": "user", "content": "start" },
        { "role": "assistant", "content": [
            { "type": "tool_use", "id": "toolu_a", "name": "Read", "input": {} }
        ] },
        { "role": "user", "content": [
            { "type": "tool_result", "tool_use_id": "toolu_a", "content": [
                { "type": "image", "source": { "type": "base64", "media_type": "image/png", "data": "AA==" } }
            ] }
        ] },
        { "role": "user", "content": "next" }
    ]));
    let (_, out) = compacted(Some(Format::Anthropic), &input).await;

    assert_eq!(out, input);
}

#[test]
fn the_format_is_detected_from_the_first_signal() {
    let detected = |value: Value| detect(value.as_array().unwrap());
    assert_eq!(
        detected(json!([{ "role": "user", "text": "hi", "toolUses": [] }])),
        Format::Native
    );
    assert_eq!(
        detected(json!([{ "role": "system", "content": "be brief" }])),
        Format::OpenAi
    );
    assert_eq!(
        detected(
            json!([{ "role": "user", "content": [{ "type": "image_url", "image_url": {} }] }])
        ),
        Format::OpenAi
    );
    assert_eq!(
        detected(
            json!([{ "role": "user", "content": [{ "type": "tool_result", "tool_use_id": "x" }] }])
        ),
        Format::Anthropic
    );
    assert_eq!(
        detected(json!([{ "role": "user", "content": "hi" }])),
        Format::Anthropic
    );
}

#[test]
fn malformed_messages_name_the_index_and_the_problem() {
    let parse = |format, value: Value| {
        Transcript::parse(Some(format), value.as_array().unwrap().clone()).unwrap_err()
    };
    assert_eq!(
        parse(
            Format::Anthropic,
            json!([{ "role": "system", "content": "x" }])
        ),
        FormatError::UnknownRole {
            index: 0,
            format: "anthropic",
            role: "system".to_owned()
        }
    );
    assert!(matches!(
        parse(
            Format::OpenAi,
            json!([{ "role": "user", "content": "x" }, { "role": "tool", "content": "x" }])
        ),
        FormatError::Invalid { index: 1, .. }
    ));
    assert_eq!(
        parse(Format::Native, json!(["x"])),
        FormatError::NotAnObject { index: 0 }
    );
}

#[test]
fn actions_apply_by_tool_use_id_without_a_compaction() {
    let transcript = Transcript::parse(None, openai()).unwrap();
    let actions = HashMap::from([("call_c".to_owned(), CallAction::DropCall)]);

    let out = transcript.apply_actions(&actions, 300.0).unwrap();

    assert_eq!(out.len(), openai().len() - 2);
    assert!(
        out.iter()
            .all(|message| message["tool_call_id"] != "call_c")
    );
}

/// Um transcript no formato que o hook `session.compact` do Claude Code recebe: cada mensagem
/// com o `handle` do engine e cada call com o desfecho (`text`, `result`).
fn session() -> Vec<Value> {
    messages(json!([
        { "role": "user", "text": "Fix the failing test.", "toolUses": [], "handle": "h0" },
        { "role": "assistant", "text": "Reading both.", "handle": "h1", "toolUses": [
            { "tool_use_id": "toolu_a", "tool": "Read", "input": { "file_path": "src/a.ts" },
              "text": long_output(), "result": { "lines": 50 } },
            { "tool_use_id": "toolu_b", "tool": "Grep", "input": { "pattern": "a" },
              "text": "src/a.ts:1", "result": { "matches": 1 } }
        ] },
        { "role": "user", "text": "", "toolUses": [], "handle": "h2", "toolResults": [
            { "tool_use_id": "toolu_a", "text": long_output(), "isError": false, "result": { "lines": 50 } },
            { "tool_use_id": "toolu_b", "text": "src/a.ts:1", "isError": false, "result": { "matches": 1 } }
        ] },
        { "role": "assistant", "text": "", "handle": "h3", "toolUses": [
            { "tool_use_id": "toolu_c", "tool": "Bash", "input": { "command": "npm test" },
              "text": "FAIL", "isError": true }
        ] },
        { "role": "user", "text": "", "toolUses": [], "handle": "h4", "toolResults": [
            { "tool_use_id": "toolu_c", "text": "FAIL", "isError": true }
        ] },
        { "role": "assistant", "text": "Done.", "toolUses": [], "handle": "h5" },
        { "role": "user", "text": "thanks", "toolUses": [], "handle": "h6" }
    ]))
}

#[tokio::test(flavor = "current_thread")]
async fn native_keeps_the_engine_handle_on_untouched_messages() {
    let input = session();
    let transcript = Transcript::parse(None, input.clone()).unwrap();
    assert_eq!(transcript.format(), Format::Native);
    let result = compact(transcript.messages(), &verdicts(), &options())
        .await
        .unwrap();

    let entries = transcript.entries(&result, &options());

    // t1 (toolu_a) perde o resultado, t2 (toolu_b) e t3 (toolu_c) saem.
    assert_eq!(entries[0], Entry::Same(0));
    assert_eq!(
        entries[1],
        Entry::Rebuilt(json!({
            "role": "assistant",
            "text": "Reading both.",
            "toolUses": [{
                "tool_use_id": "toolu_a",
                "tool": "Read",
                "input": { "file_path": "src/a.ts" },
                "text": result_text(&input[1]["toolUses"][0]["text"]),
            }],
        }))
    );
    let Entry::Rebuilt(results) = &entries[2] else {
        panic!("{:?}", entries[2]);
    };
    assert!(results.get("handle").is_none());
    assert_eq!(results["toolResults"].as_array().unwrap().len(), 1);
    assert_eq!(results["toolResults"][0]["isError"], false);
    assert!(results["toolResults"][0].get("result").is_none());
    // As mensagens só da call removida saem; o resto fica com o handle.
    assert_eq!(&entries[3..], &[Entry::Same(5), Entry::Same(6)]);
    let out = transcript.apply(&result, &options()).unwrap();
    assert_eq!(out[0]["handle"], "h0");
    assert_eq!(out[3]["handle"], "h5");
}

/// O texto truncado que o plugin original grava para este resultado.
fn result_text(full: &Value) -> String {
    jev_compaction::truncate_result(full.as_str().unwrap(), false, 300.0)
}

#[test]
fn an_untouched_block_keeps_its_fields_inside_a_rebuilt_message() {
    let transcript = Transcript::parse(Some(Format::Native), session()).unwrap();
    let actions = HashMap::from([("toolu_b".to_owned(), CallAction::DropCall)]);

    let out = transcript.apply_actions(&actions, 300.0).unwrap();

    // toolu_a fica como veio, com o `result`, dentro da mensagem refeita.
    assert_eq!(out[1]["toolUses"].as_array().unwrap().len(), 1);
    assert_eq!(out[1]["toolUses"][0], session()[1]["toolUses"][0]);
    assert!(out[1].get("handle").is_none());
    assert_eq!(out[2]["toolResults"][0], session()[2]["toolResults"][0]);
    assert_eq!(out[3], session()[3]);
}
