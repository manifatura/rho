# Providers and models

rho works with any of these providers, and several can be connected at once. Connect one with `/connect` in rho, or `rho auth login` from the shell; `/status` shows what is connected.

| Provider | How to connect | Environment variable |
| --- | --- | --- |
| OpenAI | Sign in with ChatGPT to use your plan, or enter an API key | `OPENAI_API_KEY` |
| Anthropic | Enter an API key | `ANTHROPIC_API_KEY` |
| OpenRouter | Enter an API key | `OPENROUTER_API_KEY` |
| Google Gemini (AI Studio) | Paste your AI Studio key | `GEMINI_API_KEY` |
| Google Vertex AI | Paste an express mode key, or use Application Default Credentials | `GOOGLE_CLOUD_API_KEY` |
| OpenAI-compatible server | Enter its base URL, and a key if it takes one | none |

A provider you haven't set up in `/connect` is still connected through its environment variable when one is set, and OpenAI through the ChatGPT plan when rho is signed in to one.

## Connecting

In `/connect`, choose the provider, then the way to reach it, in the command bar; ← goes back a step. A key is typed in a block by the composer, masked, and a one-line record stays in the conversation once connected.

Entered keys are saved in `~/.config/rho/connections.json` (under `$XDG_CONFIG_HOME` if set), readable only by your user. Keys from the environment aren't saved.

To stop using a provider, choose **Disconnect** under it; rho asks you to confirm. A disconnected provider stays off even with its key in the environment.

### ChatGPT over SSH

`rho auth login` on a machine without a browser prints an address: sign in on another machine, then paste the address the browser ends on.

### OpenAI-compatible servers

**OpenAI-compatible server** connects to llama.cpp's `llama-server`, vLLM, or a hosted API that speaks Chat Completions. Enter its base URL (`http://localhost:8080/v1` to start with) and, if it takes one, a key.

rho connects once the server lists its models, and saves the server with the other connections. A server with one model, as `llama-server` is, has it chosen; otherwise `/models` lists them as `server/<model id>`. rho takes the context window from llama.cpp's `/props` when the server has it.

When the server streams the model's reasoning, rho sends it back with the next request, in the field it came in, so the model keeps it from one step to the next.

### Google Gemini

Select a `google/` model, for example `rho --model google/gemini-2.5-flash`. The model list does not check what your key can reach. If you saved the key under Vertex AI, disconnect that entry and connect it here: rho doesn't move keys between providers.

### Google Vertex AI

Paste a Vertex express mode API key, or set `GOOGLE_CLOUD_API_KEY`.

For Application Default Credentials, run `gcloud auth application-default login` or set `GOOGLE_APPLICATION_CREDENTIALS`. Then choose ADC in `/connect` and enter `project/location`; a project alone uses `global`. Only the target is saved. With nothing saved, rho also finds `GOOGLE_CLOUD_PROJECT` (or `GCLOUD_PROJECT`) and `GOOGLE_CLOUD_LOCATION`.

`/models` combines the built-in Gemini list with [models.dev](https://models.dev)'s Vertex chat models, without checking access. You can also name an unlisted Gemini model, as in `rho --model google-vertex/gemini-4-neon`.

## Choosing a model

`/models` lists the models of every connected provider, under a heading for each, as `<provider>/<model id>` with the efforts each takes. A model ID without a provider prefix means OpenAI.

| Key | In `/models` |
| --- | --- |
| ↑ ↓ | Move to a model, at its `default` effort |
| ← → | Change the effort |
| Tab, Shift-Tab | The next or previous provider |
| Typing | Search by model or provider name |
| Enter | Use it, here and for new sessions |

`default` sends no effort, so the model reasons at its own default. `/effort` opens the current model's efforts alone; `/effort <level>` and `/effort default` set one from the composer.

A choice holds for this session and becomes where new ones start: rho writes it to `model` and `effort` in your config. A session keeps the model and effort it last ran on, whatever your defaults become later. `--model` and `--effort` choose for one run without saving.

rho never chooses a model for you: with no `model` in the config, none is shown, and sending a message opens `/models`.

What each provider lists:

- **ChatGPT** lists your plan's models.
- **Anthropic, OpenRouter and servers** list theirs, with the efforts each takes.
- **An OpenAI API key** lists every ID OpenAI returns for it, including models for other tasks: choose a Responses model that supports tool calls. If the key can't list models, name one directly with `/models openai/<model-id>` or `rho --model openai/<model-id>`.

`rho models` prints the same list in the shell.

## What it costs

A dim line under each turn gives its model, how long it took, how fast the model wrote and what it cost: `anthropic/claude-opus-5-5 · 12s · 45.2 tok/s · $0.031`.

The cost is what the provider reports (OpenRouter), or else the price in [models.dev](https://models.dev)'s catalog, which rho fetches at each start into `~/.cache/rho` and reads from there when offline. Date-based rates go by the UTC date of the call. Unknown costs show as `$?`, or a `+` after a partial total. ChatGPT-plan and server calls cost nothing. Each call's cost is saved in its session.

`/status` shows exact token counts and how many calls reused cached input, subagents included. A call that only writes to the cache doesn't count as a hit.

## From the shell

| Command | What it does |
| --- | --- |
| `rho auth login` | Opens the provider and connection picker |
| `rho auth logout` | Disconnects every provider, forgetting saved keys and signing out of ChatGPT. Environment keys stay set, but aren't used until you connect again |
| `rho auth status` | Shows each connected provider, without printing keys; exits 1 if none is connected |
| `rho models` | Lists the models of every connected provider |
