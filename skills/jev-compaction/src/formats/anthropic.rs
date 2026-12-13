//! O `messages` da Messages API da Anthropic: `tool_use` nas mensagens do assistente e
//! `tool_result` nas do usuário, cada bloco com o seu id.

use std::collections::HashMap;

use serde_json::{Map, Value};

use super::{Entry, Format, FormatError, Others, parts_text};
use crate::{CallAction, Message, Role, ToolResult, ToolUse, truncate_result};

const FORMAT: &str = Format::Anthropic.as_str();
const TEXT: &[&str] = &["text"];

fn invalid(index: usize, reason: &str) -> FormatError {
    FormatError::Invalid {
        index,
        format: FORMAT,
        reason: reason.to_owned(),
    }
}

fn kind(block: &Value) -> &str {
    block.get("type").and_then(Value::as_str).unwrap_or("")
}

fn str_field<'a>(block: &'a Value, key: &str, index: usize) -> Result<&'a str, FormatError> {
    block
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(index, &format!("bloco {} sem `{key}`", kind(block))))
}

/// O texto de um `tool_result`: a string, ou as partes de texto com um marcador para as outras.
fn result_text(block: &Value) -> String {
    match block.get("content") {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(parts)) => parts_text(parts, TEXT, Others::Mark),
        _ => String::new(),
    }
}

fn is_error(block: &Value) -> Option<bool> {
    block.get("is_error").and_then(Value::as_bool)
}

pub(super) fn to_messages(original: &[Value]) -> Result<Vec<Message>, FormatError> {
    original
        .iter()
        .enumerate()
        .map(|(index, value)| message(index, value))
        .collect()
}

fn message(index: usize, value: &Value) -> Result<Message, FormatError> {
    let object = value
        .as_object()
        .ok_or(FormatError::NotAnObject { index })?;
    let role = match object.get("role").and_then(Value::as_str) {
        Some("user") => Role::User,
        Some("assistant") => Role::Assistant,
        other => {
            return Err(FormatError::UnknownRole {
                index,
                format: FORMAT,
                role: other.unwrap_or("").to_owned(),
            });
        }
    };
    let mut tool_uses = Vec::new();
    let mut tool_results = Vec::new();
    let text = match object.get("content") {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(blocks)) => {
            for block in blocks {
                match kind(block) {
                    "tool_use" => tool_uses.push(ToolUse {
                        tool_use_id: str_field(block, "id", index)?.to_owned(),
                        tool: str_field(block, "name", index)?.to_owned(),
                        input: block
                            .get("input")
                            .cloned()
                            .unwrap_or_else(|| Value::Object(Map::new())),
                        text: None,
                        is_error: None,
                    }),
                    "tool_result" => tool_results.push(ToolResult {
                        tool_use_id: str_field(block, "tool_use_id", index)?.to_owned(),
                        text: result_text(block),
                        is_error: is_error(block),
                    }),
                    _ => {}
                }
            }
            parts_text(blocks, TEXT, Others::Skip)
        }
        Some(Value::Null) | None => String::new(),
        Some(_) => return Err(invalid(index, "`content` não é string nem lista")),
    };
    Ok(Message {
        role,
        text,
        tool_uses,
        tool_results: (!tool_results.is_empty()).then_some(tool_results),
    })
}

/// Se a mensagem ainda diz alguma coisa: um bloco que não seja thinking nem texto em branco.
fn meaningful(blocks: &[Value]) -> bool {
    blocks.iter().any(|block| match kind(block) {
        "thinking" | "redacted_thinking" => false,
        "text" => block
            .get("text")
            .and_then(Value::as_str)
            .is_some_and(|text| !crate::js::is_blank(text)),
        _ => true,
    })
}

/// O `tool_result` com o conteúdo truncado, ou `None` quando o corte não muda nada.
fn truncated(block: &Value, head_chars: f64) -> Option<Value> {
    let text = result_text(block);
    let cut = truncate_result(&text, is_error(block).unwrap_or(false), head_chars);
    if cut == text {
        return None;
    }
    let mut copy = block.clone();
    if let Some(object) = copy.as_object_mut() {
        object.insert("content".to_owned(), Value::String(cut));
    }
    Some(copy)
}

/// Os blocos de uma mensagem com as ações aplicadas, e se algum mudou.
fn apply_blocks(
    blocks: &[Value],
    actions: &HashMap<String, CallAction>,
    head_chars: f64,
) -> (Vec<Value>, bool) {
    let action = |block: &Value, key: &str| {
        block
            .get(key)
            .and_then(Value::as_str)
            .and_then(|id| actions.get(id))
            .copied()
    };
    let mut changed = false;
    let mut kept = Vec::with_capacity(blocks.len());
    for block in blocks {
        let decided = match kind(block) {
            "tool_use" => action(block, "id"),
            "tool_result" => action(block, "tool_use_id"),
            _ => None,
        };
        match decided {
            Some(CallAction::DropCall) => changed = true,
            Some(CallAction::DropResult) if kind(block) == "tool_result" => {
                match truncated(block, head_chars) {
                    Some(copy) => {
                        changed = true;
                        kept.push(copy);
                    }
                    None => kept.push(block.clone()),
                }
            }
            _ => kept.push(block.clone()),
        }
    }
    (kept, changed)
}

pub(super) fn entries(
    original: &[Value],
    actions: &HashMap<String, CallAction>,
    head_chars: f64,
) -> Vec<Entry> {
    let mut out = Vec::with_capacity(original.len());
    for (index, message) in original.iter().enumerate() {
        let Some(blocks) = message.get("content").and_then(Value::as_array) else {
            out.push(Entry::Same(index));
            continue;
        };
        let (blocks, changed) = apply_blocks(blocks, actions, head_chars);
        if !changed {
            out.push(Entry::Same(index));
            continue;
        }
        if !meaningful(&blocks) {
            continue;
        }
        let mut copy = message.clone();
        if let Some(object) = copy.as_object_mut() {
            object.insert("content".to_owned(), Value::Array(blocks));
        }
        out.push(Entry::Rebuilt(copy));
    }
    out
}
