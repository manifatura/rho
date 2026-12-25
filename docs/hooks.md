# Hooks

A hook is a program of yours that rho runs on an event: before a tool call, after one, when you send a prompt, when a session starts or a turn ends. It can refuse a prompt or a call, add context for the model, or keep a turn going. Hooks follow the Agent Plugins portable hooks contract, so a hook written for Codex or Copilot runs unchanged.

## Adding one

Hooks go under `[hooks]` in your own `~/.config/rho/config.toml`, one table per hook:

```toml
[[hooks.PreToolUse]]
match = "exec_command(git push)"  # a rule, as under [rules]; every call when left out
command = ["~/bin/check-push"]    # gets the event as JSON on stdin, answers with JSON on stdout
timeout = "10s"                   # required: "500ms", "10s", "5m"
output = "64KiB"                  # required: what it may print, "16KiB", "1MiB" or a number of bytes
on_failure = "block"              # required: "ignore", or "block" to refuse the prompt or call
sandbox = "workspace"             # "workspace" (default), "read-only" or "off"
network = false                   # default true
writable = ["~/.cache"]           # where else it may write; default ~/.npm and ~/.cache
pass_env = ["GITHUB_TOKEN"]       # your variables it may see
```

`/hooks` lists the hooks rho has loaded.

Hooks come only from this file. A workspace's `.rho/config.toml` or `.rho/config.local.toml` can't add one, so a repository you clone can't make rho run a program. A hook runs in rho's sandbox, like an MCP server, unless it says `sandbox = "off"`.

## Events

| Event | When | What the hook can do |
| --- | --- | --- |
| `SessionStart` | A new session starts (a fork too; not a resume or a subagent) | Add context, kept and added again after compaction |
| `UserPromptSubmit` | You send a prompt or steer | Refuse it (`deny`), add context |
| `PreToolUse` | Before a tool call | Refuse it (`deny`), add context; `allow` only means no objection |
| `PostToolUse` | After a tool call | Add context |
| `Stop` | A turn ends | Keep it going (`continue`, with `reason` as the next message) |

## Answering

The hook gets the event as JSON on its standard input.

- **Exit 0 and print nothing** to have no opinion.
- **Exit 0 and print a JSON object** to answer, with `decision`, `reason` and `additional_context`.
- **Anything else is a failure:** another exit code, running past `timeout`, printing past `output`, output that isn't a JSON object, or a decision the event doesn't take. `on_failure = "ignore"` treats a failure as no opinion; `"block"` refuses the prompt or the call.

When several hooks run on one event, any `deny` refuses, contexts are added in the order the hooks are listed, and `continue` reasons are joined. Context reaches the model as a note. A hook can't change a tool's input or result.

An example that refuses `git push` to `main`:

```sh
#!/bin/sh
# ~/bin/check-push: a PreToolUse hook.
if grep -q '"git push[^"]*main' ; then
  echo '{"decision": "deny", "reason": "push to a branch and open a pull request"}'
fi
```
