# Picking up humane-rust in a new Cowork session

Cross-project conventions (pushing, tagging, shared libraries across
sibling repos, comments, test structure) are in
`~/workspace/woodie/docs/COWORK.md`.

## What this is

The Rust port of `humane`: file sizes the way macOS Finder shows them
(`human_size`), and relative dates in Rails ActionView's wording
(`distance_in_time`, `time_ago`). Same algorithm and wording as the Go
original and the Ruby, Swift, Kotlin and TypeScript ports. Created
2026-12-16 in the NetpressLabs org; cujo is its first real user, for the
sizes and ages in its listing.

## The name: `humane-rust` on crates.io, `humane` in code

The plain `humane` crate name was taken (a 2024 testing crate), so the
package is `humane-rust`. Since 0.2.0 (PR #1), the library itself is
named `humane` (`[lib] name = "humane"` in `Cargo.toml`), so code writes
`use humane::human_size;`. expect-rust did the same in its own 0.2.0.

## Design decisions

- **The specs are the Go version's,** ported case for case: 22 for
  `human_size`, 33 for `distance_in_time` and 2 for `time_ago`. A wording
  change starts in the Go `humane` and comes here as the same specs.
- **`at` is an `Option<SystemTime>`, and `when_nil` is what `None`
  returns,** so a caller with a missing date (a scan with no
  `getlastmodified`) needs no guard of its own. cujo passes
  `"an unknown time"`.
- **Direction is picked for you:** a past time reads "3 minutes ago" and
  a future one "in 3 minutes". ActionView leaves that to the caller.
- **`TimeOptions` has a `Default` that matches ActionView's defaults,**
  with `approximate: true`, so callers set only what they change and
  finish with `..Default::default()`. Go needed a `*bool` for
  `Approximate` to get that default; Rust's `Default` makes it a plain
  `bool`.
- **`time_ago` is a one-line wrapper** passing `SystemTime::now()`. The
  specs call `distance_in_time` with a fixed time, so nothing reads the
  real clock.

## Specs

The specs use expect-rust (`use expect::*;`) with rsspec. They began with
a copy of the matchers in `tests/support` and switched to the published
crate once expect-rust existed.

Each context calls a named helper (`with_no_options`,
`with_include_seconds`, `without_approximate`) in its `before_each!`.
The act would rather live once in a `just_before_each!` that returns the
result, but rsspec 0.7.1 can't return a value from that hook. These
specs are the example in Farion-ai/rsspec#2, which asks for it. Once
rsspec ships it, these specs move to it. expect-rust's
`docs/FRAMEWORK.md` explains the pattern.

## Releasing

A `v*` tag publishes: `ci.yml`'s `publish` job checks the tag against
`Cargo.toml`'s version, skips a version already on crates.io, and runs
`cargo publish` with crates.io trusted publishing (no token stored
anywhere). So a release is:

1. Bump `version` in `Cargo.toml` on a branch, with the change, and merge
   the PR.
2. Run `make check` on main, tag `vX.Y.Z` on the merge commit, and push
   the tag (Woodie says yes first).
3. Watch the run, then check crates.io shows the new version.

The specs depend on expect-rust, so a new expect-rust version comes
first: publish it, then run `cargo update -p expect-rust` here and commit
the `Cargo.lock` change. To try an unpublished expect-rust without
touching `Cargo.toml`:

```
cargo test --config 'patch.crates-io.expect-rust.path="../expect-rust"'
```

After a humane-rust release, cujo picks it up the same way.
