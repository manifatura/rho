# Configuration

rho is configured in one file, `~/.config/rho/config.toml` (`$XDG_CONFIG_HOME/rho/config.toml` if that is set). rho writes some of it for you: the model and effort you choose, the theme, and the rules you ask it to remember. Everything is optional.

```toml
model = "openai/gpt-5.2"  # where new sessions start; /models writes it
effort = "medium"         # and at this effort, when the model has it
context_window = 131072   # the model's window in tokens, when the provider doesn't say
mouse = true              # default; false leaves the mouse to the terminal
theme = "default"         # or dracula, or a theme of your own (themes.md)
sidebar = false           # start with the sidebar open (Ctrl-B toggles it)
compat = ["claude"]       # also read .claude/skills and ~/.claude/skills
skill_dirs = ["~/shared/skills"]  # more folders of skills (skills.md)

[rules]                   # what runs without asking, what asks, what never runs (safety.md)
allow = ["exec_command(cargo test)", "mcp__exa__*"]
deny = ["exec_command(git push)"]

[rules.agents.researcher] # rules for one subagent only (subagents.md)
deny = ["mcp__github__*"]

[mcp.exa]                 # an MCP server (mcp.md)
url = "https://mcp.exa.ai/mcp"

[[hooks.PreToolUse]]      # a program run on an event (hooks.md)
match = "exec_command(git push)"
command = ["~/bin/check-push"]
timeout = "10s"
output = "64KiB"
on_failure = "block"

[commands.env]            # which of your variables the agent's commands get (below)
pass = ["NPM_TOKEN"]      # one that looks like a secret, given to commands anyway
```

An unknown key is an error, so a typo is reported rather than ignored.

## The workspace's files

A workspace can have two files of its own, in `.rho/` at its root. They hold only what is safe for a repository to bring: rules and skill settings, never MCP servers, hooks or anything that runs a program.

| File | What it holds |
| --- | --- |
| `.rho/config.toml` | The project's `[rules]` (its `allow` rules once you `/trust` it) and `[skills]` discovery; you may share it in the repository |
| `.rho/config.local.toml` | Your own `[rules]` for this workspace; keep it out of version control |

See [rules](safety.md#rules) for how the three files combine.

## The commands' environment

`[commands.env]` decides which of your environment variables the agent's commands get, in or out of the sandbox. The model can read any variable a command gets, so these are yours to share.

By default commands get your whole environment except the variables whose names look like secrets: any name containing `KEY`, `SECRET`, `TOKEN`, `PASSWORD` or `CREDENTIAL`, in any case, such as `OPENAI_API_KEY`, `GITHUB_TOKEN` or `GOOGLE_APPLICATION_CREDENTIALS`. `/status` lists the ones withheld, by name. When a command needs one, name it in `pass`.

| Key | Meaning |
| --- | --- |
| `inherit` | `"all"` (the default): your whole environment; `"core"`: `PATH HOME USER LANG LC_ALL TERM`; `"none"` |
| `exclude_secrets` | `true` (the default) withholds the variables named like secrets; `false` gives them too |
| `pass` | More variables: names, or patterns such as `UV_INDEX_*`. A variable named like a secret comes through when `pass` names it |
| `exclude` | Variables commands never get, by name or pattern; it beats `pass` |

A name that doesn't look like a secret still gets through: `exclude` it, or use `inherit = "core"` and `pass` what your tools need.

## Instructions

| File | What it does |
| --- | --- |
| `AGENTS.md` | The workspace's instructions, from its root down to the folder you opened |
| `~/.config/rho/AGENTS.md` | Your own instructions, for every workspace |
| `~/.config/rho/system.md` | Replaces rho's own instructions, when it has text |

`rho prompt > ~/.config/rho/system.md` starts a `system.md` from rho's own. It is read for each new session, and `/status` shows when it is in use. A workspace can't replace rho's instructions: its `AGENTS.md` adds to them.

## Every file rho uses

| Path | What |
| --- | --- |
| `~/.config/rho/config.toml` | Your configuration |
| `~/.config/rho/connections.json` | The providers connected and their keys, readable only by you |
| `~/.config/rho/AGENTS.md`, `system.md` | Your instructions |
| `~/.config/rho/agents/*.md` | Your [subagents](subagents.md) |
| `~/.config/rho/skills/` | Your [skills](skills.md) |
| `~/.config/rho/themes/*.toml` | Your [themes](themes.md) |
| `~/.config/rho/workspace-trust/` | The workspaces you trust, and the rules you trusted in each |
| `~/.config/manifatura/chatgpt/rho.json` | The ChatGPT sign-in, readable only by you |
| `.rho/config.toml`, `.rho/config.local.toml` | A workspace's settings |
| `.rho/agents/*.md`, `.agents/skills/` | A workspace's subagents and skills |
| `~/.local/share/rho/sessions/<folder>/` | Sessions, one JSON-lines file each, with a `.label` file for its title |
| `~/.local/share/rho/snapshots/<folder>.git` | The workspace as each turn found it, for [rewind](sessions.md#rewind) |
| `~/.local/share/rho/journals/<folder>/` | Calls waiting on approval in [headless runs](headless.md) |
| `~/.local/share/rho/mcp-tokens.json` | The tokens of MCP servers signed in to, readable only by you |
| `~/.cache/rho/` | The models.dev price catalog |

`$XDG_CONFIG_HOME`, `$XDG_DATA_HOME` and `$XDG_CACHE_HOME` replace `~/.config`, `~/.local/share` and `~/.cache` when set.
