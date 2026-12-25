# MCP servers

MCP servers give rho more tools: an issue tracker, a search engine, your own services. Add one with `rho mcp add`, or under `[mcp.<name>]` in your [config](configuration.md); manage them in rho with `/mcp`.

## Adding a server

```sh
rho mcp add exa --url https://mcp.exa.ai/mcp             # reached at a URL
rho mcp add fs -- npx -y @modelcontextprotocol/server-filesystem .   # a program
```

| Command | What it does |
| --- | --- |
| `rho mcp add <name> --url <url>` | Adds a server reached at a URL. `--header NAME=VALUE`, or `--env-header NAME=VAR` for a value from the environment, sends a key; `--eager` offers its tools directly. When it asks for a sign-in, it signs in |
| `rho mcp add <name> -- <command> [args]` | Adds a program; `--env KEY=VALUE` sets its environment |
| `rho mcp list` | Probes the servers enabled in this workspace and says why any others are off |
| `rho mcp get <name>` | A server's settings, whether it is on in this workspace, and its sign-in |
| `rho mcp login <name>`, `logout <name>` | Signs in to a server that asks (OAuth), or forgets its tokens |
| `rho mcp enable <name>`, `disable <name>` | Turns a server on or off everywhere; `--workspace` changes only this folder |
| `rho mcp remove <name>` | Removes a server and its sign-in |

The same in `config.toml`:

```toml
[mcp.exa]                 # `url` (streamable HTTP), or `command` and `args` (stdio)
url = "https://mcp.exa.ai/mcp"
eager = true              # its tools offered directly, not through find_tools

[mcp.linear]              # a server that asks for OAuth: `rho mcp login linear`
url = "https://mcp.linear.app/mcp"
disabled = true           # kept, not started (`rho mcp enable linear`)
guidance = "subagents"    # its guidance only in subagents given its tools; "all" (default) or "off"
description = "Issues and docs at linear.app"  # what it reaches, in find_tools' catalog

[mcp.fs]
command = "npx"
args = ["-y", "@modelcontextprotocol/server-filesystem", "."]
```

Unless a server is `eager`, the model finds its tools through `find_tools` and calls them with `run_tool`, so a large server doesn't fill the context.

## The `/mcp` picker

| Key | What it does |
| --- | --- |
| ← → | Turn the selected server off or on |
| Tab | Switch between **Workspace** and **Global** scope; it changes no settings |
| Enter | List its tools, sign in, retry a failed connection, or enable it when the scope allows |
| Ctrl-R | Reconnect an enabled server |

The picker opens in **Workspace** scope, so changes apply only to the folder you opened; to turn a server off everywhere, Tab to **Global** first. A server disabled globally can't be enabled from Workspace scope, and enabling it globally keeps any workspace overrides.

Changes apply at once in this rho; other running ones pick them up when they next start. Workspace settings are kept in your config directory, not in the checkout.

## Approvals

An MCP tool asks before it runs until a rule allows it, and MCP tools that delete or send always ask. See [MCP tools](safety.md#mcp-tools) under rules.

## Sandboxing a server

A server that rho starts as a program runs in rho's sandbox, like its commands:

```toml
[mcp.fs]
command = "npx"
args = ["-y", "@modelcontextprotocol/server-filesystem", "."]
sandbox = "workspace"              # default; "read-only", or "off" to run it as you
network = true                     # default; false keeps it to localhost
writable = ["~/.npm", "~/.cache"]  # default: where else it may write
pass_env = ["GITHUB_TOKEN"]        # your variables it may see, beyond `env`
```

## Signing in (OAuth)

When a server asks for a sign-in, `rho mcp add` and `rho mcp login` open your browser; over SSH, sign in on another machine and paste the address the browser ends on. Tokens are kept in `~/.local/share/rho/mcp-tokens.json`, readable only by you.

Without other settings, rho registers itself with the server (dynamic client registration). Two other ways:

**A pre-registered client.** Set the loopback port and path to match its registered redirect URI. For `http://127.0.0.1:19876/mcp/oauth/callback`:

```toml
[mcp.slack]
url = "https://mcp.slack.com/mcp"

[mcp.slack.oauth]
client_id = "YOUR_REGISTERED_CLIENT_ID"
callback_port = 19876
redirect_path = "/mcp/oauth/callback"   # default: /callback
```

`rho mcp add <name> --url <url> --redirect-path /mcp/oauth/callback` sets the path too.

**A client metadata document (CIMD).** For servers that support it, set `client_metadata_url` under `[mcp.<name>.oauth]` to the HTTPS address of your published client document. Its `client_id` must be that same address, and its `redirect_uris` must allow rho's loopback callback. The authorization server may need the address allowlisted.

A pre-registered `client_id` comes first, then `client_metadata_url`, then dynamic registration.
