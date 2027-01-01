# Changelog

Changes people notice go under `## Unreleased` as they land. At release, the release pull request sets `version` in `Cargo.toml` and turns `## Unreleased` into `## <version>`; pushing the `v<version>` tag publishes it, and the section becomes the GitHub release's notes.

## Unreleased

- Instruct rho to use the final result as you would and test each thing you asked for before reporting completion, and to say what remains wrong or unverified.
- rho starts on machines that have no CA certificates, such as minimal containers, where it crashed: it trusts Mozilla's there, bundled. Signing in to an MCP server with OAuth still needs the system's.
- Keep local background jobs tracked and stoppable after their launcher exits.
- A command that leaves a server or another job running in the background no longer holds rho until its wait runs out: rho goes on as soon as the rest of the command is done.
- `rho -p --skip-guards` leaves out the guards, which ask before calls that are hard to undo, for runs in throwaway containers. Your own rules still apply.
- Models that aren't OpenAI's change files with `edit` and `write` instead of `apply_patch`, whose format they were not trained on. Rules, hooks and subagents' `tools` that name `apply_patch` hold for both.
- rho no longer tells the model about tools a rule denies.
- Models on an OpenAI-compatible server keep their reasoning from one step to the next. rho dropped it, so after each tool call the model saw what it had done but not why, and could work out the same thing again.
- Report failed headless turns as a final `error` outcome in JSON output.
- A server or another job that `rho -p` puts in the background keeps running after rho exits, which stopped it before. rho says what it left running and how to stop it.
- `grep` always shows the match in a long line, such as minified code or JSON on one line. Before, rho saw only the first 300 characters, and could miss what it had found.

## 0.2.0

Runs without the screen catch up with the screen: the same rules, answers that last, and approvals that carry over between the two. The commands rho runs no longer see your API keys.

Two things may need a change on your side: a build that reads a variable named like a secret, and a script that reads `guard` from the JSON output.

- **Commands no longer get your secrets.** The commands rho runs get your environment except the variables whose names contain `KEY`, `SECRET`, `TOKEN`, `PASSWORD` or `CREDENTIAL`, in any case, so a command the model runs can't read your API keys. `/status` lists the ones withheld. If a build needs one, add it to `pass` under `[commands.env]`; `exclude_secrets = false` gives them all, as before.
- **`rho approve` can approve for good.** `--session` allows the same call for the rest of the session, `--always` saves a rule for the workspace, and `--always --everywhere` saves it in your own config. `rho waits` shows the rule. Before, an unattended run waited again at every similar call.
- **Headless runs apply your rules to redirects.** With `rho -p`, a page that redirected `web_fetch` to another host was followed whatever your rules said, even to a host you deny. Now the rules decide it, and a redirect that would ask is refused.
- **An approval covers only what you were asked.** If your rules change while a call waits, or after rho stopped in the middle of one, and they now ask something else about it, the call waits for that too. Before, approving it was enough, whatever the new rule asked.
- **A call you approved from the shell isn't asked about again on the screen** when you go on with its session there.
- **An "allow for the session" holds in headless runs too.** A session you go on with in `rho -p` no longer waits for approval of what you allowed for the session on the screen.
- **Resuming an empty session says so.** `rho --resume <ID> -p ""` stops with an error where there is nothing to carry on, instead of sending the model an empty conversation.
- **`rho -p --json` says why a call waits.** The data of a suspended outcome, and of `rho --json waits`, has `reason`, the guard, rule or justification behind the question, in place of `guard`.

## 0.1.0

The first release of rho, a coding agent for your terminal. It runs every command in a sandbox, so it can get on with the work and asks only when it has to step outside.

- **Sandbox first.** Commands run in Seatbelt on macOS or bubblewrap on Linux: they write only in your workspace, never to `.git`, and reach nothing beyond localhost. rho asks before leaving the sandbox, and always before calls that are hard to undo.
- **Any model.** Your ChatGPT plan, OpenAI, Anthropic, OpenRouter, Google Gemini and Vertex AI, or a local model on llama.cpp or any OpenAI-compatible server. Switch models mid-session.
- **Rewind and fork.** Go back to before any message, the code, the conversation or both, or start a new session from an earlier point.
- **Yours to extend.** Subagents, skills, MCP servers and hooks, all configured in plain files.
- **Scriptable.** `rho -p` runs a turn without the screen, and a call that needs approval waits for you to approve it from the shell.

On Linux, the sandbox needs bubblewrap (`sudo apt install bubblewrap`).
