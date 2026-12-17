# humane-rust

[![Rust](https://img.shields.io/badge/Rust-2024_edition-DEA584.svg?logo=rust&logoColor=white)](Cargo.toml)
[![CI](https://github.com/netpresslabs/humane-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/netpresslabs/humane-rust/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/humane-rust.svg)](https://crates.io/crates/humane-rust)
[![License](https://img.shields.io/github/license/netpresslabs/humane-rust.svg)](LICENSE)

File sizes that read exactly the way macOS Finder shows them (`"4.1 MB"`,
`"226 KB"`), and relative dates in Rails ActionView's wording (`"about 3 hours
ago"`, `"in 3 minutes"`), for Rust. No dependencies; times are the standard
library's `SystemTime`.

```rust
use std::time::{Duration, SystemTime};

use humane::{TimeOptions, distance_in_time, human_size, time_ago};

human_size(225_935); // "226 KB"

let mtime = SystemTime::now() - Duration::from_secs(180);
time_ago(mtime, &TimeOptions::default()); // "3 minutes ago" -- relative to the real clock

let now = SystemTime::now();
distance_in_time(Some(mtime), now, &TimeOptions::default()); // "3 minutes ago" -- explicit relative_to, for tests
```

## Install

```
cargo add humane-rust
```

The package is `humane-rust` on crates.io, since `humane` was already taken,
but the library is named `humane`: `use humane::human_size;` and so on.

## File sizes

The `human_size` function matches Foundation's `ByteCountFormatter` (file
style), which is what macOS Finder shows, and is checked against real Finder
output:

- 1000-based units with capitalized labels: `KB`, `MB`, `GB`, `TB`, and up.
- A fixed number of decimal places per unit -- none for KB, one for MB, two
  for GB and above -- with trailing zeros dropped (`"2 MB"`, not `"2.0 MB"`).
- Rounds half up, and moves up a unit when rounding reaches 1000:
  999,999 bytes is `"1 MB"`, not `"1000 KB"`.
- Zero bytes is `"Zero KB"`, and anything under 1000 bytes is spelled out
  (`"1 byte"`, `"7 bytes"`).

```rust
human_size(2_579);         // "3 KB"
human_size(4_132_383);     // "4.1 MB"
human_size(999_999);       // "1 MB"
human_size(5_240_000_000); // "5.24 GB"
```

## `distance_in_time` and `time_ago`

Two entry points, same naming split as ActionView's own
`distance_of_time_in_words`/`time_ago_in_words`:

- **`distance_in_time(at, relative_to, &opts)`** -- the explicit,
  fully-tested core. Takes both times, with `at` as an `Option<SystemTime>`
  for a timestamp that may be missing, so it's what tests should call.
- **`time_ago(at, &opts)`** -- the convenience for the common "drop into a
  view" case. Supplies `SystemTime::now()` as `relative_to`.

The wording follows ActionView's `distance_of_time_in_words`, with one
difference: direction is picked for you. A past time reads `"3 minutes ago"`
and a future one `"in 3 minutes"`, where ActionView leaves that to the caller.

Both take a `TimeOptions`, whose `Default` already matches ActionView's own
defaults. Set only the fields you want to change, and fill in the rest with
`..Default::default()`:

- **`approximate`** (default `true`): prefixes `"about"`/`"in about"` on the
  hour-scale buckets (1 hour, and 2..24 hours), matching ActionView's
  `distance_of_time_in_words` wording for those buckets exactly (down to its
  44:30/89:30 rounding cutoffs), through the "1 day" bucket.
- **`include_seconds`** (default `false`): under 30 seconds, collapses to
  `"less than a minute ago"`/`"in less than a minute"` instead of an exact
  second count. Matches ActionView's `include_seconds` default.
- **`when_nil`** (default `""`): if `at` is `None`, `distance_in_time`
  returns this string without formatting -- for a scan, download, or other
  record that doesn't have a timestamp yet.

```rust
let opts = TimeOptions { approximate: false, ..Default::default() };
distance_in_time(Some(at), relative_to, &opts); // "15 hours ago", not "about 15 hours ago"

let opts = TimeOptions { when_nil: "an unknown time".into(), ..Default::default() };
distance_in_time(None, SystemTime::now(), &opts); // "an unknown time"
```

## Scope

Finder's byte-count style, and a numeric (non-calendar-aware) relative time
style through the "1 day" bucket -- that's the whole surface area today.
Alternate size units/styles and a named style (`"yesterday"`,
calendar-boundary-aware) aren't implemented -- contributions welcome.

## Development

```
make test
make check
```

The `make test` target prints the full nested describe/context/it output from
[rsspec](https://crates.io/crates/rsspec); `make check` runs rustfmt, clippy
and the specs together, quietly unless something fails.
