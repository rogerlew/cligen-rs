# Qualify and publish cligen-rs 6.0.0

The release operator owns publication. GitHub Actions builds read-only
candidates. The checkout must be clean, including release documents.
Use a fresh directory per attempt. Keep credentials out of build jobs.

## Before a tag

1. Run the [repository gates](../AGENTS.md#gates-every-package),
   `cargo deny --locked check licenses`, `cargo package --locked --list`,
   and `python -m unittest discover -s tools` with Python 3.12 and
   jsonschema 4.25.1. Run `cffconvert --validate` using cffconvert 2.0.0
   in a separate environment. Verify author, funding, notices, license,
   package version, supported targets and notes against the
   [management plan](software-management.md). Inventory the station test
   archive and observations separately from the Rust license.
2. Use a release branch run for rehearsal. After all changes merge,
   dispatch `gh workflow run build.yml --ref main`. Require one successful
   main run of that workflow at the exact intended SHA. Record run ID,
   head, rustc, linker logs, targets, test counts, golden comparisons and
   ignored tests. Linux GNU x64, Windows MSVC x64 and Apple Silicon each
   build from the checkout and a clean frozen extraction with an empty
   Cargo home. The `rehearse` job checks the six candidates together.
3. From the exact commit, set `RUN` to the successful run ID and execute
   the following. Compare the two qualification JSON files. Check the
   generated GitHub archive before triggering the Zenodo webhook.

```sh
gh run view "$RUN" --json workflowName,headSha,headBranch,event,conclusion,url
gh run download "$RUN" --dir target/inputs
gh api "repos/rogerlew/cligen-rs/zipball/$(git rev-parse HEAD)" > target/github.zip
python tools/check_snapshot.py target/github.zip
python tools/release.py target/inputs/source target/check --run-id "$RUN" distribute target/inputs
cmp target/check/qualification.json target/inputs/rehearsal/qualification.json
(cd target/inputs/rehearsal && sha256sum --check SHA256SUMS)
gh api repos/rogerlew/cligen-rs/immutable-releases
```

4. Inspect the extracted bundles. Verify hashes before running the binaries.
   Check the [sidecars](specifications/SPEC-EXECUTABLE-METADATA.md) against
   native probes. Retain copies of the source and evidence outside Actions.
   Any change requires a new qualification. If release immutability prevents
   adding assets later, resolve the deposit sequence before publishing.

## Source and deposit

Obtain release authorization for the exact commit, tag and assets. Check
for an existing tag, release and deposit before any write. Publish the
qualified commit once as v6.0.0 with the offline source tarball and its
checksum, license, build instructions and a note that binaries are pending.
Keep data releases separate. [Zenodo processes a published release](https://help.zenodo.org/docs/vcs/archive-software/vcs-upload/).
Do not rely on the attached tarball being included in the deposited ZIP.

Check the actual record for repository, tag, authors, software type,
version, license, version DOI and distinct concept DOI. Download its ZIP
as `target/zenodo.zip` and run `python tools/check_snapshot.py target/zenodo.zip`.
Compare the peeled tag and release SHA, exported paths and every file hash.
Stop on a wrong or missing record. Reconcile the same delivery with Zenodo
before retrying. Never move the tag, replace issued bytes or create a second
deposit to work around an error.

## Optional binaries and evidence

Only an operator who verified the live metadata may prepare
`target/record.json`. Set `qualification` to the complete downloaded
qualification object and `version_doi`, `concept_doi` and `zenodo_sha256`
to the verified values. The record attests the DOI mapping. The tool
checks the ZIP contents, run, tag and candidates. It cannot authorize
publication or establish award compliance.

```sh
python tools/release.py target/inputs/source target/final --run-id "$RUN" distribute target/inputs --verified-record target/record.json
(cd target/final && sha256sum --check SHA256SUMS)
```

Compare the executable and final sidecar hashes in inventory.json with
each extracted ZIP and repeat the native probe. Upload only approved
assets without replacing the existing source. Download anonymously, verify
checksums and repeat the smoke tests. Retain the inventory, release URL,
version and concept DOI, deposit hash, date, source download URL and
checksums under `release/records/v6.0.0.json`. Update
[the index](../release/DOIS.md) and README via a follow-up PR. Use a
version DOI for a specific result and the concept DOI for the project.
