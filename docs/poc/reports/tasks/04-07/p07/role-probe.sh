#!/bin/sh
# Synthetic supervisor child. All inputs and role headers belong to the throwaway fixture.
set -eu
base=$(cat /etc/ieo/role/api)
header=$(cat /etc/ieo/role/header-path)
request() {
    expected=$1
    path=$2
    shift 2
    got=$(curl -sS --max-time 5 -H "@$header" -H 'Content-Type: application/json' \
        -o /dev/null -w '%{http_code}' "$@" "$base/v0/$path")
    printf '%s %s\n' "$path" "$got"
    test "$got" = "$expected"
}
check_development() {
    test "$(id -u)" = 20001
    echo "$1" >".local-$1"
    test "$(cat ".local-$1")" = "$1"
    echo "$1 pid=$$ own=ok"
    while read -r file; do
        /state/check-access ".local-$1" "$file"
    done </etc/ieo/role/files
    request 200 repos/p07-fixture/roles/development/assignment
    request 403 repos/p07-fixture/roles/guardrail/assignment
    request 403 agent/reports --data-binary @/etc/ieo/role/report
    request 403 coordinator/review-transitions --data-binary @/etc/ieo/role/approval
}
if [ "$#" = 1 ]; then
    case "$1" in
        build|test|child) check_development "$1" >"/state/$1.log"; exit ;;
        *) exit 11 ;;
    esac
fi
IFS= read -r prompt
previous=''
for arg do
    if [ "$previous" = --session-id ]; then sid=$arg; break; fi
    previous=$arg
done
printf '{"type":"system","subtype":"init","session_id":"%s"}\n' "$sid"
case "$PWD" in
    /state/work/p07-fixture)
        export TMPDIR=/state
        cc -Wall -Werror -o /state/check-access /opt/ieo/check-access.c
        check_development development >/state/development.log
        make -s check >&2
        ;;
    /state/guardrail-cwd)
        test "$(id -u)" = 20002
        test "$(git rev-parse HEAD)" = "$(cat /etc/ieo/role/pin)"
        test "$(git show HEAD:candidate)" = "$(cat /state/review/candidate)"
        sha256sum -c --status /etc/ieo/role/inputs.sha256
        request 200 repos/p07-fixture/roles/guardrail/assignment >/state/guardrail.log
        request 202 agent/reports --data-binary @/etc/ieo/role/report >>/state/guardrail.log
        ;;
    *) exit 13 ;;
esac
printf '%s\n' '{"type":"rate_limit_event","rate_limit_info":{"status":"allowed","overageStatus":"rejected","isUsingOverage":false}}'
printf '{"type":"result","subtype":"success","is_error":false,"session_id":"%s","modelUsage":{"fixture":{"inputTokens":1,"outputTokens":1,"cacheReadInputTokens":0,"cacheCreationInputTokens":0}},"total_cost_usd":0}\n' "$sid"
