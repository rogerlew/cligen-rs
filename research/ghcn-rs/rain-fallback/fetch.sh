#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../../docs/work-packages/20261230-ghcn-rain-fallback/raw/validation/era"
awk '{print $2,$3 > ("cells-"$1)}' request
cut -d' ' -f1 request|sort -u|xargs -n1 -P 12 bash -ec '
for i in 1 2 3;do
 node receive.mjs precipitation "$0" "cells-$0" && exit 0
 sleep 2
done
exit 1'
