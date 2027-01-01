//! Headless / scriptable execution for rho (`rho -p`, `--json`, `--attach`, `--auto`, plus
//! `rho waits`, `rho approve`, and `rho deny`), backed by `manifatura-durable`.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result, bail, ensure};
use manifatura::durable::{DurableApprovals, Storage};
use manifatura::store::JsonlStore;
use manifatura::tools::exec::Exec;
use manifatura::{Event, TurnOutcome};
use serde::Serialize;
use serde_json::{Value, json};

use crate::agent::policy::{REMEMBER_EVERYWHERE, REMEMBER_HERE};
use crate::agent::{self, ChatOptions};
use crate::mcp::{self, Status};
use crate::provider::Connections;

/// Exit code returned when a headless turn suspends waiting for a durable approval.
pub(crate) const EXIT_SUSPENDED: i32 = 2;

/// Options for a single headless run (`rho -p`).
pub(crate) struct HeadlessOptions {
    /// Prompt text (`"-"` reads stdin; `""` resumes an existing session without adding a prompt).
    pub(crate) prompt: String,
    /// Emit newline-delimited JSON events and final outcome object instead of plain text.
    pub(crate) json: bool,
    /// Explicit `--attach` paths or URLs.
    pub(crate) attach: Vec<String>,
    /// Enable auto mode (allows non-guarded defaults without suspending; guards still suspend, unless skipped).
    pub(crate) auto: bool,
}

