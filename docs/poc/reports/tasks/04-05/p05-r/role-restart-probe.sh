#!/usr/bin/env bash
set -euo pipefail
umask 077
bin=$(realpath "$1")
d=$(mktemp -d /tmp/ieo-p05-role-probe.XXXXXXXX)
prefix=ieo-p05-${d##*.}
image=501b5c4a5fe4d01a2ef036cb6bed6b7b4c79be13a74bcc5d46bd10fb3687a54d
test "$(podman info --format '{{.Host.Security.Rootless}}')" = true
mkdir -p "$d/bin"
strip --strip-debug -o "$d/bin/ieo-supervisor" "$bin"
chmod 0555 "$d/bin/ieo-supervisor"
cat >"$d/bin/fake-claude" <<'FAKE'
#!/bin/sh
set -eu
case "$PWD" in
  /state/work/p05-fixture) [ -e uncommitted.txt ] || printf 'P05 diagnostic fixture\n' >uncommitted.txt ;;
esac
read -r line
prev=''
for arg in "$@"; do
  if [ "$prev" = --session-id ] || [ "$prev" = --resume ]; then sid=$arg; break; fi
  prev=$arg
done
printf '{"type":"system","subtype":"init","session_id":"%s"}\n' "$sid"
printf '{"type":"rate_limit_event","rate_limit_info":{"status":"allowed","overageStatus":"rejected","isUsingOverage":false}}\n'
printf '{"type":"result","subtype":"success","is_error":false,"session_id":"%s","modelUsage":{"fixture":{"inputTokens":3,"outputTokens":7,"cacheReadInputTokens":20,"cacheCreationInputTokens":10}},"total_cost_usd":0}\n' "$sid"
FAKE
chmod 0555 "$d/bin/fake-claude"
cleanup() {
  for role in development guardrail; do
    if podman container exists "$prefix-$role"; then podman stop "$prefix-$role" >/dev/null || true; fi
  done
}
trap cleanup EXIT
setup() {
  local role=$1 uid=$2 work=$3 root="$d/$1"
  mkdir -p "$root/etc/template" "$root/cred" "$root/state/$work/p05-fixture"
  printf '%s\n' '{"autoMemoryEnabled":false}' >"$root/etc/template/settings.json"
  printf '%s\n' 'not-a-provider-credential' >"$root/cred/oauth_token"
  printf '%s' 'p05-fixture-adapter' | sha256sum | cut -d' ' -f1 >"$root/cred/adapter.sha256"
  jq -n --arg role "$role" '{role:$role,repo:"p05-fixture",state:"/state",etc:"/etc/ieo/role",cred:"/run/ieo/cred",claude:"/opt/ieo/fake-claude",budget:"02-04",share:{max_runs:2,total_seconds:120,billable_tokens:10000,cache_read_tokens:10000},quota_group_id:"p05-fixture",checkpoint_central:"local_only"}' >"$root/etc/supervisor.json"
  start "$role" "$uid"
}
start() {
  local role=$1 uid=$2 root="$d/$1"
  podman run -d --rm --pull=never --name "$prefix-$role" --userns="keep-id:uid=$uid,gid=$uid" --user "$uid:$uid" --network none --read-only --pids-limit=-1 --cap-drop ALL --security-opt no-new-privileges --entrypoint /opt/ieo/ieo-supervisor -v "$root/etc:/etc/ieo/role:ro,Z" -v "$root/cred:/run/ieo/cred:ro,Z" -v "$root/state:/state:Z" -v "$d/bin:/opt/ieo:ro,z" "$image" serve --config /etc/ieo/role/supervisor.json --listen 127.0.0.1:8080 >/dev/null
  for _ in {1..30}; do if request "$role" GET status >/dev/null 2>&1; then return; fi; sleep .2; done
  podman logs "$prefix-$role"
  return 1
}
request() {
  local role=$1 method=$2 path=$3
  shift 3
  podman exec "$prefix-$role" curl -fsS --max-time 3 -X "$method" -H 'Authorization: Bearer p05-fixture-adapter' -H 'Content-Type: application/json' "$@" "http://127.0.0.1:8080/v0/role/$path"
}
launch() {
  local role=$1 op=$2 id=$3
  request "$role" POST "$op" --data-binary "$(jq -nc --arg id "$id" --arg op "$op" --arg role "$role" '{
    attempt_id:$id,prompt:"P05 model-free fixture",
    coordinator:{generation:0,assignment_id:"P05-A",sprint_id:"P05",sprint_revision:1,spec_digest:"fixture",image_digest:"sha256:fixture",profile_id:$role,profile_revision:1},
    limits:{timeout_ms:20000,billable_room:1000,cache_read_room:1000,grace_ms:1500}}
    + if $op=="start" then {session_id:("p05-"+$role)} else {new_session_id:"p05-unused"} end')" >/dev/null
  for _ in {1..40}; do
    if request "$role" GET status | jq -e --arg id "$id" '.running==null and .last.attempt_id==$id and .last.exit_code==0' >/dev/null; then return; fi
    sleep .25
  done
  request "$role" GET status | jq -c "{running,last}" >&2
  return 1
}
setup development 20001 work
setup guardrail 20002 guardrail-cwd
launch development start dev-1
launch guardrail start gr-1
file="$d/development/state/work/p05-fixture/uncommitted.txt"
digest=$(sha256sum "$file")
for role in development guardrail; do
  if [[ $role == development ]]; then uid=20001; else uid=20002; fi
  previous=$(request "$role" GET status | jq -er '.checkpoint.session_id')
  test "$(podman exec "$prefix-$role" cat /proc/1/comm)" = ieo-supervisor
  podman stop "$prefix-$role" >/dev/null
  start "$role" "$uid"
  test "$(request "$role" GET status | jq -er '.checkpoint.session_id')" = "$previous"
  launch "$role" reconnect "$role-2"
  test "$(request "$role" GET status | jq -er '.checkpoint.session_id')" = "$previous"
  printf '%s session_restored=yes\n' "$role"
done
test "$(sha256sum "$file")" = "$digest"
printf 'uncommitted_sha256=%s\n' "${digest%% *}"
printf 'evidence=%s\n' "$d"
