#!/usr/bin/env bash
# Acceptance of fewer-review-turns: drives $COMPAGNON as a user would.
set -u
export COMPAGNON_NO_UPDATE_CHECK=1
say() { if [ "$2" = 0 ]; then echo "ok $1"; else echo "not ok $1"; fi; }
check() { local name=$1; shift; "$@" >/dev/null 2>&1; say "$name" $?; }
# The `disabled` array of the roles JSON $1, on one line.
disabled() { awk '/"disabled": \[/ { on = 1 } on { printf "%s", $0 } on && /\]/ { exit }' "$1"; }

git init -q . && git config user.email e@x && git config user.name e
"$COMPAGNON" init --yes --no-detect >/dev/null 2>&1
"$COMPAGNON" new change add-auth >/dev/null 2>&1
printf 'roles:\n  newcomer: never\n' >> _compagnon/config.yaml

"$COMPAGNON" roles --at code.review --change add-auth --json > review.json 2>/dev/null
check disabled-names-the-role-set-to-never sh -c "$(declare -f disabled); disabled review.json | grep -q '\"id\": \"newcomer\"'"
check disabled-gives-name-and-origin sh -c "$(declare -f disabled); disabled review.json | grep -q '\"name\": \"Newcomer\"' && disabled review.json | grep -q '\"whenOrigin\": \"project\"'"
"$COMPAGNON" roles --at plan.challenge --change add-auth --json > plan.json 2>/dev/null
check a-step-the-role-does-not-serve-lists-nothing sh -c "$(declare -f disabled); grep -q '\"disabled\"' plan.json && ! disabled plan.json | grep -q newcomer"
"$COMPAGNON" roles --change add-auth --json > all.json 2>/dev/null
check without-at-nothing-is-disabled sh -c "$(declare -f disabled); grep -q '\"disabled\": \[\]' all.json"
"$COMPAGNON" roles --at code.review --change add-auth > review.txt 2>/dev/null
check the-human-output-names-the-disabled-roles grep -q 'Disabled by configuration: .*newcomer\|Disabled by configuration: .*Newcomer' review.txt
"$COMPAGNON" roles --at nowhere --change add-auth --json > unknown.json 2>/dev/null
check an-unknown-step-keeps-the-shape sh -c "grep -q '\"disabled\": \[\]' unknown.json"
printf 'schema: spec-driven\nroles:\n  newcomer: always\n' > _compagnon/changes/add-auth/change.yaml
"$COMPAGNON" roles --at code.review --change add-auth --json > back.json 2>/dev/null
check a-role-turned-back-on-by-the-change-is-not-disabled sh -c "$(declare -f disabled); grep -q '\"disabled\"' back.json && ! disabled back.json | grep -q newcomer"
