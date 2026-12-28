#!/bin/bash
set -euo pipefail
r=$PWD/research/ghcn-rs/validation
cd "$1"
if [[ ! -f prism/prism.parquet ]];then
    mkdir -p prism; cp continental prism/sites.txt
    (cd prism && "$r/prism.sh" && "$r/pack.sh" prism)
fi
if [[ ! -f era/era.parquet ]];then
    mkdir -p era
    (cd era && split -l 24 ../locations group- && "$r/era.sh" && "$r/pack.sh" era)
fi
cp prism/prism.{json,parquet} era/era.{json,parquet} inputs/
cd inputs
sha=$(shasum -a 256 stations.parquet|cut -d' ' -f1)
jq -n --arg sha "$sha" '{schema:"temperature-validation-v1",source:"GHCNh national masked temperature, 64 test and 381 dev",axis:"UTC 2022-01-02 08 to 2025-01-02 08 exclusive",units:"C",parquet_sha256:$sha}' > stations.json
shasum -a 256 era.{json,parquet} prism.{json,parquet} stations.{json,parquet} > ../cache.sha256