/// Runs one headless turn and returns a process exit code (`0` on reply, `2` on suspension).
pub(crate) async fn run(
    cwd: PathBuf,
    store: Arc<JsonlStore>,
    journal: Arc<dyn Storage>,
    mut chat: ChatOptions,
    mcp: Vec<(String, mcp::Entry)>,
    opts: HeadlessOptions,
) -> Result<i32> {
    let prompt = if opts.prompt == "-" {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .context("reading prompt from stdin")?;
        buf
    } else {
        opts.prompt
    };

    let mut attachments = Vec::new();
    for spec in &opts.attach {
        attachments.push(agent::media::resolve_attachment(spec, &cwd)?);
    }
    let (mentioned, mention_problems) = agent::media::extract_mentions(&prompt, &cwd);
    for problem in mention_problems {
        eprintln!("warning: {problem}");
    }
    attachments.extend(mentioned);

    chat.headless = true;
    let mut prepared =
        agent::prepare(cwd, store, journal, chat, mcp.clone(), Connections::load()).await?;
    prepared.auto.set(opts.auto);

    if prepared.connections.is_empty() {
        bail!("no provider connected; run `rho auth login` or set a provider API key");
    }
    // Listing the models is also how a provider learns each one's window and reasoning levels, which compaction
    // and efforts go by, so it happens even when `--model` names one.
    let (models, problems) = prepared.connections.models(&prepared.registry).await;
    for problem in problems {
        eprintln!("warning: could not list models: {problem}");
    }
    if prepared.model.is_empty() {
        let Some(first) = models.first() else {
            bail!("no model configured and no connected provider lists models; pass `--model`");
        };
        prepared.model = first.slug.clone();
        prepared.agent = prepared.agent.model(prepared.model.clone());
    }

    // Both new and resumed turns need the server tools before the session opens.
    for server in mcp::start(mcp).await {
        match &server.status {
            Status::NeedsSignIn => {
                eprintln!(
                    "warning: MCP server {:?} needs sign-in; run `rho mcp login {}`",
                    server.name, server.name
                );
            }
            Status::Failed(problem) => {
                eprintln!("warning: MCP server {:?}: {problem}", server.name);
            }
            _ => {}
        }
        prepared.set_mcp_status(&server.name, server.status);
    }

    let session = prepared.session();
    let session_id = prepared.id.clone();
    if !prepared.model.is_empty() {
        let _ = session.set_model(prepared.model.clone()).await;
    }
    if prepared.effort.is_some() {
        let _ = session.set_reasoning(prepared.effort.into()).await;
    }
    if !attachments.is_empty() {
        prepared.media.queue(&session_id, attachments);
    }

    let mut turn = if prompt.trim().is_empty() {
        session.resume().await?
    } else {
        session.prompt(prompt).await?
    };

    let mut streamed_any = false;
    let mut ended_with_newline = false;
    while let Some(ev) = turn.next_event().await {
        if opts.json {
            println!("{}", serde_json::to_string(&ev)?);
        } else if let Event::TextDelta { text, .. } = ev {
            streamed_any = true;
            ended_with_newline = text.ends_with('\n');
            print!("{text}");
            let _ = std::io::stdout().flush();
        }
    }
    let outcome = match turn.wait().await {
        Ok(outcome) => outcome,
        Err(error) => {
            if opts.json {
                println!(
                    "{}",
                    json!({
                        "type": "outcome",
                        "status": "error",
                        "session": session_id.as_str(),
                        "error": {"message": error.to_string()},
                    })
                );
            }
            return Err(error.into());
        }
    };

    let left = leave_running(&prepared.exec).await;
    match outcome {
        TurnOutcome::Replied(reply) => {
            if opts.json {
                println!(
                    "{}",
                    serde_json::to_string(&json!({
                        "type": "outcome",
                        "status": "completed",
                        "session": session_id.as_str(),
                        "turn": reply.turn,
                        "text": reply.text,
                        "usage": reply.usage,
                        "background": left,
                    }))?
                );
            } else if !streamed_any {
                if !reply.text.is_empty() {
                    println!("{}", reply.text);
                }
            } else if !ended_with_newline {
                println!();
            }
            say_left(&left);
            Ok(0)
        }
        TurnOutcome::Suspended(s) => {
            if opts.json {
                println!(
                    "{}",
                    serde_json::to_string(&json!({
                        "type": "outcome",
                        "status": "suspended",
                        "session": session_id.as_str(),
                        "turn": s.turn,
                        "kind": s.kind,
                        "data": s.data,
                        "usage": s.usage,
                        "background": left,
                    }))?
                );
            } else {
                if streamed_any && !ended_with_newline {
                    println!();
                }
                let token = s.data["token"].as_str().unwrap_or("<unknown>");
                let tool = s.data["tool"].as_str().unwrap_or("tool");
                eprintln!("Suspended ({}) waiting on `{tool}`.", s.kind);
                eprintln!("  Approve: rho approve {token}");
                if let Some(offer) = Offer::of(&s.data["data"]) {
                    eprintln!("  Always:  rho approve {token} {}", offer.flags());
                    eprintln!("           saves {}", offer.rules);
                }
                eprintln!("  Deny:    rho deny {token}");
                eprintln!("  Resume:  rho --resume {} -p \"\"", session_id.as_str());
            }
            say_left(&left);
            Ok(EXIT_SUSPENDED)
        }
        _ => Ok(0),
    }
}

/// A job the turn left running after rho exits.
#[derive(Debug, Serialize)]
struct Left {
    command: String,
    /// The process group it runs in.
    pid: Option<u32>,
    /// The file what it prints goes to, unless it was sent elsewhere.
    output: PathBuf,
}

/// Lets go of what the turn's commands put in the background (`server &`), so that it outlives rho. Commands whose
/// shell still runs stop with rho.
async fn leave_running(exec: &Exec) -> Vec<Left> {
    let mut left = Vec::new();
    for (session, job) in exec.watch().0 {
        if exec.release(&session, job.id).await {
            left.push(Left {
                command: job.command,
                pid: job.pid,
                output: job.output,
            });
        }
    }
    left
}

/// Says on stderr what was left running, and how to stop it.
fn say_left(left: &[Left]) {
    for job in left {
        eprintln!("Left running: {}", job.command);
        if let Some(pid) = job.pid {
            eprintln!("  Stop:    kill -- -{pid}");
        }
        eprintln!("  Output:  {}", job.output.display());
    }
}

