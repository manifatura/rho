# Subagents

A subagent is an agent of its own that rho's main agent can hand a task to, such as exploring a codebase, and get back only its final report. rho ships without any; you add them as Markdown files.

## Adding one

Copy the [explorer example](examples/explore.md) to one of:

| Folder | For |
| --- | --- |
| `.rho/agents/explore.md` | This workspace |
| `~/.config/rho/agents/explore.md` | Every workspace (`$XDG_CONFIG_HOME/rho/agents`) |

On the next start, `/explore <question>` runs it directly, and the main agent can delegate to it through the `task` tool. A workspace file replaces the whole personal definition with the same `name`.

## The file

The frontmatter describes the subagent, and the Markdown body is its system prompt:

```markdown
---
name: explore
description: Answers questions about the codebase by reading it.
tools: [read, grep, glob]
---
You explore a codebase to answer one question…
```

| Field | Meaning |
| --- | --- |
| `name` | Its name, and its command: `/<name> <task>` |
| `description` | What it is for; the main agent reads it to decide when to delegate |
| `tools` | The only tools it has (below); without it, the session's tools |
| `model`, `effort` | Its own model and effort; left out, it inherits the session's |
| `max_steps` | The most steps it takes (50 by default) |
| `rules` | `ask` and `deny` lists for it only, such as `deny: ["mcp__github__*"]` |
| `agents_md` | `false` leaves your `AGENTS.md` files out of its prompt |
| `fork` | `true` runs the session's own agent instead (below) |

Any other field is an error.

rho puts a short preamble before the body, saying it works for another agent that sees only its final reply. It adds the guidelines of its tools, your `AGENTS.md` files, the skills when it has the `skill` tool, and the working directory and date. The task is its first message.

## Tools

`tools` lists the only tools the subagent has, for example `tools: [read, grep, glob, exec_command, "mcp__datadog__*"]`. The others are never offered to it, and it can't find them with `find_tools`.

- Name an MCP tool `mcp__<server>__<tool>`, or all of a server's tools `mcp__<server>__*`. `find_tools` and `run_tool` come with any MCP tool.
- `task` comes only when listed.
- A name that is no tool rho has is reported at start.

`tools` says what the subagent has, not what may run: the [rules](safety.md#rules) still decide its calls, the sandbox still applies, and a prompt from a subagent names it. To let a subagent do more than your rules allow, add `allow` under `[rules.agents.<name>]` in your `config.toml`.

rho has no read-only mode. To keep a subagent from changing things, give it only tools that read (`tools: [read, grep, glob]`) and `deny` the MCP tools that write in its `rules`.

## Forks

With `fork: true`, the subagent is the session's own agent, with its prompt and tools, and the body is sent before the task. A fork's requests start like the session's, so the provider can reuse its cached prompt. `tools` and `agents_md` don't apply to a fork.

## Watching them

While subagents run, a strip over the composer lists them, and ← → switches the screen to one; see [background tasks and subagents](using-rho.md#background-tasks-and-subagents).
