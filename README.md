# clayers

Config files stack badly when every environment needs its own copy. clayers reads a
base file plus any number of override files, applies them left to right, and prints
the map that actually takes effect.

## Behaviour

- Flat `key = value` pairs; blank lines and `#` comments are skipped.
- A `#` inside quotes is part of the value, not a comment.
- Later files win, and the winning file is remembered for `--explain`.
- Output is sorted by key, so repeated runs diff cleanly.
- Keys accept letters, digits, `.`, `_` and `-`; anything else is a hard error.
- Values are trimmed and one matching pair of surrounding quotes is removed.

## Usage

```
cargo run --quiet -- base.conf local.conf
```

```
log.level = warn
log.path = /var/log/nginx/error.log
worker.processes = 4
```

Show where each value came from:

```
cargo run --quiet -- base.conf local.conf --explain
```

```
log.level = warn  # local.conf
log.path = /var/log/nginx/error.log  # base.conf
```

`--json` emits the same map for scripts that would rather not parse text.

## Caveats

- No sections, arrays or includes; the format is deliberately flat.
- The first bad line stops the run with its line number and nothing is written.
- Duplicate keys inside a single file keep the last assignment.
- Values are always strings; there is no type coercion.

## Tests

```
cargo test
```
