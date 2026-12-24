# Contributing to cligen-rs

[Open an issue](https://github.com/rogerlew/cligen-rs/issues) for a reproducible
problem or a proposed change. Include the revision, operating system, command,
generation profile, dates, units and expected and observed results. Share a
small runspec and inputs you have permission to publish. For a trajectory
difference, identify the first differing day and the random stream settings.

Keep vulnerabilities, restricted station records and private project details
out of public issues. Contact [Roger Lew](mailto:rogerlew@uidaho.edu) privately
to arrange a secure handoff. See the [code of conduct](CODE_OF_CONDUCT.md).

1. Start a topic branch from current main in a fork or authorized checkout.
   Scope work in a [work package](docs/work-packages/README.md). Document
   interface changes in [specifications](docs/specifications/README.md).
2. Add a regression fixture. Faithful mode follows the pinned Fortran under
   [ADR-0001](docs/decisions/0001-source-code-authority-port.md). Keep that
   source read-only. Label extensions and preserve generation provenance.
3. Run the [repository gates](AGENTS.md#gates-every-package) from the root.
   CI uses Rust 1.92.0, rustfmt, Clippy, llvm-tools-preview, cargo-llvm-cov
   0.8.7 and cargo-crap 0.2.2. Report ignored local capture tests separately.
4. Open a pull request into main with the scientific rationale, fixture
   provenance, test results and any limitations. Resolve comments, update
   the branch and wait for the GitHub Actions check named `cligen-required`.

Keep attribution and license notices with code and data. A contribution
does not automatically assign release authorship or repository access.
