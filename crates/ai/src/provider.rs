// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Who answers in the program itself: Claude, or anything that speaks as
//! `OpenAI`'s chat does, on this computer too. One question, one answer; what
//! was said is kept by the caller, in the provider's own words.
//!
//! The protocols are written from their documentation:
//! <https://platform.claude.com/docs/en/api/messages> and
//! <https://platform.openai.com/docs/api-reference/chat>.

use std::time::Duration;

use nucleus_http::{Request, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use workbook_book::Fault;

/// Of an answer, with what was thought before it.
const MOST: u32 = 16_000;
const VERSION: &str = "2026-10-21";

/// How one is spoken to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dialect {
    /// Anthropic's own.
    Claude,
    /// `OpenAI`'s chat, which many others speak too.
    Chat,
}

/// One that was chosen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    /// How it is spoken to.
    pub dialect: Dialect,
    /// `https://api.openai.com/v1`; without TLS only on this computer.
    pub address: String,
    /// By the name it has there.
    pub model: String,
}

/// A tool the model wants to use.
pub struct Call {
    /// The provider's.
    pub id: String,
    /// Its name.
    pub tool: String,
    /// Not JSON if the model wrote something else.
    pub with: Result<Value, String>,
}

/// What came back.
pub struct Answer {
    /// To be kept as it is among what was said.
    pub message: Value,
    /// What it says to the user.
    pub text: String,
    /// What it wants to use before it goes on.
    pub calls: Vec<Call>,
    /// Read and written, in the provider's units.
    pub used: u64,
}

fn fault(code: &'static str, text: impl Into<String>) -> Fault {
    let text: String = text.into();
    Fault::new(code, text.clone()).with("why", text)
}

/// Whether an address is on this computer.
fn here(address: &str) -> bool {
    let rest = address.split_once("://").map_or(address, |r| r.1);
    let host = rest.split(['/', '?']).next().unwrap_or("");
    let host = match host.strip_prefix('[') {
        Some(h) => h.split(']').next().unwrap_or(""),
        None => host.split(':').next().unwrap_or(""),
    };
    host == "localhost" || host.parse::<std::net::IpAddr>().is_ok_and(|a| a.is_loopback())
}

impl Provider {
    /// The same with its address in one form, if it can be one.
    pub fn checked(mut self) -> Result<Self, Fault> {
        self.address = self.address.trim().trim_end_matches('/').to_string();
        let a = &self.address;
        if a.chars().any(|c| c.is_control() || c.is_whitespace() || c == '@') {
            return Err(fault("ai_address", "not an address"));
        }
        if !(a.starts_with("https://") && a.len() > 8 || a.starts_with("http://") && here(a)) {
            return Err(fault("ai_address", "https:// is needed, or a program on this computer"));
        }
        Ok(self)
    }

    /// Whether it is on this computer: nothing leaves it then.
    pub fn is_here(&self) -> bool {
        here(&self.address)
    }

    /// Where its key is kept: by the address, so that it goes to no other.
    pub fn place(&self) -> String {
        format!("assistant {}", self.address)
    }

    /// What the log and the marks on cells call it.
    pub fn name(&self) -> String {
        match self.dialect {
            Dialect::Claude => "Claude".into(),
            Dialect::Chat => self.model.chars().filter(|c| !c.is_control()).take(40).collect(),
        }
    }

    fn ask(&self, method: &str, path: &str, key: Option<&str>, body: Option<&Value>) -> Result<Value, Fault> {
        let url = format!("{}/{path}", self.address);
        let bearer = key.map(|k| format!("Bearer {k}"));
        let mut headers = vec![("Accept", "application/json")];
        if body.is_some() {
            headers.push(("Content-Type", "application/json"));
        }
        match self.dialect {
            Dialect::Claude => {
                headers.push(("anthropic-version", VERSION));
                headers.extend(key.map(|k| ("x-api-key", k)));
            }
            Dialect::Chat => headers.extend(bearer.as_deref().map(|b| ("Authorization", b))),
        }
        let body = body.map(|b| b.to_string().into_bytes());
        let request = Request {
            method,
            url: &url,
            headers: &headers,
            body: body.as_deref(),
            // It thinks before the first byte comes, and one on this computer
            // may be slow.
            timeout: Duration::from_secs(600),
            total: Some(Duration::from_secs(900)),
            agent: "nucleus-workbook",
            ..Request::default()
        };
        let mut again = 0;
        loop {
            let r = nucleus_http::send(&request).map_err(|e| fault("ai_unreachable", e.message))?;
            if r.status == 200 {
                let bad = |e: serde_json::Error| fault("ai_failed", format!("not an answer: {e}"));
                return serde_json::from_slice(&r.body).map_err(bad);
            }
            if again < 2
                && let Some(wait) = worth_waiting(&r, again)
            {
                again += 1;
                std::thread::sleep(wait);
                continue;
            }
            return Err(refused(&r));
        }
    }

