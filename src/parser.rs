use std::sync::LazyLock;
use ahash::AHashMap;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::tokenizer::tokenize;
use crate::vocab::{OBJECTS, STATUS_ADJECTIVES, VERBS};

static TICKET_ID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Z]+-\d+$|^#\d+$").unwrap());
static KV_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([\w.-]+)=(.*)$").unwrap());

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DSLCommand {
    pub verb: String,
    pub object_type: Option<String>,
    pub target: Option<String>,
    pub params: AHashMap<String, Value>,
    pub raw: String,
}

impl DSLCommand {
    pub fn is_valid(&self) -> bool {
        !self.verb.is_empty() && self.verb != "unknown"
    }
}

pub fn parse_dsl(text: &str) -> DSLCommand {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return DSLCommand {
            verb: "help".to_string(),
            object_type: None,
            target: None,
            params: AHashMap::new(),
            raw: text.to_string(),
        };
    }

    let tokens = tokenize(trimmed);
    if tokens.is_empty() {
        return DSLCommand {
            verb: "help".to_string(),
            object_type: None,
            target: None,
            params: AHashMap::new(),
            raw: text.to_string(),
        };
    }

    // Support direct entity.operation format (e.g. ticket.list, ticket.create)
    if tokens[0].contains('.') && !tokens[0].starts_with('.') {
        let parts: Vec<&str> = tokens[0].splitn(2, '.').collect();
        let ent_raw = parts[0].to_lowercase();
        let op_raw = parts[1].to_lowercase();

        let verb = VERBS
            .get(op_raw.as_str())
            .copied()
            .unwrap_or(op_raw.as_str())
            .to_string();
        let obj = OBJECTS
            .get(ent_raw.as_str())
            .copied()
            .unwrap_or(ent_raw.as_str())
            .to_string();

        let mut cmd = DSLCommand {
            verb,
            object_type: Some(obj),
            target: None,
            params: AHashMap::new(),
            raw: text.to_string(),
        };

        let rest = extract_target(&mut cmd, &tokens[1..]);
        extract_modifiers(&mut cmd, &rest);
        finalize_command(&mut cmd);
        return cmd;
    }

    let verb_raw = tokens[0].to_lowercase();
    let (verb, rest_tokens) = match VERBS.get(verb_raw.as_str()) {
        Some(&v) => (v.to_string(), &tokens[1..]),
        None => {
            // Check if first token is an object or adjective, implying 'list'
            if OBJECTS.contains_key(verb_raw.as_str())
                || STATUS_ADJECTIVES.contains_key(verb_raw.as_str())
            {
                ("list".to_string(), &tokens[..])
            } else {
                let mut params = AHashMap::new();
                params.insert("input".to_string(), Value::String(text.to_string()));
                return DSLCommand {
                    verb: "unknown".to_string(),
                    object_type: None,
                    target: None,
                    params,
                    raw: text.to_string(),
                };
            }
        }
    };

    let mut cmd = DSLCommand {
        verb,
        object_type: None,
        target: None,
        params: AHashMap::new(),
        raw: text.to_string(),
    };

    let rest1 = extract_object_and_status(&mut cmd, rest_tokens);
    let rest2 = extract_target(&mut cmd, &rest1);
    extract_modifiers(&mut cmd, &rest2);
    finalize_command(&mut cmd);

    cmd
}

fn extract_object_and_status(cmd: &mut DSLCommand, tokens: &[String]) -> Vec<String> {
    let mut remaining = Vec::new();
    for tok in tokens {
        let lower = tok.to_lowercase();
        if cmd.object_type.is_none() && OBJECTS.contains_key(lower.as_str()) {
            cmd.object_type = Some(OBJECTS[lower.as_str()].to_string());
            continue;
        }
        if !cmd.params.contains_key("status") && STATUS_ADJECTIVES.contains_key(lower.as_str()) {
            cmd.params.insert(
                "status".to_string(),
                Value::String(STATUS_ADJECTIVES[lower.as_str()].to_string()),
            );
            continue;
        }
        remaining.push(tok.clone());
    }
    remaining
}

