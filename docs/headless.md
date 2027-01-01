# Headless runs

`rho -p` runs one turn without the screen and prints the reply, for scripts, CI jobs and other programs. When a call needs approval, the run stops and exits, and you approve or deny it later from the shell; the turn then carries on from where it stopped.

```sh
rho -p "why does cargo test fail?"           # one turn; the reply on stdout
git diff | rho -p -                          # the prompt from stdin
rho -p "describe this" --attach shot.png     # with an image, PDF or audio file, or a URL
rho -p "fix the lint errors" --json          # events as JSON lines, then an outcome
```

| Option | What it does |
| --- | --- |
| `-p <PROMPT>` | Runs one turn; `-` reads the prompt from stdin |
| `--json` | Prints the turn's events as JSON lines, then an outcome object |
| `--attach <PATH_OR_URL>` | Attaches an image, PDF or audio file, or a URL; repeat it for more |
| `--auto` | Auto mode for this run: no approvals but the guards and your `ask` rules |
| `--no-sandbox` | Runs commands without rho's sandbox. Only inside an isolated container |
| `--skip-guards` | Leaves out the [guards](safety.md#guards) for this run. Only where nothing can be lost |
| `--model`, `--effort` | The model and effort for this run |
| `--continue`, `--resume <ID>` | Continue a session instead of starting one |

A headless run uses your connections, config, rules, MCP servers and hooks, as rho on the screen does. With no `model` in the config, it uses the first one the connected providers list.

A run that nobody watches, such as one in a throwaway container, can go on to the end with `--auto --skip-guards`: only your own `ask` and `deny` rules then stop a call. `--skip-guards` alone isn't auto mode: what would ask without a guard still asks. The sandbox stays on, but it lets commands write in your workspace, so `rm -rf` there runs.

## Servers and other background jobs

When the turn ends, what its commands put in the background (`server &`) keeps running, and rho says on stderr what that is and how to stop it:

```text
Left running: python3 -m http.server 8000 > server.log 2>&1 &
  Stop:    kill -- -48213
  Output:  /tmp/mf-48190-2d5d28/exec/01a2c0c03671/output
```

A command rho is still following when the turn ends stops with rho, as everything does when you quit rho on the screen or a turn fails. In bubblewrap's sandbox, on Linux, a job ends as soon as its command does; one that should stay has to run outside the sandbox, which asks you first.

## Approvals

What would ask on the screen suspends a headless run: the reply so far is printed, the call waits, and rho exits with code 2, saying how to go on:

```text
Suspended (approval) waiting on `exec_command`.
  Approve: rho approve 874c6c973862b9b7
  Always:  rho approve 874c6c973862b9b7 --always --everywhere
           saves exec_command(git commit)
  Deny:    rho deny 874c6c973862b9b7
  Resume:  rho --resume 01a2aa9c4951-7f60ea10 -p ""
```

| Command | What it does |
| --- | --- |
| `rho waits` | Lists the calls waiting in this folder: token, session, tool, and the rule `--always` would save; `rho --json waits` for JSON, with each call's input |
| `rho approve <TOKEN>` | Approves the call |
| `rho approve <TOKEN> --session` | Also allows the same call for the rest of the session |
| `rho approve <TOKEN> --always` | Also saves the rule it shows for this workspace, in `.rho/config.local.toml` |
| `rho approve <TOKEN> --always --everywhere` | Saves the rule in your own `config.toml` instead, for every workspace |
| `rho deny <TOKEN> [--reason <REASON>]` | Denies it; the reason is shown to the model |
| `rho --resume <ID> -p ""` | Carries the turn on, running or skipping the call |

The rule is saved when the turn carries on. If your rules changed in the meantime and now ask something else about the call, it waits again for that. Some calls can't go that far: a [guard](safety.md#guards) offers no rule, and a command that leaves the sandbox can be saved only `--everywhere`. Then `rho approve` says so, and the call keeps waiting.

A call you approved here isn't asked about again if you go on with the session on the screen.

A redirect to another host follows your rules, as a fetch of that host. Where they would ask, a headless run refuses it: a call can't wait for you halfway.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The turn finished |
| 2 | The turn is waiting on an approval |
| 1 | Something went wrong, such as no provider connected; the error is on stderr |

## JSON output

With `--json`, each event of the turn is a line of JSON as it happens. The last line of a completed, suspended, or failed turn is its outcome:

```json
{"type": "outcome", "status": "completed", "session": "01a2…", "turn": 1, "text": "…", "usage": {…}, "background": []}
{"type": "outcome", "status": "suspended", "session": "01a2…", "turn": 1, "kind": "approval", "data": {"token": "…", "tool": "exec_command", …}, "usage": {…}, "background": []}
{"type": "outcome", "status": "error", "session": "01a2…", "error": {"message": "model call failed: …"}}
```

`background` lists what a completed or suspended turn [left running](#servers-and-other-background-jobs), each with its `command`, `pid` (its process group) and `output` file.

Errors still go to stderr and exit with code `1`. If an error prevents the turn from starting, or the process is killed, there may be no outcome line.
