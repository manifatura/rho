# Using rho

rho opens on the folder you start it in, the workspace. Type what you want and press Enter; rho works until it has an answer, showing what it does as it goes. `/help` lists the keys and commands at any time.

## The screen

From top to bottom:

- **The command bar**, which opens over the top of the screen for every list and choice.
- **The transcript**: your messages, marked `›`, and rho's updates and answers, marked `ρ`, with the work between them.
- **The row above the composer**, while rho works: what it is doing, for how long, and how many tokens it has written this turn.
- **The composer**, where you type.
- **The footer**: the model, its effort, a context meter (yellow at 80%, red at 95%), what the session has cost, the folder, and on the right the keys that matter now.

There is no header: the sandbox and the session are in `/status`, and rho only says at the start when it runs without a sandbox.

## While rho works

| Key | What it does |
| --- | --- |
| Enter | Sends what you typed; while rho works, it steers rho before its next step |
| Esc | Stops rho |
| Shift-Tab | Turns [auto mode](safety.md#auto-mode) on or off |

## What the transcript shows

What rho does between two messages is one grey row: `Read 6 files · searched 4 times · ran 2 commands`. A single call is named: `Read docs/hooks.md`. Open the row for the calls in the order made, with rho's thoughts among them; each opens to its result.

What you'd want to see without asking gets rows of its own:

- **Failures**, with a red `✗` and the last lines of output. Reading a file that isn't there doesn't count as one: the row says `1 not found`.
- **Edits**, with their diffs: up to 20 rows a call, Enter for the rest. Changed words within a line stand out. With 156 columns or more inside the block, updates show old and new side by side.
- **Commands that changed files**, with the same diffs. rho compares a snapshot from before the call with one from after it, so changes you make in that moment show too. Files `.gitignore` leaves out don't show.
- **Plans**: one block a turn, kept up to date as the plan moves on.
- **Subagents**, and **what is running** under a dot: how long, the command, and its latest output. A call that finishes within a second never shows.

A dim line under each turn gives its model, how long it took, how fast the model wrote and what it cost.

## Selecting, copying and scrolling

| Key | What it does |
| --- | --- |
| Alt-↑, Alt-↓ | Select a block of the conversation, from the latest back |
| Enter | Open or close the selected block: its calls, a call's whole output, a subagent's report |
| `c` | Copy the selected block (a command, a patch, a report, the text) through the terminal's clipboard |
| `@` | Put the selected block in the composer |
| Esc | Let go of the selection |
| Page Up, Page Down | Scroll the transcript; scroll back to the bottom to follow new output |

The mouse works too: the wheel scrolls, a click opens or closes a block, and dragging over text copies it on release. `mouse = false` in your [config](configuration.md) leaves the mouse to the terminal. The composer stays editable while you read.

## The composer

| Key | What it does |
| --- | --- |
| Alt-← / Alt-→ (or Ctrl) | A word back or on |
| Cmd-← / Cmd-→ | The start or end of the line (Home and End, Ctrl-A and Ctrl-E work too) |
| Cmd-↑ / Cmd-↓ | The start or end of the message |
| Shift with any of these | Select |
| Alt-Backspace, Alt-Delete (or Ctrl) | Delete a word |
| Cmd-Backspace | Delete the line before the cursor |
| `@` | Mention a file |
| `/` on an empty composer | The commands |

Cmd reaches rho in terminals that report it, such as Ghostty, kitty and WezTerm.

**Images:** paste a screenshot or drag an image into the composer, in terminals that paste the image's path. It shows as `[Image #1]`, Backspace takes it out whole, and it goes with the message, even one sent while rho works. An `@` before an image's path attaches it too.

## The command bar

Every list opens in the command bar: sessions, models, servers, skills, tasks, messages to rewind to or fork from, `/help`, `/status` and `/rules`.

| Key | What it does |
| --- | --- |
| Ctrl-K | Everything at once, grouped by kind |
| Ctrl-R | This folder's sessions |
| Typing | Search; matched letters are underlined |
| ↑ ↓ | Move |
| ← → | Change the selected row's value: an effort, a server on or off, who sees a skill |
| Tab | Narrow to one kind; Backspace on an empty search widens it again |
| Enter | Do the row's thing |
| Ctrl-D | Delete or stop |
| Esc | Clear the search, then close, giving back what you typed |

Destructive actions open a confirmation in the command bar: deleting a session, disconnecting a provider, quitting with work still running, and restoring files in `/rewind`. Enter or `y` does it; Esc or `n` goes back.

Actions that need you wait as a block by the composer instead: `/connect` steps, signing in to an MCP server, and [approvals](safety.md#approvals), each answer led by its letter. They leave a one-line record when done.

## Background tasks and subagents

The background tasks are the commands left running and the subagents started. A command that exits while rho is idle wakes it to carry on.

`/tasks` lists them (also `t` in the strip, ↓ when there are no subagents, or a click on "N in background"). Enter on a command shows its output as it runs, Ctrl-D stops it, and Enter on a subagent shows it. `/kill <id>` stops a command from the composer.

While [subagents](subagents.md) run, a strip over the composer lists them under `main`, newest first, each with what it is doing:

| Key | What it does |
| --- | --- |
| ← → on an empty composer | Step through main and the running subagents; the screen follows the one chosen |
| ↓ | Select in the strip; ↑ ↓ move, Enter shows the selected one |
| Esc, or ← back to main | Back to the session |

While a subagent is shown, what you type goes to it before its next step; a finished one is read-only. On a terminal 160 columns or wider, the session stays on the left with the subagent beside it.

## The sidebar

Ctrl-B, or `/sidebar`, shows or hides a full-height sidebar with the session's model, effort and context, and every background command, subagent, MCP server and skill. At 100 columns or wider it sits beside the transcript; on narrower terminals it overlays the right edge. Shift-Page Up and Shift-Page Down scroll it. Set `sidebar = true` to start with it open.

## Sessions

`/sessions` or Ctrl-R opens this folder's sessions; `/rename` edits the current one's title. See [sessions](sessions.md) for resuming, rewinding and forking.