fn extract_target(cmd: &mut DSLCommand, tokens: &[String]) -> Vec<String> {
    if tokens.is_empty() {
        return Vec::new();
    }
    let first = &tokens[0];
    let upper = first.to_uppercase();
    if TICKET_ID_RE.is_match(&upper) {
        cmd.target = Some(upper);
        return tokens[1..].to_vec();
    }
    let lower = first.to_lowercase();
    let is_keyword = matches!(
        lower.as_str(),
        "to" | "where" | "and" | "in" | "do" | "gdzie"
    );
    if (first.starts_with('"') || (!KV_RE.is_match(first) && !is_keyword)) && !KV_RE.is_match(first)
    {
        cmd.target = Some(first.clone());
        return tokens[1..].to_vec();
    }
    tokens.to_vec()
}

fn extract_modifiers(cmd: &mut DSLCommand, tokens: &[String]) {
    let mut i = 0;
    while i < tokens.len() {
        let token = &tokens[i];
        let lower = token.to_lowercase();

        if (lower == "to" || lower == "do") && i + 1 < tokens.len() {
            let next_tok = &tokens[i + 1];
            if let Some(caps) = KV_RE.captures(next_tok) {
                let key = caps.get(1).unwrap().as_str().to_string();
                let val = caps.get(2).unwrap().as_str();
                cmd.params.insert(key, coerce(val));
            } else {
                cmd.params.insert("to".to_string(), Value::String(next_tok.clone()));
            }
            i += 2;
            continue;
        }

        if lower == "where" || lower == "gdzie" {
            i += 1;
            while i < tokens.len() {
                let tok_lower = tokens[i].to_lowercase();
                if tok_lower == "order" || tok_lower == "sortuj" {
                    break;
                }
                if let Some(caps) = KV_RE.captures(&tokens[i]) {
                    let key = caps.get(1).unwrap().as_str().to_string();
                    let val = caps.get(2).unwrap().as_str();
                    cmd.params.insert(key, coerce(val));
                }
                i += 1;
            }
            continue;
        }

        if let Some(caps) = KV_RE.captures(token) {
            let key = caps.get(1).unwrap().as_str().to_string();
            let val_str = caps.get(2).unwrap().as_str();

            if val_str.contains(',')
                && matches!(
                    key.as_str(),
                    "labels" | "tags" | "files" | "tagi" | "pliki"
                )
            {
                let items: Vec<Value> = val_str
                    .split(',')
                    .map(|s| Value::String(s.trim().to_string()))
                    .collect();
                cmd.params.insert(key, Value::Array(items));
            } else {
                cmd.params.insert(key, coerce(val_str));
            }
            i += 1;
            continue;
        }

        if cmd.target.is_none() && !TICKET_ID_RE.is_match(&token.to_uppercase()) {
            cmd.target = Some(token.clone());
        }
        i += 1;
    }
}

fn finalize_command(cmd: &mut DSLCommand) {
    if cmd.object_type.is_none() {
        if let Some(ref target) = cmd.target {
            if TICKET_ID_RE.is_match(&target.to_uppercase()) {
                cmd.object_type = Some("ticket".to_string());
            }
        }
    }

    if cmd.verb == "create" && cmd.target.is_some() && !cmd.params.contains_key("title") {
        cmd.params.insert(
            "title".to_string(),
            Value::String(cmd.target.clone().unwrap()),
        );
    }
}

pub fn coerce(val: &str) -> Value {
    let lower = val.to_lowercase();
    if matches!(lower.as_str(), "true" | "yes" | "tak") {
        return Value::Bool(true);
    }
    if matches!(lower.as_str(), "false" | "no" | "nie") {
        return Value::Bool(false);
    }
    if let Ok(num) = val.parse::<i64>() {
        return Value::Number(num.into());
    }
    if let Ok(f) = val.parse::<f64>() {
        if let Some(num) = serde_json::Number::from_f64(f) {
            return Value::Number(num);
        }
    }
    Value::String(val.to_string())
}
