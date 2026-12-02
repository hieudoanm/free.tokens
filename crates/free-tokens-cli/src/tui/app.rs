//! `free-tokens tui` — interactive chat client. Sends messages through the
//! in-process failover router (same path as `/v1/chat/completions`), so key
//! benches and provider failover apply here too. Ported from omni's
//! `openrouter code` TUI, minus the agentic tool-call loop.

use crate::tui::chat::{self, ChatInput, ChatLog, ChatView, Role};
use crate::tui::{AppEvent, TuiApp, key_name};
use anyhow::Result;
use free_tokens_core::router::{Router, RouterError, UpstreamReply};
use free_tokens_core::server::AppState;
use free_tokens_core::types::{ChatCompletionRequest, ChatMessage, ModelEntry};
use ratatui::text::Line;
use serde_json::{Map, Value};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

enum AsyncMsg {
    Chat(Result<Value, String>),
    Models(Vec<ModelEntry>),
}

pub struct App {
    log: ChatLog,
    input: ChatInput,
    messages: Vec<ChatMessage>,
    model: String,
    models: Vec<ModelEntry>,
    loading: bool,
    tokens: i64,
    rx: Option<Receiver<AsyncMsg>>,
    waiting_prefix: bool,
    spinner_start: Instant,
    state: AppState,
}

const COMMANDS: &[(&str, &str)] = &[
    ("/help", "Show commands"),
    ("/models", "List catalog models"),
    ("/model", "Switch model (/model N or /model <id>)"),
    ("/new", "Clear conversation"),
    ("/undo", "Remove last exchange"),
    ("/usage", "Token usage totals"),
    ("/exit", "Quit"),
];

const HELP: &str = "Slash commands:\n\
- /help     - Show help\n\
- /models   - List catalog models\n\
- /model N  - Switch to model by number (after /models)\n\
- /model ID - Switch by model id or unique substring\n\
- /new      - Clear conversation\n\
- /undo     - Remove last exchange\n\
- /usage    - Token usage totals\n\
- /exit     - Quit";

pub fn run(state: AppState, model: String) -> Result<()> {
    let mut app = App {
        log: ChatLog::new(),
        input: ChatInput::new(),
        messages: Vec::new(),
        model: model.clone(),
        models: Vec::new(),
        loading: false,
        tokens: 0,
        rx: None,
        waiting_prefix: false,
        spinner_start: Instant::now(),
        state,
    };
    app.log.push(
        Role::Assistant,
        format!("free.tokens — {model}\n\nType a message, or /help for commands. /exit to quit."),
    );
    crate::tui::run(app)
}

fn user_message(text: &str) -> ChatMessage {
    ChatMessage {
        role: "user".into(),
        content: Some(Value::String(text.to_string())),
        name: None,
        tool_calls: None,
        tool_call_id: None,
        extra: Map::new(),
    }
}

