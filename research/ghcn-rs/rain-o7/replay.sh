#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
for step in init stage fetch fit score;do bash "$src/$step.sh";done
for step in national national-score;do bash "$src/$step.sh";done