/// Prints all pending durable waits in `journal`.
pub(crate) async fn waits(journal: &Arc<dyn Storage>, json_out: bool) -> Result<()> {
    let approvals = DurableApprovals::new(journal.clone());
    let pending = approvals.pending(None).await?;
    if json_out {
        println!("{}", serde_json::to_string(&pending)?);
        return Ok(());
    }
    if pending.is_empty() {
        println!("No pending approvals in this directory.");
        return Ok(());
    }
    for w in pending {
        println!(
            "{}  {}  {}  ({})",
            w.token,
            w.session.as_str(),
            w.tool,
            w.kind
        );
        if let Some(offer) = Offer::of(&w.data) {
            println!("  {} saves {}", offer.flags(), offer.rules);
        }
    }
    Ok(())
}

/// The rules a waiting call offers to always allow calls like it, and where they may be saved.
struct Offer {
    rules: String,
    here: bool,
    everywhere: bool,
}

impl Offer {
    /// What the rules said of the call when it began to wait; `None` when they offer nothing to remember, as a guard.
    fn of(data: &Value) -> Option<Self> {
        let texts = |field: &str| -> Vec<&str> {
            let list = data[field].as_array().into_iter().flatten();
            list.filter_map(Value::as_str).collect()
        };
        let (rules, places) = (texts("grants"), texts("places"));
        let offer = Self {
            rules: rules.join(", "),
            here: places.contains(&REMEMBER_HERE),
            everywhere: places.contains(&REMEMBER_EVERYWHERE),
        };
        (!rules.is_empty() && (offer.here || offer.everywhere)).then_some(offer)
    }

    /// The narrowest way to take it.
    fn flags(&self) -> &'static str {
        match self.here {
            true => "--always",
            false => "--always --everywhere",
        }
    }
}

/// How far an approval reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Approve {
    /// The call.
    Once,
    /// The same call, for the rest of its session.
    Session,
    /// Calls the rule it offers allows, in this workspace.
    Here,
    /// Those calls, in every workspace.
    Everywhere,
}

/// Approves a suspended durable wait `token` in `journal`, as far as `how` says. One that can't reach that far is left
/// waiting, with the reason: an answer never means more or less than you asked for.
pub(crate) async fn approve(journal: &Arc<dyn Storage>, token: &str, how: Approve) -> Result<()> {
    let approvals = DurableApprovals::new(journal.clone());
    let Some(wait) = approvals.find(token).await? else {
        bail!("no call waits with token `{token}`; `rho waits` lists them");
    };
    let offer = Offer::of(&wait.data);
    let and = match how {
        Approve::Once => {
            approvals.allow(token).await?;
            String::new()
        }
        Approve::Session => {
            ensure!(
                wait.data["scope"].is_string(),
                "this call can only be approved once: `rho approve {token}`"
            );
            approvals.allow_always(token).await?;
            ", and the same call for the rest of the session".into()
        }
        Approve::Here | Approve::Everywhere => {
            let Some(offer) = offer else {
                bail!(
                    "this call offers no rule to save; approve it once with `rho approve {token}`"
                );
            };
            let (place, offered) = match how {
                Approve::Here => (REMEMBER_HERE, offer.here),
                _ => (REMEMBER_EVERYWHERE, offer.everywhere),
            };
            ensure!(
                offered,
                "the rule {} can't be saved {place}; `rho approve {token} {}` can save it",
                offer.rules,
                offer.flags()
            );
            approvals.allow_and_remember_in(token, place).await?;
            format!("; resuming saves {} {place}", offer.rules)
        }
    };
    println!(
        "Approved `{}` for session {}{and}. Resume with:\n  rho --resume {} -p \"\"",
        wait.tool,
        wait.session.as_str(),
        wait.session.as_str()
    );
    Ok(())
}

