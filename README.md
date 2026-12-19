# retrossil

Run newer [Amber](https://amber-lang.com) code on older Amber compilers.

retrossil does for Amber what Babel and core-js do for JavaScript.
Give it the Amber version you have, and it rewrites newer syntax into syntax that version accepts.
It also points imports of standard library functions that version lacks at backported copies.

Under construction. Only Amber 0.5 is a target so far.

## Usage

```sh
cargo run -- --target 0.5 script.ab > script.0.5.ab
```

Anything the target cannot express is either rewritten or reported as an error with its line.
Nothing is passed through unchanged without a check.

## Status

| Amber 0.6 feature | Lowered to 0.5 |
| --- | --- |
| Array destructuring, `let [a, b] = value` | Yes |
| `status()` | Yes, to `status` |
| Union types, `Int \| Text` | Not yet, reported |
| Public variables, `pub const` | Not yet, reported in destructuring |
| `let xs = []` with an inferred type | Not yet |
| New builtins such as `touch` | Not yet |
| `nameof(function)` | Not yet |
| Standard library functions added after 0.5 | Not yet |

## Development

`cargo test` checks each `tests/lowering/<name>.ab` against its lowered snapshot
`<name>.0.5.ab`. CI also runs both with the matching Amber compilers through
[`scripts/compare.sh`](scripts/compare.sh) and requires the same output.
Run `lefthook install` once to format on commit and test on push.

## License

[LGPL-3.0](LICENSE.md), the same as Amber, because the backports are taken from Amber's standard
library.
