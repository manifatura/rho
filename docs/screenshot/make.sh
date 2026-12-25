#!/usr/bin/env bash
# Takes docs/images/rho.png: rho, built from this checkout, fixes a bug in a small crate while a
# stand-in for llama-server (server.py) plays the session in script.json. Needs vhs and python3.
# Everything runs in a temporary home, so your own rho config and sessions are left alone.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
port=${PORT:-18089}
tmp=$(mktemp -d)
server=
trap 'kill "$server" 2>/dev/null || true; rm -rf "$tmp"' EXIT

cargo build --manifest-path "$repo/Cargo.toml" --quiet
mkdir -p "$tmp/bin" "$tmp/home/config/rho" "$tmp/home/data" "$tmp/home/cache" "$tmp/home/code"
ln -s "$repo/target/debug/rho" "$tmp/bin/rho"
printf '{"server":{"method":"server","url":"http://127.0.0.1:%s/v1"}}\n' "$port" > "$tmp/home/config/rho/connections.json"
printf 'model = "server/local-model"\n' > "$tmp/home/config/rho/config.toml"

# The home rho is given, with symlinks resolved (macOS's temporary folders are under one), so that
# it matches the working directory and rho shows the folder as ~/code/timespan.
home=$(cd "$tmp/home" && pwd -P)
crate="$home/code/timespan"
cp -R "$here/timespan" "$crate"
mv "$crate/gitignore" "$crate/.gitignore"
git -C "$crate" init -q
git -C "$crate" add -A
git -C "$crate" -c user.name=demo -c user.email=demo@example.com commit -qm init

cat > "$tmp/env.sh" <<ENV
export PATH="$tmp/bin:\$PATH"
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export HOME="$home"
export XDG_CONFIG_HOME="$home/config" XDG_DATA_HOME="$home/data" XDG_CACHE_HOME="$home/cache"
unset OPENAI_API_KEY ANTHROPIC_API_KEY OPENROUTER_API_KEY GEMINI_API_KEY GOOGLE_CLOUD_API_KEY GOOGLE_CLOUD_PROJECT GCLOUD_PROJECT
export PS1='\$ '
cd "$crate"
ENV
sed "s#@ENV@#$tmp/env.sh#; s#@OUT@#$repo/docs/images/rho.png#" "$here/rho.tape" > "$tmp/rho.tape"

python3 "$here/server.py" "$port" "$tmp" &
server=$!
sleep 1
(cd "$tmp" && vhs rho.tape)
echo "wrote docs/images/rho.png"
