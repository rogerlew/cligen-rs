#!/bin/bash
# Provisioned for this user's local benchmark and synthetic preflight only.
set -eu
bin=$(dirname "$0")/../bin/weppcliff
args=("$@")
for ((i=0;i<${#args[@]};i++)); do
    if [[ ${args[i]} == -la ]]; then
        [[ ${args[i+1]:-} == y ]] || exit 2
        exec "$bin" "$@"
    fi
done
exec "$bin" "$@" -la y
