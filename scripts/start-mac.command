#!/bin/zsh
set -eu
cd -- "${0:A:h}"
bin="./yourrss"
[[ -x "$bin" ]] || bin="../target/release/yourrss"
if [[ ! -x "$bin" ]]; then
  print -u2 "Build the project with cargo build --release --locked, or extract the full Mac bundle."
  exit 1
fi
port=8877
base_url="http://127.0.0.1:$port"
ready() {
  /usr/bin/curl --noproxy '*' --max-time 1 -fsS "$base_url/api/v1/integrations" 2>/dev/null | /usr/bin/grep -q '"mcpServers":{"yourrss":'
}
if ready; then
  /usr/bin/open "$base_url/"
  exit
fi
"$bin" serve --port "$port" &
server_pid=$!
trap 'kill "$server_pid" 2>/dev/null || true' EXIT
for attempt in {1..100}; do
  if ready; then
    /usr/bin/open "$base_url/"
    wait "$server_pid"
    exit
  fi
  if ! kill -0 "$server_pid" 2>/dev/null; then
    wait "$server_pid"
    exit 1
  fi
  sleep 0.2
done
print -u2 "YourRSS did not start. Check the terminal output."
exit 1