    /// The models there are.
    pub fn models(&self, key: Option<&str>) -> Result<Vec<String>, Fault> {
        let path = match self.dialect {
            Dialect::Claude => "models?limit=100",
            Dialect::Chat => "models",
        };
        let v = self.ask("GET", path, key, None)?;
        let of = |m: &Value| m["id"].as_str().map(String::from);
        Ok(v["data"].as_array().into_iter().flatten().filter_map(of).collect())
    }

    /// What a user says, as it is kept among what was said.
    pub fn said(text: &str) -> Value {
        json!({"role": "user", "content": text})
    }

    /// What tools gave, by the calls' ids; whether it is an error.
    pub fn given(&self, results: Vec<(String, String, bool)>) -> Vec<Value> {
        match self.dialect {
            Dialect::Claude => {
                let of = |(id, text, bad): (String, String, bool)| json!({"type": "tool_result", "tool_use_id": id, "content": text, "is_error": bad});
                vec![json!({"role": "user", "content": results.into_iter().map(of).collect::<Vec<_>>()})]
            }
            Dialect::Chat => results
                .into_iter()
                .map(|(id, text, _)| json!({"role": "tool", "tool_call_id": id, "content": text}))
                .collect(),
        }
    }

    /// Asks for what comes next.
    pub fn next(
        &self,
        key: Option<&str>,
        system: &str,
        tools: &[Value],
        said: &[Value],
    ) -> Result<Answer, Fault> {
        match self.dialect {
            Dialect::Claude => {
                let tool = |t: &Value| json!({"name": t["name"], "description": t["description"], "input_schema": t["inputSchema"]});
                let body = json!({
                    "model": self.model,
                    "max_tokens": MOST,
                    "system": system,
                    "tools": tools.iter().map(tool).collect::<Vec<_>>(),
                    "messages": said,
                    // What was said before is read again for a tenth of its price.
                    "cache_control": {"type": "ephemeral"},
                });
                claude(&self.ask("POST", "messages", key, Some(&body))?)
            }
            Dialect::Chat => {
                let tool = |t: &Value| {
                    json!({"type": "function", "function": {"name": t["name"], "description": t["description"],
                                                            "parameters": t["inputSchema"]}})
                };
                let mut messages = vec![json!({"role": "system", "content": system})];
                messages.extend_from_slice(said);
                let body = json!({"model": self.model, "messages": messages,
                                  "tools": tools.iter().map(tool).collect::<Vec<_>>()});
                chat(&self.ask("POST", "chat/completions", key, Some(&body))?)
            }
        }
    }
}

/// How long to wait before asking once more, if that may help.
fn worth_waiting(r: &Response, again: u32) -> Option<Duration> {
    match r.header("x-should-retry") {
        Some("false") => return None,
        Some("true") => {}
        _ if !matches!(r.status, 408 | 409 | 429 | 500..) => return None,
        _ => {}
    }
    let wait = r.retry_after().unwrap_or(Duration::from_secs(1 << again));
    // The user is waiting too.
    (wait <= Duration::from_secs(20)).then_some(wait)
}

fn refused(r: &Response) -> Fault {
    let said = serde_json::from_slice::<Value>(&r.body).ok();
    let said = said.as_ref().and_then(|v| v["error"]["message"].as_str().or(v["error"].as_str()));
    let why = said.map_or_else(|| r.body_text(300), |s| s.chars().take(300).collect());
    let code = match r.status {
        401 | 403 => "ai_key",
        402 => "ai_paid",
        404 => "ai_no_model",
        429 | 529 => "ai_busy",
        _ => "ai_failed",
    };
    fault(code, if why.is_empty() { format!("status {}", r.status) } else { why })
}

