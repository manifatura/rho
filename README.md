# rho

[![CI](https://github.com/manifatura/rho/actions/workflows/ci.yml/badge.svg)](https://github.com/manifatura/rho/actions/workflows/ci.yml)

rho is a coding agent for your terminal. It runs every command in a sandbox, so it can get on with the work and asks only when it has to step outside.

![rho fixing a failing test: it reads the code, patches a line and runs cargo test](docs/images/rho.png)

- **Sandbox first.** Commands run in Seatbelt on macOS or bubblewrap on Linux: they write only in your workspace, never to `.git`, and reach nothing beyond localhost. rho asks before leaving the sandbox, and always before calls that are hard to undo.
- **Any model.** Your ChatGPT plan, OpenAI, Anthropic, OpenRouter, Google Gemini and Vertex AI, or a local model on llama.cpp or any OpenAI-compatible server. Switch models mid-session.
- **Rewind and fork.** Go back to before any message, the code, the conversation or both, or start a new session from an earlier point.
- **Yours to extend.** Subagents, skills, MCP servers and hooks, all configured in plain files.
- **Scriptable.** `rho -p` runs a turn without the screen, and a call that needs approval waits for you to approve it from the shell.

## Install

On macOS or Linux:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/manifatura/rho/releases/latest/download/rho-installer.sh | sh
```

Or download a binary from [the releases](https://github.com/manifatura/rho/releases), or build it with Rust 1.91 or later:

```sh
cargo install --locked --git https://github.com/manifatura/rho
```

On Linux, the sandbox needs bubblewrap: `sudo apt install bubblewrap`, or your distribution's package.

## Get started

In a project folder:

```sh
rho
```

1. Type `/connect` and choose a provider: sign in with ChatGPT, enter an API key, or give the address of a local server. rho also picks up `OPENAI_API_KEY`, `ANTHROPIC_API_KEY` and the like from your environment.
2. Type `/models` and choose a model.
3. Ask for something: "why does `cargo test` fail?", "add a `--json` flag to the CLI".

rho reads, searches, edits and runs commands until it has an answer. Press Enter to steer it while it works and Esc to stop it.

Later, `rho --continue` picks up the latest session in the folder, and `rho --resume` lists them all.

## Documentation

| Page | What it covers |
| --- | --- |
| [Using rho](docs/using-rho.md) | The screen, keys, the command bar, background tasks |
| [Commands](docs/commands.md) | Every slash command and `rho` subcommand |
| [Providers and models](docs/providers.md) | Connecting each provider, choosing models and efforts, costs |
| [Sandbox, approvals and rules](docs/safety.md) | What runs where, what asks, auto mode, workspace rules |
| [Sessions, rewind and fork](docs/sessions.md) | Resuming, going back, branching, how context is kept |
| [Configuration](docs/configuration.md) | `config.toml`, instructions, and every file rho uses |
| [MCP servers](docs/mcp.md) | Adding servers, the `/mcp` picker, sign-in |
| [Subagents](docs/subagents.md) | Agents that rho's agent hands tasks to |
| [Skills](docs/skills.md) | Instructions rho loads when a task calls for them |
| [Hooks](docs/hooks.md) | Your programs, run on rho's events |
| [Themes](docs/themes.md) | The bundled themes and your own |
| [Headless runs](docs/headless.md) | `rho -p`, JSON output, approving from the shell |

## Built on manifatura

rho is built on [manifatura](https://github.com/manifatura/manifatura), a Rust library for building agents into your own programs: the loop, sessions, tools, the sandbox and approvals are its crates, and rho composes them.

## Contributing

Issues and pull requests are welcome. Before sending a change, run:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`docs/screenshot/make.sh` takes the screenshot above again, against a scripted session.

## License

[MIT](LICENSE)