/// Extract displayable text from an OpenAI message `content` value, which may
/// be a plain string or an array of typed parts.
fn content_text(content: Option<&Value>) -> String {
    match content {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

impl App {
    fn send_to_api(&mut self) {
        self.loading = true;
        self.spinner_start = Instant::now();
        let req = ChatCompletionRequest {
            model: self.model.clone(),
            messages: self.messages.clone(),
            stream: None,
            extra: Map::new(),
        };
        let router: Arc<Router> = self.state.router.clone();
        let store = self.state.store.clone();
        let (tx, rx) = channel::<AsyncMsg>();
        tokio::spawn(async move {
            let guard = store.read().await;
            let res = match router.chat_completions(&guard, &req).await {
                Ok(UpstreamReply::Json { status, body }) => {
                    if (200..300).contains(&status) {
                        Ok(body)
                    } else {
                        Err(format!("HTTP {status}: {}", body))
                    }
                }
                Ok(UpstreamReply::Stream { .. }) => Err("unexpected stream reply".into()),
                Err(RouterError::ModelNotFound(m)) => {
                    Err(format!("model '{m}' not served by any configured provider"))
                }
                Err(RouterError::NoCredentials(m)) => Err(format!(
                    "no credentials for providers serving '{m}' — run `free-tokens keys add`"
                )),
                Err(RouterError::AllFailed(m)) => Err(format!("all upstream attempts failed: {m}")),
            };
            let _ = tx.send(AsyncMsg::Chat(res));
        });
        self.rx = Some(rx);
    }

    fn append_user_message(&mut self, text: &str) {
        self.messages.push(user_message(text));
        self.log.push(Role::User, text);
    }

    fn fetch_models(&mut self) {
        let catalog = self.state.catalog.clone();
        let (tx, rx) = channel();
        tokio::spawn(async move {
            let _ = tx.send(AsyncMsg::Models(catalog.models().await));
        });
        self.rx = Some(rx);
    }

    fn switch_model(&mut self, model: String) {
        if model == self.model {
            self.log
                .push(Role::Assistant, format!("Already using `{model}`"));
        } else {
            self.model = model.clone();
            self.messages.clear();
            self.log
                .push(Role::Assistant, format!("Switched to `{model}`"));
        }
    }

    fn handle_slash(&mut self, cmd: &str) -> bool {
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        match parts[0] {
            "/help" => self.log.push(Role::Assistant, HELP),
            "/models" => {
                self.log.push(Role::Assistant, "Fetching catalog models...");
                self.fetch_models();
            }
            "/model" => {
                if parts.len() < 2 {
                    self.log.push(
                        Role::Error,
                        "Usage: /model N or /model <id>  (run /models first for the list)",
                    )
                } else {
                    self.handle_model_arg(parts[1]);
                }
            }
            "/new" => {
                self.messages.clear();
                self.log.clear();
            }
            "/undo" => {
                if let Some(pos) = self.messages.iter().rposition(|m| m.role == "user") {
                    self.messages.truncate(pos);
                }
                if self.log.len() >= 2 {
                    self.log.truncate(self.log.len() - 2);
                } else if self.log.len() == 1 {
                    self.log.clear();
                }
            }
            "/usage" => {
                let s = free_tokens_core::usage::summary();
                self.log
                    .push(Role::Assistant, free_tokens_core::usage::format_summary(&s));
            }
            "/exit" => return true,
            other => self
                .log
                .push(Role::Error, format!("Unknown command: {other}\nTry /help")),
        }
        false
    }

    fn handle_model_arg(&mut self, arg: &str) {
        if let Ok(n) = arg.parse::<usize>() {
            if n >= 1 && n <= self.models.len() {
                let m = self.models[n - 1].id.clone();
                self.switch_model(m);
            } else {
                self.log.push(
                    Role::Error,
                    format!("No model #{n} — run /models to see the list"),
                );
            }
            return;
        }
        let q = arg.to_lowercase();
        let exact: Vec<&ModelEntry> = self
            .models
            .iter()
            .filter(|m| m.id.to_lowercase() == q)
            .collect();
        if let [m] = exact.as_slice() {
            self.switch_model(m.id.clone());
            return;
        }
        let matches: Vec<&ModelEntry> = self
            .models
            .iter()
            .filter(|m| m.id.to_lowercase().contains(&q))
            .collect();
        match matches.len() {
            0 => self.log.push(
                Role::Error,
                format!("No model matching '{arg}' — run /models to list the catalog"),
            ),
            1 => self.switch_model(matches[0].id.clone()),
            _ => {
                let mut buf = format!("'{arg}' matches {} models:\n", matches.len());
                for m in matches.iter().take(10) {
                    buf.push_str(&format!("  {}\n", m.id));
                }
                if matches.len() > 10 {
                    buf.push_str(&format!("  … and {} more\n", matches.len() - 10));
                }
                self.log.push(Role::Error, buf);
            }
        }
    }

    fn report_models(&mut self, models: Vec<ModelEntry>) {
        self.models = models;
        if self.models.is_empty() {
            self.log.push(
                Role::Error,
                "Catalog is empty — add a provider key (`free-tokens keys add`) or run `free-tokens models --refresh`.",
            );
            return;
        }
        const SHOW: usize = 100;
        let mut buf = String::from("Catalog models:\n\n");
        for (i, m) in self.models.iter().take(SHOW).enumerate() {
            let mark = if m.id == self.model { ">" } else { " " };
            let provs: Vec<&str> = m.providers.keys().map(String::as_str).collect();
            buf.push_str(&format!(
                "  {mark} {:3}. {:<48} [{}]\n",
                i + 1,
                m.id,
                provs.join(", ")
            ));
        }
        if self.models.len() > SHOW {
            buf.push_str(&format!(
                "\n… and {} more — use /model <id> to match by name.\n",
                self.models.len() - SHOW
            ));
        }
        buf.push_str(&format!("\nTotal: {} models\n", self.models.len()));
        buf.push_str("/model N to switch by number, /model <id> by name.");
        self.log.push(Role::Assistant, buf);
    }

    fn handle_chat_result(&mut self, res: Result<Value, String>) {
        self.loading = false;
        match res {
            Err(e) => self.log.push(Role::Error, e),
            Ok(resp) => {
                if let Some(total) = resp.pointer("/usage/total_tokens").and_then(|t| t.as_i64()) {
                    self.tokens += total;
                }
                let Some(choice0) = resp.pointer("/choices/0").cloned() else {
                    self.log.push(Role::Error, "no choices returned");
                    return;
                };
                let Some(message) = choice0.get("message") else {
                    self.log.push(Role::Error, "no choices returned");
                    return;
                };
                let Ok(msg) = serde_json::from_value::<ChatMessage>(message.clone()) else {
                    self.log.push(Role::Error, "unparseable assistant message");
                    return;
                };
                self.messages.push(msg.clone());
                let text = content_text(msg.content.as_ref());
                if text.is_empty() {
                    self.log.push(Role::Assistant, "(empty response)");
                } else {
                    self.log.push(Role::Assistant, text);
                }
            }
        }
    }
}

impl TuiApp for App {
    fn draw(&mut self, frame: &mut ratatui::Frame) {
        let area = frame.area();
        let mut view = ChatView {
            log: &mut self.log,
            input: &self.input,
            loading: self.loading,
            spinner_frame: chat::spinner_frame(self.spinner_start.elapsed()),
            token_count: self.tokens,
            model_label: format!("free.tokens - {}", self.model),
            commands: COMMANDS,
            extra_lines: Vec::<Line<'static>>::new(),
            width: area.width,
        };
        chat::draw_chat(frame, &mut view);
    }

    fn handle(&mut self, ev: AppEvent) -> bool {
        match ev {
            AppEvent::Mouse(m) => {
                chat::handle_mouse(&mut self.log, &m);
            }
            AppEvent::Tick => {
                if let Some(rx) = &self.rx {
                    match rx.try_recv() {
                        Ok(msg) => {
                            self.rx = None;
                            match msg {
                                AsyncMsg::Chat(res) => self.handle_chat_result(res),
                                AsyncMsg::Models(models) => self.report_models(models),
                            }
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => {}
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            self.rx = None;
                            self.loading = false;
                        }
                    }
                }
            }
            AppEvent::Key(k) => {
                if self.loading {
                    if let Some(name) = key_name(&k) {
                        if name == "esc" || name == "ctrl+c" {
                            return true;
                        }
                    }
                    return false;
                }
                if let Some(name) = key_name(&k) {
                    if self.waiting_prefix {
                        self.waiting_prefix = false;
                        match name.as_str() {
                            "q" => return true,
                            "?" => {
                                self.log.push(
                                    Role::Assistant,
                                    "Keys: enter to send · ctrl+x ? help · esc / ctrl+c quit",
                                );
                            }
                            _ => {}
                        }
                        return false;
                    }
                    match name.as_str() {
                        "esc" | "ctrl+c" => return true,
                        "ctrl+x" => self.waiting_prefix = true,
                        _ => {
                            if let Some(text) = self.input.handle_key(&k) {
                                if text.starts_with('/') {
                                    if self.handle_slash(&text) {
                                        return true;
                                    }
                                } else {
                                    self.append_user_message(&text);
                                    self.input.reset();
                                    self.send_to_api();
                                }
                            }
                        }
                    }
                }
            }
        }
        false
    }

    fn tick_interval(&self) -> Option<Duration> {
        Some(Duration::from_millis(80))
    }
}
