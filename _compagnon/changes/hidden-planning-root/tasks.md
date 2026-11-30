## 1. The decision

- [ ] 1.1 Record the decision "The planning root is .compagnon/, hidden" with `compagnon decision new`, superseding 0014 on the planning root's name only, its context citing the Grep and Glob check, then `compagnon decision accept`; verified by `compagnon decision list` showing it accepted and 0014 superseded, and `compagnon validate --strict`

## 2. Discovery and refusal of the former roots

- [ ] 2.1 In `layout.rs`, `PLANNING_DIR = ".compagnon"` and `FORMER_PLANNING_DIRS = ["_compagnon", legacy::PLANNING_DIR]`; `root::discover` and `init` refuse the first former root found with `legacy_root` naming it; update every test literal `"_compagnon"` of the engine and the CLI to the constant; verified by unit tests in `root.rs` "a command run in a project still on `_compagnon/`", "a command run in a codev project", "a leftover former root next to the planning root", "no planning root at all", an init test refusing `_compagnon/` and writing nothing, and `cargo test --workspace`
- [ ] 2.2 The sources loader refuses a source holding a former root's configuration and no `.compagnon/config.yaml` with `legacy_source`, naming the folder found, never writing; verified by unit tests "a shared standards repository not migrated yet" (`_compagnon/`), "a codev source is refused the same way", "a migrated source is read as usual", and `cargo test --workspace`

## 3. Migration, changelog and doctor

- [ ] 3.1 `compagnon migrate`: `Facts::former_root` names the folder found; `plan` moves `_compagnon/` or `_codev/` to `.compagnon/`, keeps the codev-only operations conditional, detects a skill, managed section or CI workflow still naming a former root, fails with `migration_conflict` naming two roots, and reads `compagnon_version` or `codev_version`; the help text says it moves `_compagnon/` to `.compagnon/`; verified by tests for every scenario of the requirement "`compagnon migrate` converts a former layout in place" (in-memory file system, core and engine), and `cargo test --workspace`
- [ ] 3.2 `compagnon changelog` reads `_compagnon/changes/archive/` then `_codev/changes/archive/` at a ref without `.compagnon/`; verified by the test "a range that spans the move to the hidden folder" beside the existing codev one, and `cargo test --workspace`
- [ ] 3.3 `compagnon doctor` gains the first check `planning_root` (`git check-ignore -v --no-index .compagnon/config.yaml`; passes outside git), in the human and JSON reports and the doctor chapter and JSON-output reference of both editions; verified by the test "git ignores the planning folder" with a `.gitignore` holding `.*`, the freshly-initialized scenario listing it `ok`, and `cargo test --workspace`

## 4. The repository, the assets and the documentation

- [ ] 4.1 Build the binary and run `compagnon migrate` on this repository; commit the move as it is, then sweep `_compagnon/` → `.compagnon/` in the main specs, decisions (re-sealed with `compagnon decision seal <id> --force` for the path alone), archives, `assets/`, `CLAUDE.md`, `.github/`, the code's doc comments, and the home pages' generator (regenerate both pages), leaving this change's deltas and design; verified by `rg -F _compagnon` listing only the exceptions named in design.md, `compagnon validate --strict`, `compagnon doctor` with `planning_root` ok, and `cargo test --workspace`
- [ ] 4.2 Documentation in both editions: every chapter, README and home page names `.compagnon/`; Installation's beginner text says the folder is hidden and how to see it (Finder Cmd + Shift + ., File Explorer View then Hidden items, `ls -a`); `reference/cli.md` gets back a `### compagnon migrate` section with its help, the move from `_compagnon/`, `--dry-run` and the three codes, without codev; add the checks `lines_naming(…, "_compagnon")` (with the migrate-section exception), Installation's hidden-folder sentence and the migrate section; verified by unit tests with a Reviewing a plan chapter saying "open `_compagnon/changes/`" (fails naming it), an Installation without `ls -a` (fails), a reference without the migrate section (fails), `cargo test -p compagnon-cli`, `mdbook build docs/en`, `mdbook build docs/fr`

## 5. Evaluation

- [ ] 5.1 The evaluation runner migrates a case built from a ref before the move, as it does for codev; add the planning case proving the search in the hidden folder (request in plain words, no path, one `modified` requirement) and the suite checks of the requirement "The suite proves Claude finds a spec in the hidden planning root"; verified by `cargo test -p compagnon-evals` (fails without the case, and with a request naming `.compagnon/specs/`)
- [ ] 5.2 With the owner's agreement only (paid), run `compagnon-evals compare` for every step whose skill text changed and the new case against a fresh baseline run, and record the results in `evals.md` of this change; a step outside its baseline's range is re-recorded or reported; verified by the owner's agreement in the conversation and the compare output pasted in `evals.md`

## 6. Final check

- [ ] 6.1 Version 0.8.0 in `Cargo.toml`; run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `mdbook build docs/en`, `mdbook build docs/fr`, `compagnon validate --strict`, `compagnon doctor`; verified by all passing
