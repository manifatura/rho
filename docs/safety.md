# Sandbox, approvals and rules

rho runs every command in a sandbox, so it can work without asking you about each step. It asks only when the model wants to leave the sandbox, for an MCP tool, and for a short list of calls that are hard to undo.

## The sandbox

Every command rho runs is sandboxed: Seatbelt on macOS, bubblewrap on Linux (install the `bubblewrap` package). Inside it, a command:

- writes only in the workspace, the scratch directory and `/tmp`;
- never writes to `.git`, `.agents` or `.rho`;
- has no network beyond localhost;
- gets your environment except the variables named like secrets, such as `OPENAI_API_KEY` ([the commands' environment](configuration.md#the-commands-environment)).

rho's own writes, such as patches, follow the same rules. MCP servers that rho starts run in the sandbox too ([MCP](mcp.md#sandboxing-a-server)).

When a command needs more, such as the network or a write to `.git` for `git commit`, the model asks to run it outside the sandbox and says why. You approve or deny it.

## Approvals

Nothing asks, except:

- a command the model wants to run outside the sandbox, with its reason;
- typing into a command running outside the sandbox;
- MCP tools, until a rule allows them;
- the guards below.

Each question offers: allow once, allow for the session, allow always (a rule such as `exec_command(git commit)`, saved to your rules), or deny. An approval waits as a block by the composer, each answer led by its letter.

## Guards

Some calls always ask, inside the sandbox too and in auto mode, whatever your rules allow. Only a `deny` comes before them.

- Deleting files recursively.
- Throwing away git changes or history.
- Running as another user.
- Writing to a disk.
- Changing permissions recursively.
- Running downloaded code, such as `curl … | sh`.
- MCP tools that delete or send.

They offer no rule to remember. `/rules` lists them. Only a [headless run](headless.md) can leave them out, with `--skip-guards`.

## Auto mode

Shift-Tab stops the questions for the session, except for the guards and your own `ask` rules; Shift-Tab again starts them. The footer shows `AUTO` while it is on. It is never saved: `/new`, `/sessions` and resuming turn it off.

## Rules

A rule names a tool, and for commands a prefix: `exec_command(cargo test)`, `exec_command(git push)`, `mcp__exa__*`. Rules are `allow`, `ask` or `deny`:

```toml
[rules]
allow = ["exec_command(cargo test)", "mcp__exa__*"]
deny = ["exec_command(git push)"]
```

Rules come from three files, checked together, deny first: a `deny` in any of them beats an `allow` in another. `/rules` shows every rule and where it came from.

| File | What it holds | Written by |
| --- | --- | --- |
| `~/.config/rho/config.toml` | Your rules, everywhere | "Always allow … everywhere", `rho approve --always --everywhere` |
| `.rho/config.toml` | The project's rules, which you may share in the repository | You |
| `.rho/config.local.toml` | Your own rules for this workspace; keep it out of version control | "Always allow … in this workspace", `rho approve --always` |

A tool a `deny` rule refuses as a whole, with no command prefix, is never offered to the model, and `find_tools` doesn't list it. A rule such as `exec_command(git push)` hides nothing.

Rules decide what may run; they are not a security boundary. The sandbox is.

### Trusting a workspace

A workspace's `ask` and `deny` rules always apply. Its `allow` rules grant something, so the project's apply only once you trust the workspace: rho lists them at start, and `/trust` applies them. Trusting records exactly those rules; when they change, they wait for `/trust` again. `/trust off` stops.

Your `.rho/config.local.toml` needs no trust unless git tracks it, since then it is the repository's too.

Neither workspace file can let a command out of the sandbox: only your `config.toml` can, so a prompt to run a command outside the sandbox offers to remember it only **everywhere**.

### MCP tools

Rules name an MCP tool `mcp__<server>__<tool>`, as `/mcp` lists them, and `mcp__<server>__*` names every tool of a server. An MCP tool asks until a rule allows it. **Always allow … in this workspace** or **everywhere** at its prompt adds an `allow` rule for that tool, with any arguments.

A server with `approve = true` asks before every call, whatever the rules allow, and offers nothing to remember.

A workspace is the folder you opened; it need not be a git repository. Opening a nested folder on its own doesn't use the outer folder's `.rho/config.local.toml`.

### Subagents

`[rules.agents.<name>]` in your `config.toml` holds rules for one [subagent](subagents.md) only, and a subagent's own `rules` can add `ask` and `deny`. An "allow for the session" answer from any subagent holds for the whole session.

rho has no read-only mode: what an agent may do is the tools it has and the rules. To keep one from changing things, give it only tools that read, and `deny` the MCP tools that write.
