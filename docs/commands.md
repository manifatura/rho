# Commands

Every command rho has, in the composer and in the shell. In rho, `/` on an empty composer lists them, and `/help` lists them with the keys.

## In rho

| Command | What it does |
| --- | --- |
| `/connect` | Connect a provider, or disconnect one ([providers](providers.md)) |
| `/models` | Choose the model and effort, for this session and new ones |
| `/effort [level]` | Choose how much the model reasons; `/effort default` sends none |
| `/status` | The model, session, sandbox, plan and token counts |
| `/new` | Start a new session |
| `/sessions` | Resume or delete this folder's sessions (Ctrl-R) |
| `/rename` | Rename the current session |
| `/resume` | Continue a turn that was interrupted or paused |
| `/rewind` | Go back to before a message: the code, the conversation or both ([sessions](sessions.md#rewind)) |
| `/fork` | Start a new session from before a message |
| `/tasks` | The background commands and subagents: their output, their transcripts |
| `/kill <id>` | Stop a background command |
| `/rules` | The approval rules and guards, and where each rule is kept ([safety](safety.md)) |
| `/trust [off]` | Apply this workspace's `allow` rules, or stop |
| `/hooks` | Your [hooks](hooks.md) |
| `/mcp` | Manage MCP servers; Tab switches between workspace and global ([MCP](mcp.md)) |
| `/skills` | Turn skills off here, or change what the model sees ([skills](skills.md)) |
| `/skill:<name> [request]` | Start a skill |
| `/<agent> <task>` | Start one of your [subagents](subagents.md) |
| `/theme [name]` | Choose the colours ([themes](themes.md)) |
| `/sidebar` | Show or hide the sidebar (Ctrl-B) |
| `/help` | The keys and commands |
| `/exit`, `/quit` | Quit rho |

## In the shell

| Command | What it does |
| --- | --- |
| `rho` | Opens rho on the current folder |
| `rho --continue` (`-c`) | Continues the latest session here |
| `rho --resume [ID]` | Resumes a session, or lists this folder's sessions |
| `rho --model <model>`, `--effort <effort>` | The model and effort for this run, without saving them |
| `rho --logs` | Keeps a log, behind a button on the screen |
| `rho -p <prompt>` | Runs one turn without the screen ([headless](headless.md)) |
| `rho waits`, `approve <token> [--session \| --always [--everywhere]]`, `deny <token>` | The calls a headless run is waiting on ([headless](headless.md#approvals)) |
| `rho auth login`, `logout`, `status` | Connect providers, disconnect them all, or show what is connected ([providers](providers.md#from-the-shell)) |
| `rho models` | Lists the models of every connected provider |
| `rho mcp add`, `list`, `get`, `login`, `logout`, `enable`, `disable`, `remove` | Manage MCP servers ([MCP](mcp.md#adding-a-server)) |
| `rho prompt` | Prints rho's own instructions, to start a `system.md` of yours |
| `rho --version` | Prints the version |
