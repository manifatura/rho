# Themes

rho comes with two themes, and you can add your own. `/theme` offers them; the one you choose recolours everything on screen at once and is saved as `theme` in your config.

| Theme | Looks like |
| --- | --- |
| `default` | Claude Code's colours with a pink of rho's own, for a dark terminal; the background and plain text are your terminal's |
| `dracula` | [Dracula](https://draculatheme.com), background included |

`/theme <name>` switches from the composer.

## Your own

1. Copy [`themes/dracula.toml`](../themes/dracula.toml) to `~/.config/rho/themes/mine.toml` (`$XDG_CONFIG_HOME/rho/themes`).
2. Edit its colours. Each file defines the whole theme, syntax colours included; `reset` stands for the terminal's own colour.
3. Restart rho and run `/theme mine`.

Give it a name of its own: rho reports invalid or duplicate themes at start.

## Comparing them

From a checkout of rho, this prints the path to an HTML page showing each theme on the same conversation:

```sh
cargo test preview_bundled_themes -- --ignored --nocapture
```
