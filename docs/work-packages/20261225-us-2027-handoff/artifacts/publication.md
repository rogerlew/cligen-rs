# Hosting the eight provisional station snapshots

This replaces the two-archive hosting instructions for future deployment.
No authorization or deployment follows from the local checks.

1. Before enabling publication, confirm distribution approval for the exact
   eight exports, credits, summaries and investigations. Reconcile the
   [earlier scope](../../20261224-us-2027-b5a-b6/artifacts/rights.md)
   with all subsequent additions. Keep the source archives, private station
   comparisons, evaluation records and project binaries off the runner.
2. On the isolated Linux x64 runner labelled `cligen-pages-isolated`,
   mount the eight approved station downloads read-only in
   `/srv/cligen/approved`. Supply `2027.b4.1.tar.gz` and
   `2027.b6.1.tar.gz` through `2027.b6.7.tar.gz`. The build reads these
   directly and verifies their digests. Use fresh output directories.
   Never include the private preview or its extra build arguments.

   ```bash
   python3 -B tools/pages/build.py _site --packages /srv/cligen/approved
   python3 -B tools/pages/check.py _site --packages /srv/cligen/approved
   ```

3. After integration and approval, enable `CLIGEN_PAGES_READY=true` and
   use the [main-only workflow](../../../../.github/workflows/pages.yml).
   Verify all eight hosted downloads against the committed release receipts,
   check the corresponding New Meadows links and repeat the Releases
   project example with each version on a trusted consumer machine.
   Extract each verified archive into its own version directory there.
   Retain the executable digest and project pins with the results.

Local rehearsal with only the eight archives passed for 62 assets and
2,765 routes. Hosted verification remains outstanding.
