<p align="center"><img src="docs/logo.svg" width="112" alt="Cookie with a check mark" /></p>
<h1 align="center">cookie-rattle</h1>
<p align="center"><strong>Parse one HTTP cookie pair and keep every byte</strong><br />
A strict subset of <a href="https://docs.rs/cookie/0.18.4/cookie/">cookie 0.18.4</a>
in <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56">Rattle</a></p>
<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/round%20trips-proved-18634b" alt="Round trips proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/test%20rows-197343-255da3" alt="197,343 test rows" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-unaudited-orange" alt="Unaudited research" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>
<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

In `theme="blue=2"`, the first equals sign separates the fields. The second belongs to the value.
Keep the raw value to reproduce the original bytes. Ask for the unquoted value separately.

```rust
let wire = b"theme=\"blue=2\"";
let (name, raw) = parse(wire).unwrap();
assert!(name == b"theme" && raw == b"\"blue=2\"");
assert!(value_trimmed(raw).unwrap() == b"blue=2");
assert!(serialize(name, raw).unwrap().as_slice() == wire);
assert!(parse(b"theme=blue; Path=/").is_none());
```

| Evidence | Scope |
|:--|:--|
| Proved | Exact checks, including rejection, against the byte grammar |
| Proved | Reading valid serialized fields recovers both fields |
| Proved | Writing any successfully parsed pair recovers the original input |
| Tested | 197,343 rows against an independent grammar check, with Rust comparisons on shared inputs |
| Reviewed by hand | Correspondence between the grammar and the RFCs |

## Features

- Check a nonempty ASCII token name and a quoted or unquoted cookie value.
- Preserve case, empty values, percent signs and embedded equals signs.
- Return byte slices borrowed from the input when reading. Validate both fields before allocating output.
- Reject incomplete quotes, spaces, commas, semicolons, backslashes and non-ASCII bytes in the value.

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3 and Bazel 9.3.1. See the
[Rattle build guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md).
If you already built this revision, start at the second clone in the same parent directory.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/cookie-rattle.git
cd cookie-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/cookie.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/cookie.bin"
```

Look for build exit 0, `read theme with quoted value blue=2` and `vector_test: 197343 passed, 0 failed`.

## Formal verification

The writer accepts exactly the valid fields and inserts one equals sign. The reader requires a separator and a
valid pair. The two [round-trip theorems](cookie/specs/Laws.antt) connect these operations in both directions.

```mermaid
flowchart LR
    A[Valid fields] --> W[Serialize]
    W --> P[Parse]
    P --> B[Same fields]
    C[Accepted bytes] --> R[Parse]
    R --> S[Serialize]
    S --> D[Same bytes]
```

### What is proved

- The four [public contracts](cookie/src/lib.rt) cover every input, including failure.
- For any valid name and value, parsing the serialized pair recovers the exact name and raw value.
  The [example client](example/src/main.rt) uses this law to prove a round trip through the actual API.
- For any successfully parsed input, serialization recovers all original bytes, including the surrounding
  quotes on a quoted value. Removing those quotes is a separate operation.

### What the proofs rest on

The [model](cookie/specs/Lib.antt) interprets
[RFC 6265 §4.1.1](https://www.rfc-editor.org/rfc/rfc6265#section-4.1.1) with the token rule in
[RFC 2616 §2.2](https://www.rfc-editor.org/rfc/rfc2616#section-2.2).
[SOUNDNESS.md](SOUNDNESS.md) maps its definitions to the grammar and describes the trust assumptions.
Equivalence to Rust or to a browser's parser is outside the proof.

### What it took

The library has 67 lines of implementation, 19 of contracts, 47 of model definitions and 45 of proofs.
The counts exclude comments, blank lines and client programs.

## Design

The parser looks for the first equals sign and validates each side. A quoted value requires a distinct closing
quote. Its interior obeys the same character rules as an unquoted value. Only a successful parse returns slices.

```mermaid
flowchart TD
    A[Input bytes] --> B{Equals sign present?}
    B -- No --> X[Reject]
    B -- Yes --> C{Nonempty token name?}
    C -- No --> X
    C -- Yes --> D{Value opens with a quote?}
    D -- No --> E[Check whole value]
    D -- Yes --> F{Final quote present?}
    F -- No --> X
    F -- Yes --> G[Check interior]
    E --> H{All bytes allowed?}
    G --> H
    H -- No --> X
    H -- Yes --> I[Return name and raw value]
