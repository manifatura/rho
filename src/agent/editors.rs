//! Which tools change files. OpenAI's models are trained on `apply_patch`; the others get `edit` and `write`.
//! rho has all three, and each model call is offered the ones that suit its model.

use manifatura::{Hooks, Tool, hook};

/// The tool whose name stands for all three in rules, hooks and subagents' `tools`: what is said of `apply_patch`
/// holds for every way of changing a file, whichever the model gets.
pub(crate) const PATCH: &str = "apply_patch";

/// Whether the tool called `name` changes files.
pub(crate) fn is_editor(name: &str) -> bool {
    matches!(name, PATCH | "edit" | "write")
}

/// The other name rules may use for `tool`: `apply_patch` for `edit` and `write`, `mcp__<server>__<tool>` for an
/// MCP server's.
pub(crate) fn alias(tool: &Tool) -> Option<String> {
    manifatura::actions::tool_alias(tool)
        .or_else(|| is_editor(tool.name()).then(|| PATCH.to_owned()))
}

/// A subagent's `tools` with every tool that changes files, when they name one.
pub(crate) fn with_all(mut tools: Vec<String>) -> Vec<String> {
    if tools.iter().any(|name| is_editor(name)) {
        tools.retain(|name| !is_editor(name));
        tools.extend([PATCH, "edit", "write"].map(str::to_owned));
    }
    tools
}

/// Whether `model`, an id with its provider, is one of OpenAI's, wherever it runs: `openai/…`,
/// `openrouter/openai/…`, or a server's `gpt-oss-20b`.
fn patches(model: &str) -> bool {
    let name = model.rsplit('/').next().unwrap_or_default();
    model.split('/').any(|part| part == "openai") || name.starts_with("gpt-")
}

