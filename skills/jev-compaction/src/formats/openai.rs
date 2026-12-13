//! O `messages` da Chat Completions da `OpenAI` (e das APIs compatíveis): `tool_calls` nas
//! mensagens do assistente e uma mensagem `tool` por resultado.
//!
//! As mensagens `system` e `developer` ficam fora da visão da lib e nunca mudam. Uma sequência
//! de mensagens `tool` vira uma mensagem só na visão, como o `tool_result` agrupado da
//! Anthropic, para as `preserve_recent_messages` contarem turnos e não resultados.

use std::collections::HashMap;

use serde_json::Value;

use super::{Entry, Format, FormatError, Others, parts_text};
use crate::{CallAction, Message, Role, ToolResult, ToolUse, truncate_result};

const FORMAT: &str = Format::OpenAi.as_str();
const TEXT: &[&str] = &["text", "input_text", "output_text"];

fn invalid(index: usize, reason: &str) -> FormatError {
    FormatError::Invalid {
        index,
        format: FORMAT,
        reason: reason.to_owned(),
    }
}

fn content_text(message: &Value, others: Others) -> String {
    match message.get("content") {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(parts)) => parts_text(parts, TEXT, others),
        _ => String::new(),
    }
}

/// A entrada de uma call: o JSON de `arguments`, ou a string crua quando ela não é um JSON
/// com chaves.
fn call_input(raw: &str) -> Value {
    match serde_json::from_str::<Value>(raw) {
        Ok(value) if !value.is_null() => value,
        _ => Value::String(raw.to_owned()),
    }
}

fn tool_use(call: &Value, index: usize) -> Result<ToolUse, FormatError> {
    let id = call
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(index, "tool call sem `id`"))?;
    let (name, input) = if let Some(function) = call.get("function") {
        let name = function.get("name").and_then(Value::as_str);
        let raw = function
            .get("arguments")
            .and_then(Value::as_str)
            .unwrap_or("{}");
        (name, call_input(raw))
    } else if let Some(custom) = call.get("custom") {
        let name = custom.get("name").and_then(Value::as_str);
        let raw = custom.get("input").and_then(Value::as_str).unwrap_or("");
        (name, Value::String(raw.to_owned()))
    } else {
        (None, Value::Null)
    };
    let tool = name.ok_or_else(|| invalid(index, "tool call sem nome"))?;
    Ok(ToolUse {
        tool_use_id: id.to_owned(),
        tool: tool.to_owned(),
        input,
        text: None,
        is_error: None,
    })
}

pub(super) fn to_messages(original: &[Value]) -> Result<Vec<Message>, FormatError> {
    let mut messages: Vec<Message> = Vec::new();
    let mut in_tool_run = false;
    for (index, value) in original.iter().enumerate() {
        if !value.is_object() {
            return Err(FormatError::NotAnObject { index });
        }
        let role = value.get("role").and_then(Value::as_str).unwrap_or("");
        let was_tool_run = std::mem::replace(&mut in_tool_run, role == "tool");
        match role {
            "system" | "developer" | "function" => {}
            "user" => messages.push(Message {
                role: Role::User,
                text: content_text(value, Others::Skip),
                tool_uses: Vec::new(),
                tool_results: None,
            }),
            "assistant" => {
                let tool_uses = match value.get("tool_calls") {
                    Some(Value::Array(calls)) => calls
                        .iter()
                        .map(|call| tool_use(call, index))
                        .collect::<Result<_, _>>()?,
                    Some(Value::Null) | None => Vec::new(),
                    Some(_) => return Err(invalid(index, "`tool_calls` não é uma lista")),
                };
                messages.push(Message {
                    role: Role::Assistant,
                    text: content_text(value, Others::Skip),
                    tool_uses,
                    tool_results: None,
                });
            }
            "tool" => {
                let result = ToolResult {
                    tool_use_id: value
                        .get("tool_call_id")
                        .and_then(Value::as_str)
                        .ok_or_else(|| invalid(index, "mensagem tool sem `tool_call_id`"))?
                        .to_owned(),
                    text: content_text(value, Others::Mark),
                    is_error: None,
                };
                match messages.last_mut().filter(|_| was_tool_run) {
                    Some(Message {
                        tool_results: Some(results),
                        ..
                    }) => results.push(result),
                    _ => messages.push(Message {
                        role: Role::User,
                        text: String::new(),
                        tool_uses: Vec::new(),
                        tool_results: Some(vec![result]),
                    }),
                }
            }
            other => {
                return Err(FormatError::UnknownRole {
                    index,
                    format: FORMAT,
                    role: other.to_owned(),
                });
            }
        }
    }
    Ok(messages)
}

/// Se a mensagem do assistente ainda diz alguma coisa sem as calls.
fn assistant_meaningful(message: &Value) -> bool {
    let has_calls = message
        .get("tool_calls")
        .and_then(Value::as_array)
        .is_some_and(|calls| !calls.is_empty());
    has_calls
        || message
            .get("refusal")
            .is_some_and(|refusal| !refusal.is_null())
        || message.get("audio").is_some_and(|audio| !audio.is_null())
        || !crate::js::is_blank(&content_text(message, Others::Mark))
}

/// O que uma ação faz com uma mensagem: nada, refaz ou tira.
enum Change {
    Same,
    Rebuilt(Value),
    Dropped,
}

fn apply_assistant(message: &Value, actions: &HashMap<String, CallAction>) -> Change {
    let Some(calls) = message.get("tool_calls").and_then(Value::as_array) else {
        return Change::Same;
    };
    let dropped = |call: &Value| {
        call.get("id")
            .and_then(Value::as_str)
            .and_then(|id| actions.get(id))
            == Some(&CallAction::DropCall)
    };
    if !calls.iter().any(dropped) {
        return Change::Same;
    }
    let kept: Vec<Value> = calls
        .iter()
        .filter(|call| !dropped(call))
        .cloned()
        .collect();
    let mut copy = message.clone();
    if let Some(object) = copy.as_object_mut() {
        if kept.is_empty() {
            object.remove("tool_calls");
        } else {
            object.insert("tool_calls".to_owned(), Value::Array(kept));
        }
    }
    if assistant_meaningful(&copy) {
        Change::Rebuilt(copy)
    } else {
        Change::Dropped
    }
}

fn apply_tool(message: &Value, actions: &HashMap<String, CallAction>, head_chars: f64) -> Change {
    let action = message
        .get("tool_call_id")
        .and_then(Value::as_str)
        .and_then(|id| actions.get(id));
    match action {
        Some(CallAction::DropCall) => Change::Dropped,
        Some(CallAction::DropResult) => {
            let text = content_text(message, Others::Mark);
            let cut = truncate_result(&text, false, head_chars);
            if cut == text {
                return Change::Same;
            }
            let mut copy = message.clone();
            if let Some(object) = copy.as_object_mut() {
                object.insert("content".to_owned(), Value::String(cut));
            }
            Change::Rebuilt(copy)
        }
        _ => Change::Same,
    }
}

pub(super) fn entries(
    original: &[Value],
    actions: &HashMap<String, CallAction>,
    head_chars: f64,
) -> Vec<Entry> {
    original
        .iter()
        .enumerate()
        .filter_map(|(index, message)| {
            let change = match message.get("role").and_then(Value::as_str) {
                Some("assistant") => apply_assistant(message, actions),
                Some("tool") => apply_tool(message, actions, head_chars),
                _ => Change::Same,
            };
            match change {
                Change::Same => Some(Entry::Same(index)),
                Change::Rebuilt(message) => Some(Entry::Rebuilt(message)),
                Change::Dropped => None,
            }
        })
        .collect()
}
