//! Os formatos de transcript que a compactação aceita além do nativo da lib.
//!
//! Cada adaptador faz duas coisas: monta a visão da lib ([`Message`]) a partir das mensagens no
//! formato de uma API e, depois da compactação, aplica as ações por `tool_use_id` nas mensagens
//! originais. O que a lib não vê (imagens, blocos de thinking, `cache_control`, campos extras)
//! passa intacto, e uma mensagem que nenhuma ação tocou sai exatamente como entrou.
//!
//! - [`Format::Native`]: o formato da lib (`role`, `text`, `toolUses`, `toolResults`), que é o
//!   `SessionMessage` do Claude Code: o `handle` e o `result` que o engine põe ficam na mensagem
//!   que nada mudou, como no plugin original.
//! - [`Format::Anthropic`]: o `messages` da Messages API, com blocos `tool_use` e `tool_result`.
//! - [`Format::OpenAi`]: o `messages` da Chat Completions, com `tool_calls` e mensagens `tool`.

mod anthropic;
mod native;
mod openai;

use std::collections::HashMap;

use serde_json::Value;

use crate::{
    CallAction, CompactOptions, CompactResult, Message, collect_tool_calls, resolve_options,
};

/// O formato das mensagens de um transcript.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Native,
    Anthropic,
    OpenAi,
}

impl Format {
    /// O formato pelo nome da linha de comando: `native`, `anthropic` ou `openai`.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "native" => Some(Self::Native),
            "anthropic" => Some(Self::Anthropic),
            "openai" => Some(Self::OpenAi),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::Anthropic => "anthropic",
            Self::OpenAi => "openai",
        }
    }
}

/// Por que as mensagens não puderam ser lidas no formato pedido.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FormatError {
    #[error("a mensagem {index} não é um objeto JSON")]
    NotAnObject { index: usize },
    #[error("a mensagem {index} tem um role que o formato {format} não conhece: {role}")]
    UnknownRole {
        index: usize,
        format: &'static str,
        role: String,
    },
    #[error("a mensagem {index} não está no formato {format}: {reason}")]
    Invalid {
        index: usize,
        format: &'static str,
        reason: String,
    },
}

/// O formato mais provável das mensagens. Sem nenhum sinal (só texto, sem tools), devolve
/// [`Format::Anthropic`], que nesse caso não muda nada.
pub fn detect(messages: &[Value]) -> Format {
    messages
        .iter()
        .find_map(|message| signal(message.as_object()?))
        .unwrap_or(Format::Anthropic)
}

fn signal(message: &serde_json::Map<String, Value>) -> Option<Format> {
    if message.contains_key("toolUses") || message.contains_key("toolResults") {
        return Some(Format::Native);
    }
    let role = message.get("role").and_then(Value::as_str).unwrap_or("");
    if matches!(role, "system" | "developer" | "tool" | "function")
        || message.contains_key("tool_calls")
        || message.contains_key("tool_call_id")
    {
        return Some(Format::OpenAi);
    }
    message
        .get("content")?
        .as_array()?
        .iter()
        .find_map(|block| match block.get("type")?.as_str()? {
            "tool_use" | "tool_result" | "thinking" | "redacted_thinking" | "image"
            | "document" => Some(Format::Anthropic),
            "image_url" | "input_audio" | "file" | "refusal" => Some(Format::OpenAi),
            _ => None,
        })
}

/// Uma mensagem da saída da compactação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// A mensagem original desta posição, intacta.
    Same(usize),
    /// Uma mensagem refeita, que entra no lugar da original.
    Rebuilt(Value),
}

/// Um transcript num formato, com a visão da lib já montada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transcript {
    format: Format,
    original: Vec<Value>,
    messages: Vec<Message>,
}

impl Transcript {
    /// Lê as mensagens no formato dado, ou no que [`detect`] escolher.
    pub fn parse(format: Option<Format>, original: Vec<Value>) -> Result<Self, FormatError> {
        let format = format.unwrap_or_else(|| detect(&original));
        let messages = match format {
            Format::Native => native_messages(&original)?,
            Format::Anthropic => anthropic::to_messages(&original)?,
            Format::OpenAi => openai::to_messages(&original)?,
        };
        Ok(Self {
            format,
            original,
            messages,
        })
    }