```

## API

All functions live in `cookie`. Inputs are byte slices. Invalid input produces `false` or `None`.

| Call | Result | Meaning |
|:--|:--|:--|
| `valid_name(name)` | `bool` | Check the complete name |
| `value_trimmed(raw)` | `Option<&[u8]>` | Validate and return the unquoted contents |
| `parse(input)` | `Option<(&[u8], &[u8])>` | Borrow the name and raw value |
| `serialize(name, raw)` | `Option<Vec<u8>>` | Validate and write a single pair |

## What is missing

The scope ends at one complete cookie pair. Rust's `Cookie::parse` accepts broader syntax, including whitespace
and Set-Cookie attributes. Here `a=b; Path=/` fails. A semicolon is outside the value grammar.

There is no full header parser, attribute support, percent decoding, cookie jar, signing, encryption or browser
policy. There is no check that an origin may set a particular cookie name. No proof covers whole HTTP messages.

## AI skill

Review the [skill](skills/cookie-rattle/SKILL.md) and [plugin metadata](.claude-plugin) before installing.
The skill describes the Bazel target, the raw value and the round-trip laws.

## Layout

| Directory | Contents |
|:--|:--|
| [cookie/src](cookie/src) | Library and public contracts |
| [cookie/specs](cookie/specs) | Grammar and laws |
| [cookie/proofs](cookie/proofs) | Loop invariants and proof terms |
| [example](example) | Client with a checked round trip |
| [tests](tests) | Rust generator and comparison driver |
| [bench](bench) | Shared timing loop and adapters |

## Tests

The [generator](tests/oracle/src/main.rs) uses exclusion lists for the strict grammar. It runs Rust
`Cookie::parse` on all UTF-8 inputs, even those the grammar rejects. For every accepted pair, the
[comparison driver](tests/vector_test/src/main.rs) checks the name, raw and unquoted values, and formatted
bytes against Rust cookie 0.18.4. It also checks both validators and the writer on separate field inputs,
including 21,166 valid writes compared with Rust's `Cookie::new` and display implementation.

| Parser outcome | Rows |
|:--|--:|
| Both accept | 21,247 |
| Only the more permissive Rust parser accepts | 30,726 |
| Both reject UTF-8 text | 1,497 |
| Non-UTF-8 bytes rejected by the port, outside the Rust text API | 143,873 |
| Total | 197,343 |

The corpus includes every two-byte name with a fixed value, every two-byte value with a fixed name,
all pairs of single bytes, quoted single bytes, absent separators, malformed quotes and long fields.
Different field combinations can produce the same wire bytes. Counts refer to test rows.

### Planted bugs

Each row describes a separate temporary change. Each changed build left an open return goal in the named
contract. The original and restored versions built successfully.

| Change | Contract |
|:--|:--|
| Reject apostrophes in names | `token` |
| Allow commas in values | `octet` |
| Accept the empty name | `valid_name` |
| Succeed on the first invalid name character | `valid_name` |
| Succeed on the first invalid value character | `payload` |
| Treat a leading number sign as the opening quote | `value_trimmed` |
| Accept a number sign in place of the closing quote | `value_trimmed` |
| Return an invalid unquoted value as valid | `value_trimmed` |
| Report a found separator at offset zero | `separator` |
| Validate the name twice and skip the value | `parse` |
| Write the value in the name position | `serialize` |
| Write the name in the value position | `serialize` |

## Benchmarks

Nanoseconds per 1,000 parses, best of nine trials of one million reads each, on an Intel Xeon 2.20 GHz Linux VM
with rustc 1.97.1. The [loop](bench/src/times.rs) reads a fixed valid input and consumes the name and raw value
lengths. Rust uses `Cookie::parse` on text. Rattle uses `parse` on bytes.

| Input | Rattle | Rust LTO | Rust LTO with AVX2 |
|:--|--:|--:|--:|
| 3 bytes | 16,716 | 66,395 | 49,456 |
| 14 bytes, quoted value | 55,654 | 74,763 | 59,832 |
| 70 bytes | 216,274 | 85,745 | 65,193 |

The port took less time on the two shorter inputs and over three times as long as Rust with AVX2 on the longer
one. The two operations cover different grammars. The port checks every value byte, while Rust also supports
attributes. These measurements on a shared VM can vary. To reproduce on an AVX2 machine, run

```bash
bazel run //bench
(cd bench/rust && CARGO_TARGET_DIR=target/vanilla cargo run --release)
(cd bench/rust && CARGO_TARGET_DIR=target/avx2 RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

## FAQ

**Can I send a full Cookie or Set-Cookie header to the parser?**

It expects a single pair without a header name. Spaces and attribute separators fail. Use a full HTTP
implementation for entire headers and browser policy.

**Do quotes allow spaces or escapes?**

Both forms use the same byte alphabet inside the value. Backslashes and spaces are invalid in either form.
Empty values work both ways, as in `a=` and `a=""`. The parser keeps them distinct.

**Why use byte slices?**

A caller can reject non-ASCII bytes directly and borrow the exact input fields without decoding or allocating.

## Security

See [SECURITY.md](SECURITY.md) for private reporting and input handling.
[RUSTSEC-2017-0005](https://rustsec.org/advisories/RUSTSEC-2017-0005.html) concerns Max-Age and
[RUSTSEC-2026-0594](https://rustsec.org/advisories/RUSTSEC-2026-0594.html) concerns private cookies.
Both features lie outside this port and its proofs.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) describes the expected proof and test checks.

## License and credits

[GPL-3.0-only](LICENSE). The Rust cookie authors provide the reference implementation for comparison.
See [THIRD_PARTY.md](THIRD_PARTY.md) for sources and licenses.
