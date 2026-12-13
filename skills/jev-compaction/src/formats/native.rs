//! O formato da lib, que é o `SessionMessage` do Claude Code: `role`, `text`, `toolUses` (com o
//! desfecho da call em `text`, `isError` e `result`) e `toolResults`. O engine marca cada
//! mensagem que entrega ao hook com um `handle`.
//!
//! A edição segue o `toSessionMessages` do hook do plugin original: a mensagem que nenhuma ação
//! tocou fica como veio, com o `handle`, e o engine a lê inteira (imagens e thinking incluídos).
//! A que mudou é refeita sem `handle`, só com `role`, `text`, `toolUses` e `toolResults`; nela, o
//! bloco que nada mudou fica como veio, e o bloco truncado é refeito com os campos do resumo.

use std::collections::HashMap;

use serde_json::{Map, Value};

use super::Entry;
use crate::{CallAction, truncate_result};

/// O lado de uma call que um bloco guarda: a chamada (`toolUses`) ou o resultado
/// (`toolResults`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Use,
    Result,
}

fn text(block: &Value) -> Option<&str> {
    block.get("text").and_then(Value::as_str)
}

fn is_error(block: &Value) -> Option<bool> {
    block.get("isError").and_then(Value::as_bool)
}

fn field(block: &Value, key: &str) -> Value {
    block.get(key).cloned().unwrap_or(Value::Null)
}

/// O `ToolUseSummary` de uma call com o resultado truncado, como o plugin o refaz.
fn truncated_use(block: &Value, cut: String) -> Value {
    let mut out = Map::new();
    out.insert("tool_use_id".to_owned(), field(block, "tool_use_id"));
    out.insert("tool".to_owned(), field(block, "tool"));
    out.insert("input".to_owned(), field(block, "input"));
    out.insert("text".to_owned(), Value::String(cut));
    if is_error(block) == Some(true) {
        out.insert("isError".to_owned(), Value::Bool(true));
    }
    Value::Object(out)
}

/// O `ToolResultSummary` truncado, como o plugin o refaz: `isError` sempre presente.
fn truncated_result(block: &Value, cut: String) -> Value {
    let mut out = Map::new();
    out.insert("tool_use_id".to_owned(), field(block, "tool_use_id"));
    out.insert("text".to_owned(), Value::String(cut));
    out.insert(
        "isError".to_owned(),
        Value::Bool(is_error(block).unwrap_or(false)),
    );
    Value::Object(out)
}

/// O bloco com o resultado truncado, ou `None` quando o corte não muda nada.
fn truncated(block: &Value, side: Side, head_chars: f64) -> Option<Value> {
    let current = text(block);
    if side == Side::Use && current.is_none() {
        return None;
    }
    let current = current.unwrap_or_default();
    let cut = truncate_result(current, is_error(block).unwrap_or(false), head_chars);
    if cut == current {
        return None;
    }
    Some(match side {
        Side::Use => truncated_use(block, cut),
        Side::Result => truncated_result(block, cut),
    })
}

/// Os blocos de um lado com as ações aplicadas, e se algum mudou.
fn edit(
    blocks: &[Value],
    side: Side,
    actions: &HashMap<String, CallAction>,
    head_chars: f64,
) -> (Vec<Value>, bool) {
    let mut changed = false;
    let mut kept = Vec::with_capacity(blocks.len());
    for block in blocks {
        let action = block
            .get("tool_use_id")
            .and_then(Value::as_str)
            .and_then(|id| actions.get(id));
        match action {
            Some(CallAction::DropCall) => changed = true,
            Some(CallAction::DropResult) => match truncated(block, side, head_chars) {
                Some(copy) => {
                    changed = true;
                    kept.push(copy);
                }
                None => kept.push(block.clone()),
            },
            _ => kept.push(block.clone()),
        }
    }
    (kept, changed)
}

fn blocks<'a>(message: &'a Value, key: &str) -> &'a [Value] {
    message
        .get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

pub(super) fn entries(
    original: &[Value],
    actions: &HashMap<String, CallAction>,
    head_chars: f64,
) -> Vec<Entry> {
    let mut out = Vec::with_capacity(original.len());
    for (index, message) in original.iter().enumerate() {
        let (uses, uses_changed) =
            edit(blocks(message, "toolUses"), Side::Use, actions, head_chars);
        let (results, results_changed) = edit(
            blocks(message, "toolResults"),
            Side::Result,
            actions,
            head_chars,
        );
        if !uses_changed && !results_changed {
            out.push(Entry::Same(index));
            continue;
        }
        let body = text(message).unwrap_or_default();
        if crate::js::is_blank(body) && uses.is_empty() && results.is_empty() {
            continue;
        }
        let mut rebuilt = Map::new();
        rebuilt.insert("role".to_owned(), field(message, "role"));
        rebuilt.insert("text".to_owned(), Value::String(body.to_owned()));
        rebuilt.insert("toolUses".to_owned(), Value::Array(uses));
        if !results.is_empty() {
            rebuilt.insert("toolResults".to_owned(), Value::Array(results));
        }
        out.push(Entry::Rebuilt(Value::Object(rebuilt)));
    }
    out
}
