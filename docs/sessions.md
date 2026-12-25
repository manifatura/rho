# Sessions, rewind and fork

Every conversation is a session, kept per folder. You can come back to one, go back to before any of your messages, code included, or branch a new session off an earlier point.

## Resuming

| From | What it does |
| --- | --- |
| `rho --continue` (`-c`) | The latest session in this folder |
| `rho --resume [ID]` | A session by ID, or the list without one |
| `/sessions` or Ctrl-R | This folder's sessions; Enter resumes one, Ctrl-D deletes it and its subagents' conversations after you confirm |
| `/new` | Starts a new session |
| `/rename` | Edits the current session's title; Enter saves, Esc cancels |
| `/resume` | Continues a turn that was interrupted or paused |

rho names a session from its first message, with `openai/gpt-5.6-luna` when it is listed (as on the ChatGPT plan) and the session's own model otherwise, and `/sessions` lists them by title. Sessions are in `~/.local/share/rho/sessions/<folder>`, one JSON-lines file each.

A session open in another rho is not written to: rho says so and suggests `/new` or `/sessions`.

## Rewind

As each turn starts, rho snapshots the workspace into a git repository of its own (`~/.local/share/rho/snapshots/`), never your `.git`. What `.gitignore` leaves out is left out.

`/rewind` goes back to before one of your messages and offers three ways:

- **the code**: the files as they were;
- **the conversation**: the screen goes back to that message, which waits in the composer to edit;
- **both**.

Restoring files asks you to confirm first. Rewind waits while subagents run, and while background commands run when files go back.

The first row of `/rewind` undoes the last rewind, even one that stopped partway, until you send a message. That holds after a restart too.

## Fork

`/fork` picks one of your messages and starts a new session with the conversation before it, the message waiting in the composer to edit. The original session and the files stay as they are. The fork has its own ID and title.

## Context

The session keeps every tool result, but the model is sent only the results of the current turn and the one before. Older ones become a one-line stub that the model can act on by calling the tool again.

As the context fills:

- **Past 70%** of the window, a long turn drops its own oldest results, in batches.
- **Past 85%**, rho asks the model for a handoff summary before its next call, keeping about 20k recent tokens (at most a quarter of the history). A partial summary never replaces the conversation.
- **If the provider still says the request is too long**, rho compacts once more in that turn. If it still overflows, the turn ends with your message back in the composer and the footer's context share in red.

The footer shows the tokens used and the window; `/status` gives exact counts.
