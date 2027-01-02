#!/usr/bin/env bash
# Metadata and support counts only. No event selection or fitting.
set -euo pipefail
store=${1:?supply the B5 store}
for network in ghcn snotel; do
  id=$(jq -er --arg n "$network" '.[$n].release_id' "$store/current.json")
  [[ "$id" =~ ^[0-9a-f]{64}$ ]]
  duckdb -init /dev/null -readonly -bail -json "$store/releases/$id/climate.duckdb" "
    SELECT '$network' AS network, '$id' AS release_id,
      (SELECT schema_id FROM identity) AS schema_id,
      (SELECT count(*) FROM stations) AS stations,
      (SELECT sum(span_hours)::BIGINT FROM stations) AS station_hours,
      min(local_date) AS first_date, max(local_date) AS last_date,
      count(*) AS days, count(*) FILTER (hours_in_span = 24) AS full_spans,
      count(*) FILTER (hours_in_span BETWEEN 1 AND 23) AS partial_spans,
      sum(hours_in_span)::BIGINT AS daily_hours, (SELECT count(*) FROM hourly) AS hourly_rows
    FROM daily"
done | jq -es 'add | select(length == 2 and all(.[];
  .station_hours == .daily_hours and .daily_hours == .hourly_rows and
  .days == .full_spans + .partial_spans))'
