# Skills

A skill is a folder with a `SKILL.md`: instructions, and any files they need, that rho loads when a task calls for them. The model sees each skill's name and description, and reads the rest only when it uses one; you can also start one yourself with `/skill:<name>`.

## Where rho finds them

| Folder | For |
| --- | --- |
| `.agents/skills/<name>/SKILL.md` | This workspace |
| `~/.config/rho/skills/<name>/SKILL.md` | rho, everywhere (`$XDG_CONFIG_HOME/rho/skills`) |
| The folders in `skill_dirs` | Shared collections, such as a team's |
| `~/.agents/skills/<name>/SKILL.md` | Every agent that reads this folder |

When two have the same name, the workspace's wins, then rho's, then `skill_dirs` (later entries first), then `~/.agents/skills`.

```toml
skill_dirs = ["~/shared/skills", "/opt/team/skills"]  # in config.toml
compat = ["claude"]                                     # also read .claude/skills and ~/.claude/skills
```

A relative `skill_dirs` entry is read from the folder holding rho's `config.toml`; `~/` from your home folder.

## Using one

`/skill:<name> [request]` starts a skill with your request. The model can also load any skill it can see when a task calls for it.

## The `/skills` picker

`/skills` lists every skill, with two tabs; Tab switches between them.

**Availability** is yours, for this workspace, and is saved at once without changing the project's config:

| Key | What it does |
| --- | --- |
| ← | Turn the skill off here: neither you nor the model can load it, in open sessions too |
| → | Turn it back on |
| Enter | Put `/skill:<name>` in the composer, without sending it |

Turning a skill off doesn't take back instructions already loaded into the conversation. A skill marked **Off by project** can't be turned on here.

**Model discovery** is the project's, saved to `.rho/config.toml` under `[skills]`, so it can be shared in the repository:

| Setting | The model sees |
| --- | --- |
| **Discoverable** | Its name and description |
| **Discoverable · name only** (`name-only`) | Its name alone |
| **Manual only** (`user-only`) | Nothing; only you can start it |
| Off (`off`) | Nothing, and nobody can load it |

← sets **Manual only**, → makes it **Discoverable**. Turning a skill off and on again keeps its discovery setting. Use `/new` to give the model the updated list.