/// Offers each model call the editing tools that suit its model, then takes out of the instructions the guidelines
/// of the tools it is not offered. Goes after the hooks that hide tools.
pub(crate) fn hooks() -> Hooks {
    Hooks::new().on(|mut step: hook::Step, cx| {
        let patches = cx.status().model.as_deref().is_some_and(patches);
        step.tools
            .retain(|tool| !is_editor(tool.name()) || (tool.name() == PATCH) == patches);
        for tool in cx.agent().tool_list() {
            let Some(guideline) = tool.guideline() else {
                continue;
            };
            if !step.tools.iter().any(|t| t.guideline() == Some(guideline)) {
                let line = format!("\n- {guideline}");
                step.instructions = step.instructions.replacen(&line, "", 1);
            }
        }
        async move { step }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::policy::AutoMode;
    use manifatura::policy::{Policy, Rules};
    use manifatura::skills::SkillSet;
    use manifatura::testing::ScriptedProvider;
    use manifatura::tools::Local;
    use manifatura::tools::exec::Exec;
    use manifatura::{Agent, Runtime, SessionId};

    #[test]
    fn openais_models_get_the_patch_tool_wherever_they_run() {
        for model in [
            "openai/gpt-5.6",
            "openai/o3",
            "openrouter/openai/gpt-5.6",
            "server/gpt-oss-20b",
        ] {
            assert!(patches(model), "{model}");
        }
        for model in [
            "anthropic/claude-sonnet-5-6",
            "openrouter/z-ai/glm-5.3-flash",
            "server/qwen3-coder",
            "",
        ] {
            assert!(!patches(model), "{model}");
        }
    }

    #[test]
    fn naming_one_editing_tool_names_them_all() {
        let named = |names: &[&str]| with_all(names.iter().map(|n| n.to_string()).collect());
        assert_eq!(named(&["read", "grep"]), ["read", "grep"]);
        for one in [PATCH, "edit", "write"] {
            assert_eq!(named(&[one, "read"]), ["read", PATCH, "edit", "write"]);
        }
    }

    /// The tools and the instructions `model` is sent, with `deny` in your rules.
    async fn offered(model: &str, deny: &[&str]) -> (Vec<String>, String) {
        let env = Local::new(std::env::temp_dir()).unwrap();
        let exec = Exec::new();
        let changes = crate::tools::command::Changes::new(manifatura::snapshots::Snapshots::new(
            std::env::temp_dir().join("rho-editors-unused"),
        ));
        let tools = crate::agent::tools::built_in(&exec, &changes);
        let base = include_str!("../system.md");
        let text =
            crate::agent::prompt::instructions(base, &tools, &[], &SkillSet::default(), &env);
        let rules = Rules {
            deny: deny.iter().map(|r| r.to_string()).collect(),
            ..Rules::default()
        };
        let policy = Policy::new()
            .tool_alias(alias)
            .rules("yours", &rules)
            .unwrap();
        let agent = Agent::new(text)
            .model(model)
            .tools(tools)
            .hooks(policy.hide_denied())
            .hooks(hooks());
        let provider = ScriptedProvider::new().text("ok");
        let runtime = Runtime::builder()
            .provider(provider.clone())
            .env(env)
            .build();
        let session = runtime.session(&agent, SessionId::from("s"));
        session.prompt("go").await.unwrap().wait().await.unwrap();
        let request = provider.requests().remove(0);
        let names = request.tools.iter().map(|t| t.name.clone()).collect();
        (names, request.system)
    }

    #[tokio::test]
    async fn a_model_is_offered_and_told_about_its_own_editing_tools_only() {
        let (tools, prompt) = offered("server/z-ai/glm-5.3-flash", &[]).await;
        assert!(tools.contains(&"edit".into()) && tools.contains(&"write".into()));
        assert!(!tools.contains(&PATCH.into()));
        assert!(
            prompt.contains("with `edit`") && !prompt.contains(PATCH),
            "{prompt}"
        );

        let (tools, prompt) = offered("openai/gpt-5.6", &[]).await;
        assert!(tools.contains(&PATCH.into()));
        assert!(!tools.iter().any(|t| t == "edit" || t == "write"));
        assert!(
            prompt.contains(PATCH) && !prompt.contains("`edit`"),
            "{prompt}"
        );
    }

    #[tokio::test]
    async fn a_denied_tool_is_not_in_the_instructions() {
        for model in ["server/z-ai/glm-5.3-flash", "openai/gpt-5.6"] {
            let (tools, prompt) = offered(model, &["web_fetch", PATCH]).await;
            assert!(!tools.iter().any(|t| t == "web_fetch" || is_editor(t)));
            for name in ["web_fetch", PATCH, "`edit`", "`write`"] {
                assert!(!prompt.contains(name), "{name}: {prompt}");
            }
            assert!(prompt.contains("Search file contents with `grep`"));
        }
    }

    #[tokio::test]
    async fn a_rule_for_apply_patch_holds_for_edit_and_write() {
        use manifatura::actions::{Actions, Approvals};
        let dir = std::env::temp_dir().join(format!("rho-editors-{}", manifatura::new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let rules = Rules {
            deny: vec!["apply_patch".into()],
            ..Rules::default()
        };
        let exec = Exec::new();
        let workspace = crate::trust::WorkspaceRules::load(&dir, &dir, Default::default()).unwrap();
        for (rules, runs) in [(rules, false), (Rules::default(), true)] {
            let policy = crate::agent::policy::policy(
                &rules,
                &workspace,
                &[],
                &dir.join("config.toml"),
                &dir,
                &exec,
                &AutoMode::default(),
                false,
                &mut Vec::new(),
            )
            .unwrap();
            let provider = ScriptedProvider::new()
                .call(
                    "write",
                    serde_json::json!({"path": "a.txt", "content": "x"}),
                )
                .text("done");
            let runtime = Runtime::builder()
                .provider(provider)
                .runner(
                    Actions::new()
                        .authorize(policy)
                        .approvals(&Approvals::new()),
                )
                .env(Local::new(&dir).unwrap())
                .build();
            let agent = Agent::new("x")
                .model("server/m")
                .tool(crate::tools::patch::write());
            let session = runtime.session(&agent, SessionId::from("s"));
            session.prompt("go").await.unwrap().wait().await.unwrap();
            assert_eq!(dir.join("a.txt").exists(), runs);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