/// Denies a suspended durable wait `token` in `journal`.
pub(crate) async fn deny(journal: &Arc<dyn Storage>, token: &str, reason: &str) -> Result<()> {
    let approvals = DurableApprovals::new(journal.clone());
    let wait = approvals.deny(token, reason).await?;
    println!(
        "Denied `{}` for session {}. Resume with:\n  rho --resume {} -p \"\"",
        wait.tool,
        wait.session.as_str(),
        wait.session.as_str()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use manifatura::actions::Approvals;
    use manifatura::durable::MemoryStorage;
    use manifatura::policy::{Effect, Policy};
    use manifatura::tools::Local;
    use manifatura::{Agent, MemoryStore, Runtime, SessionId, Tool, testing::ScriptedProvider};

    #[test]
    fn what_a_turn_put_in_the_background_outlives_rho() {
        let runs = |pid: u32| {
            let pid = pid.to_string();
            let ps = std::process::Command::new("ps")
                .args(["-o", "stat=", "-p", &pid])
                .output()
                .unwrap();
            let state = String::from_utf8_lossy(&ps.stdout).trim().to_owned();
            !state.is_empty() && !state.starts_with('Z')
        };
        let tokio = tokio::runtime::Runtime::new().unwrap();
        let (left, waited_on) = tokio.block_on(async {
            let exec = Exec::new();
            let p = ScriptedProvider::new()
                .call("exec_command", json!({"cmd": "sleep 30 &"}))
                .call(
                    "exec_command",
                    json!({"cmd": "sleep 30; echo", "yield_time_ms": 250}),
                )
                .text("It runs.");
            let rt = Runtime::builder()
                .provider(p)
                .env(Local::new(std::env::temp_dir()).unwrap())
                .model("m")
                .build();
            let agent = Agent::new("x").tools(exec.tools());
            let session = rt.session(&agent, SessionId::from("left"));
            session
                .prompt("start it")
                .await
                .unwrap()
                .wait()
                .await
                .unwrap();
            let left = leave_running(&exec).await;
            (left, exec.watch().0[0].1.pid.unwrap())
        });
        drop(tokio);
        assert_eq!(
            left.len(),
            1,
            "only the one put in the background: {left:?}"
        );
        assert_eq!(left[0].command, "sleep 30 &");
        let pid = left[0].pid.unwrap();
        // The shell is gone; what it started is in its group.
        let group = || {
            let group = format!("-{pid}");
            std::process::Command::new("kill")
                .args(["-0", "--", &group])
                .status()
                .unwrap()
                .success()
        };
        assert!(group(), "outlives the runtime");
        for _ in 0..200 {
            if !runs(waited_on) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert!(!runs(waited_on), "a command rho was still following stops");
        let _ = std::process::Command::new("kill")
            .args(["--", &format!("-{pid}")])
            .status();
    }

    #[tokio::test]
    async fn a_headless_call_the_rules_ask_about_waits_and_is_approved_across_resume() {
        let policy = Policy::new()
            .default(Effect::Ask)
            .default_for("read", Effect::Allow);
        let journal: Arc<dyn Storage> = Arc::new(MemoryStorage::new());
        let durable = crate::agent::durable(journal.clone());

        let read_runs = Arc::new(AtomicUsize::new(0));
        let exec_runs = Arc::new(AtomicUsize::new(0));
        let r_runs = read_runs.clone();
        let e_runs = exec_runs.clone();
        let read = Tool::new("read", "reads").run_json(json!({"type": "object"}), move |_, _| {
            r_runs.fetch_add(1, Ordering::SeqCst);
            async { Ok("ok") }
        });
        let exec =
            Tool::new("exec_command", "runs").run_json(json!({"type": "object"}), move |_, _| {
                e_runs.fetch_add(1, Ordering::SeqCst);
                async { Ok("ran") }
            });

        let p = ScriptedProvider::new()
            .calls(&[("read", json!({})), ("exec_command", json!({"cmd": "ls"}))])
            .text("finished");
        let rt = Runtime::builder()
            .provider(p)
            .store(Arc::new(MemoryStore::new()))
            .model("m")
            .runner(crate::agent::actions(
                policy,
                durable,
                &Approvals::new(),
                true,
            ))
            .build();
        let agent = Agent::new("x").tool(read).tool(exec);
        let session = rt.session(&agent, SessionId::from("h-1"));

        let susp = session
            .prompt("run ls")
            .await
            .unwrap()
            .wait()
            .await
            .unwrap()
            .into_suspended()
            .expect("suspended on exec_command");
        assert_eq!(susp.kind, "approval");
        assert_eq!(read_runs.load(Ordering::SeqCst), 1);
        assert_eq!(exec_runs.load(Ordering::SeqCst), 0);

        let token = susp.data["token"].as_str().unwrap();
        approve(&journal, token, Approve::Once).await.unwrap();

        let reply = session
            .resume()
            .await
            .unwrap()
            .wait()
            .await
            .unwrap()
            .into_reply()
            .expect("replied after approval");
        assert_eq!(reply.text, "finished");
        assert_eq!(read_runs.load(Ordering::SeqCst), 1);
        assert_eq!(exec_runs.load(Ordering::SeqCst), 1);
    }

    /// What `web_fetch` gives for a URL that redirects from 127.0.0.1 to localhost, headless under `policy`.
    async fn fetch_redirected(policy: Policy) -> String {
        use manifatura::Content;
        let durable = crate::agent::durable(Arc::new(MemoryStorage::new()));
        let port = crate::agent::policy::tests::redirecting_server().await;
        let url = format!("http://127.0.0.1:{port}/other");
        let rt = Runtime::builder()
            .provider(
                ScriptedProvider::new()
                    .call("web_fetch", json!({ "url": url }))
                    .text("done"),
            )
            .model("m")
            .runner(crate::agent::actions(
                policy,
                durable,
                &Approvals::new(),
                true,
            ))
            .build();
        let agent = Agent::new("x").tool(crate::agent::tools::web_fetch());
        let session = rt.session(&agent, SessionId::new());
        let turn = session.prompt("fetch").await.unwrap().wait().await;
        turn.unwrap().into_reply().expect("replied");
        session
            .history()
            .await
            .unwrap()
            .iter()
            .flat_map(|m| m.content.clone())
            .find_map(|c| match c {
                Content::ToolResult { output, .. } => Some(output),
                _ => None,
            })
            .expect("a result")
    }

    fn fetches() -> Policy {
        use manifatura::policy::{Resources, Rule};
        Policy::new()
            .resources("web_fetch", Resources::host("url"))
            .rule(Rule::resource("web_fetch", "127.0.0.1"), Effect::Allow)
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_headless_redirect_follows_the_rules_and_is_refused_where_they_ask() {
        use manifatura::policy::Rule;
        let host = || Rule::resource("web_fetch", "localhost");

        let denied = fetch_redirected(fetches().rule(host(), Effect::Deny)).await;
        assert!(denied.contains("rule `web_fetch(localhost)`"), "{denied}");

        let asks = fetch_redirected(fetches()).await;
        assert!(
            asks.contains("nobody can be asked while a tool runs"),
            "{asks}"
        );

        let allowed = fetch_redirected(fetches().rule(host(), Effect::Allow)).await;
        assert!(allowed.ends_with("\n\npage"), "{allowed}");
    }

    /// A turn calling `deploy` once under `policy`, in the session `s` of `store`, as a new process runs it.
    async fn deploy(
        policy: Policy,
        store: &Arc<MemoryStore>,
        approvals: &Approvals,
        headless: bool,
    ) -> TurnOutcome {
        let durable = crate::agent::durable(Arc::new(MemoryStorage::new()));
        let rt = Runtime::builder()
            .provider(
                ScriptedProvider::new()
                    .call("deploy", json!({}))
                    .text("done"),
            )
            .store(store.clone())
            .model("m")
            .runner(crate::agent::actions(policy, durable, approvals, headless))
            .build();
        let tool = Tool::new("deploy", "Deploys.")
            .run_json(json!({"type": "object"}), |_, _| async { Ok("ran") });
        let session = rt.session(&Agent::new("x").tool(tool), SessionId::from("s"));
        let turn = session.prompt("deploy").await.unwrap();
        turn.wait().await.unwrap()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn what_you_allowed_for_the_session_on_the_screen_holds_headless() {
        use manifatura::actions::{Answer, ApprovalEvent};
        let store = Arc::new(MemoryStore::new());
        let approvals = Approvals::new();
        let (a, mut events) = (approvals.clone(), approvals.subscribe());
        tokio::spawn(async move {
            while let Ok(event) = events.recv().await {
                if let ApprovalEvent::Requested(r) = event {
                    a.answer(&r.id, Answer::AllowAlways);
                }
            }
        });
        let on_screen = deploy(Policy::new(), &store, &approvals, false).await;
        on_screen.into_reply().expect("allowed on the screen");
        let headless = deploy(Policy::new(), &store, &Approvals::new(), true).await;
        headless.into_reply().expect("not asked about again");
    }

    #[tokio::test]
    async fn a_waiting_call_says_why() {
        let policy = Policy::new().guard("it changes production", |_, _| true);
        let store = Arc::new(MemoryStore::new());
        let turn = deploy(policy, &store, &Approvals::new(), true).await;
        let wait = turn.into_suspended().expect("waits");
        assert_eq!(wait.data["tool"], "deploy");
        assert_eq!(wait.data["data"]["input"], json!({}));
        assert_eq!(wait.data["data"]["reason"], "it changes production");
    }

    #[tokio::test]
    async fn resuming_an_empty_session_stops_without_a_model_call() {
        let provider = ScriptedProvider::new().text("hi");
        let durable = crate::agent::durable(Arc::new(MemoryStorage::new()));
        let rt = Runtime::builder()
            .provider(provider.clone())
            .model("m")
            .runner(crate::agent::actions(
                Policy::new(),
                durable,
                &Approvals::new(),
                true,
            ))
            .build();
        let session = rt.session(&Agent::new("x"), SessionId::new());
        let stopped = session.resume().await.unwrap().wait().await.unwrap_err();
        assert!(stopped.to_string().contains("no_history"), "{stopped}");
        assert!(provider.requests().is_empty());
    }

    /// A rule added while a call waits asks for itself: approving the call before it covers what was shown then.
    #[tokio::test]
    async fn a_rule_added_while_a_call_waits_is_asked_about() {
        let journal: Arc<dyn Storage> = Arc::new(MemoryStorage::new());
        let store = Arc::new(MemoryStore::new());
        let provider = ScriptedProvider::new()
            .call("deploy", json!({}))
            .text("done");
        let agent = Agent::new("x").tool(
            Tool::new("deploy", "Deploys.")
                .run_json(json!({"type": "object"}), |_, _| async { Ok("ran") }),
        );
        let session = |policy: Policy| {
            let durable = crate::agent::durable(journal.clone());
            let rt = Runtime::builder()
                .provider(provider.clone())
                .store(store.clone())
                .model("m")
                .runner(crate::agent::actions(
                    policy,
                    durable,
                    &Approvals::new(),
                    true,
                ))
                .build();
            rt.session(&agent, SessionId::from("s"))
        };
        let guarded = || Policy::new().guard("it changes production", |_, _| true);

        let turn = session(Policy::new()).prompt("deploy").await.unwrap();
        let wait = turn.wait().await.unwrap().into_suspended().unwrap();
        let token = wait.data["token"].as_str().unwrap();
        approve(&journal, token, Approve::Once).await.unwrap();

        let turn = session(guarded()).resume().await.unwrap();
        let wait = turn.wait().await.unwrap().into_suspended();
        let wait = wait.expect("the guard was never shown");
        assert_eq!(wait.data["data"]["reason"], "it changes production");
        let token = wait.data["token"].as_str().unwrap();
        approve(&journal, token, Approve::Once).await.unwrap();
        let turn = session(guarded()).resume().await.unwrap();
        assert!(turn.wait().await.unwrap().into_reply().is_some());
    }
}