fn sum(v: &Value, names: &[&str]) -> u64 {
    names.iter().filter_map(|n| v[n].as_u64()).sum()
}

fn cut() -> Fault {
    fault("ai_cut", "the answer was too long")
}

fn claude(v: &Value) -> Result<Answer, Fault> {
    // Tools are used only if the answer is whole.
    match v["stop_reason"].as_str().unwrap_or_default() {
        "end_turn" | "tool_use" | "stop_sequence" => {}
        "refusal" => return Err(fault("ai_refused", "it declined to answer")),
        "max_tokens" | "model_context_window_exceeded" => return Err(cut()),
        other => return Err(fault("ai_failed", format!("it stopped: {other}"))),
    }
    let blocks = v["content"].as_array().cloned().unwrap_or_default();
    let mut text = String::new();
    let mut calls = vec![];
    for b in &blocks {
        match b["type"].as_str() {
            Some("text") => text += b["text"].as_str().unwrap_or_default(),
            Some("tool_use") => calls.push(Call {
                id: b["id"].as_str().unwrap_or_default().into(),
                tool: b["name"].as_str().unwrap_or_default().into(),
                with: Ok(b["input"].clone()),
            }),
            _ => {}
        }
    }
    let u = &v["usage"];
    let used =
        sum(u, &["input_tokens", "output_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"]);
    Ok(Answer { message: json!({"role": "assistant", "content": blocks}), text, calls, used })
}

fn chat(v: &Value) -> Result<Answer, Fault> {
    let c = &v["choices"][0];
    match c["finish_reason"].as_str().unwrap_or_default() {
        "length" => return Err(cut()),
        "content_filter" => return Err(fault("ai_refused", "it declined to answer")),
        _ => {}
    }
    let m = &c["message"];
    if !m.is_object() {
        return Err(fault("ai_failed", "no message came"));
    }
    if let Some(why) = m["refusal"].as_str() {
        return Err(fault("ai_refused", why));
    }
    let text = m["content"].as_str().unwrap_or_default().to_string();
    let mut message = json!({"role": "assistant", "content": text});
    let mut calls = vec![];
    if let Some(all) = m["tool_calls"].as_array().filter(|a| !a.is_empty()) {
        message["tool_calls"] = m["tool_calls"].clone();
        for t in all {
            let written = t["function"]["arguments"].as_str().unwrap_or("{}");
            let written = if written.trim().is_empty() { "{}" } else { written };
            calls.push(Call {
                id: t["id"].as_str().unwrap_or_default().into(),
                tool: t["function"]["name"].as_str().unwrap_or_default().into(),
                with: serde_json::from_str(written).map_err(|e| format!("The arguments are not JSON: {e}")),
            });
        }
    }
    Ok(Answer { message, text, calls, used: sum(&v["usage"], &["prompt_tokens", "completion_tokens"]) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_goes_only_over_tls_or_nowhere() {
        let is = |address: &str| {
            Provider { dialect: Dialect::Chat, address: address.into(), model: "m".into() }.checked()
        };
        assert!(is("https://api.openai.com/v1/").is_ok_and(|p| p.address.ends_with("/v1") && !p.is_here()));
        for a in ["http://localhost:11434/v1", "http://127.0.0.1:1234/v1", "http://[::1]:1/v1"] {
            assert!(is(a).unwrap().is_here(), "{a}");
        }
        for a in [
            "http://api.openai.com/v1",
            "http://localhost.example.com/v1",
            "http://localhost@example.com/v1",
            "https://",
            "ftp://localhost",
            "https://a b",
        ] {
            assert_eq!(is(a).unwrap_err().code, "ai_address", "{a}");
        }
    }

    #[test]
    fn an_answer_that_is_not_whole_uses_no_tool() {
        let call = json!([{"type": "tool_use", "id": "1", "name": "compute", "input": {}}]);
        for (stop, code) in
            [("max_tokens", "ai_cut"), ("refusal", "ai_refused"), ("schema_enforcement_failed", "ai_failed")]
        {
            let e = claude(&json!({"stop_reason": stop, "content": call})).err().unwrap();
            assert_eq!(e.code, code);
        }
        assert_eq!(claude(&json!({"stop_reason": "tool_use", "content": call})).ok().unwrap().calls.len(), 1);
    }
}