    pub const fn format(&self) -> Format {
        self.format
    }

    /// A visão da lib, que vai para [`compact`](crate::compact).
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// As mensagens originais.
    pub fn original(&self) -> &[Value] {
        &self.original
    }

    /// O `tool_use_id` de cada call da compactação (`t1`, `t2`, …), com as mesmas opções que
    /// [`compact`](crate::compact) recebeu.
    pub fn tool_use_ids(&self, options: &CompactOptions) -> HashMap<String, String> {
        let resolved = resolve_options(options);
        collect_tool_calls(&self.messages, resolved.preserve_recent_messages)
            .into_iter()
            .map(|call| (call.id, call.tool_use_id))
            .collect()
    }

    /// As ações por `tool_use_id` que a compactação decidiu, só as que mudam alguma coisa.
    pub fn actions(
        &self,
        result: &CompactResult,
        options: &CompactOptions,
    ) -> HashMap<String, CallAction> {
        let ids = self.tool_use_ids(options);
        result
            .decisions
            .iter()
            .filter(|decision| decision.action != CallAction::Keep)
            .filter_map(|decision| Some((ids.get(&decision.id)?.clone(), decision.action)))
            .collect()
    }

    /// As mensagens originais com as decisões da compactação aplicadas.
    pub fn apply(
        &self,
        result: &CompactResult,
        options: &CompactOptions,
    ) -> Result<Vec<Value>, FormatError> {
        let head_chars = resolve_options(options).truncate_head_chars;
        self.apply_actions(&self.actions(result, options), head_chars)
    }

    /// A saída da compactação como entradas: a posição de cada mensagem que fica intacta e as
    /// mensagens refeitas por extenso. É o que cabe na saída de um hook quando o transcript não
    /// cabe.
    pub fn entries(&self, result: &CompactResult, options: &CompactOptions) -> Vec<Entry> {
        let head_chars = resolve_options(options).truncate_head_chars;
        self.entries_for(&self.actions(result, options), head_chars)
    }

    /// [`Transcript::entries`] a partir de ações por `tool_use_id`.
    pub fn entries_for(
        &self,
        actions: &HashMap<String, CallAction>,
        head_chars: f64,
    ) -> Vec<Entry> {
        match self.format {
            Format::Native => native::entries(&self.original, actions, head_chars),
            Format::Anthropic => anthropic::entries(&self.original, actions, head_chars),
            Format::OpenAi => openai::entries(&self.original, actions, head_chars),
        }
    }

    /// As mensagens originais com estas ações por `tool_use_id` aplicadas.
    pub fn apply_actions(
        &self,
        actions: &HashMap<String, CallAction>,
        head_chars: f64,
    ) -> Result<Vec<Value>, FormatError> {
        Ok(self
            .entries_for(actions, head_chars)
            .into_iter()
            .map(|entry| match entry {
                Entry::Same(index) => self.original[index].clone(),
                Entry::Rebuilt(message) => message,
            })
            .collect())
    }
}

fn native_messages(original: &[Value]) -> Result<Vec<Message>, FormatError> {
    original
        .iter()
        .enumerate()
        .map(|(index, value)| {
            if !value.is_object() {
                return Err(FormatError::NotAnObject { index });
            }
            serde_json::from_value(value.clone()).map_err(|error| FormatError::Invalid {
                index,
                format: Format::Native.as_str(),
                reason: error.to_string(),
            })
        })
        .collect()
}

/// O que uma parte que não é texto vira no texto de uma lista de partes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Others {
    /// Fica de fora: o texto de uma mensagem.
    Skip,
    /// Entra como `[tipo]`, para o tamanho de um resultado só com imagem não ficar zero.
    Mark,
}

/// O texto de uma lista de partes: as de texto, uma por linha.
pub(crate) fn parts_text(parts: &[Value], text_types: &[&str], others: Others) -> String {
    parts
        .iter()
        .filter_map(|part| {
            let kind = part.get("type").and_then(Value::as_str).unwrap_or("");
            if text_types.contains(&kind) {
                part.get("text").and_then(Value::as_str).map(str::to_owned)
            } else if kind.is_empty() || others == Others::Skip {
                None
            } else {
                Some(format!("[{kind}]"))
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
