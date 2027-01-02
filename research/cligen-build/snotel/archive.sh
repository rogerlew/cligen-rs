# Sourced by dispatch.sh in private scratch. Each transition is checked
# against a local, freshly constructed predecessor before it is retired.
bash "$c/receipts.sh"
shasum -a256 -c "$checks/predictors.sha256"
duckdb -list -bail :memory: < "$c/warnings.sql"
shasum -a256 -c maxima.sha256 >/dev/null
bash "$c/publish.sh"
duckdb -readonly -list -bail candidate.duckdb < "$c/check.sql"
duckdb -readonly -list -bail candidate.duckdb < "$c/solar-audit.sql"

# Regenerate I7 from the unmasked rainfall and the original 118 development donors.
mkdir i7
(
 cd i7
 map=$c/i7
 ln -s ../candidate.duckdb base.duckdb
 duckdb -readonly -list -bail base.duckdb < "$map/preflight.sql"
 duckdb -list -bail :memory: < "$map/support.sql"
 shasum -a256 -c "$checks/i7.sha256" "$checks/axis.sha256"
 mkdir parallel
 (
   cd parallel
   ln -s "$data/common.i7" stage
   ln -s ../inputs.csv ../hours.parquet .
   ghcn-snotel-i7
   cmp mask.csv ../selected.csv
   shasum -a256 -c "$checks/factors.sha256"
 )
 cp -c ../candidate.duckdb v2.duckdb || cp ../candidate.duckdb v2.duckdb
 duckdb -list -bail v2.duckdb < "$map/upgrade.sql"
 duckdb -readonly -list -bail v2.duckdb < "$map/check.sql"
)
# APFS clones are an optimization. The disk budget includes a full copy.
unlink candidate.duckdb
mv i7/v2.duckdb v2.duckdb

# Reconcile Porter Canyon, including the boundary report and the daily budget.
ln -s "$data/snotel.precip/grid/518_250.parquet" era.parquet
ln -s "$data/snotel.precip/prism/precip.parquet" history.parquet
ln -s "$data/snotel.precip/prism/time/precip.parquet" recent.parquet
shasum -a256 -c "$data/snotel.porter/awdb.sha256" "$data/snotel.porter/grids.sha256"
duckdb -readonly -list -bail v2.duckdb < "$c/porter/pre.sql"
cmp "$data/snotel.porter/awdb.sha256" awdb.sha256
cmp "$data/snotel.porter/clock.csv" clock.csv
porter
cp -c v2.duckdb candidate.duckdb || cp v2.duckdb candidate.duckdb
bash "$c/porter/aggregates.sh" > aggregates.sql
duckdb -list -bail candidate.duckdb < "$c/porter/upgrade.sql"
duckdb -readonly -list -bail candidate.duckdb < "$c/porter/check.sql" |tee checks.txt
duckdb -readonly -list -bail candidate.duckdb < "$c/porter/scope.sql" |tee scope.txt
shasum -a256 -c "$checks/porter.sha256"
unlink v2.duckdb
test ! -e candidate.duckdb.wal
