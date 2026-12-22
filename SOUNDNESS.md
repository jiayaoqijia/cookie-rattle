# What the proofs say

The [grammar model](cookie/specs/Lib.antt) represents byte strings as lists of natural numbers. The public types
bound byte values to 0 through 255. All four [public functions](cookie/src/lib.rt) have total contracts with no
caller preconditions. The code and proofs target x86-64 Linux.

## Manual review against the standard

The intended language is the cookie-pair production in
[RFC 6265 §4.1.1](https://www.rfc-editor.org/rfc/rfc6265#section-4.1.1). Its name rule refers to the token in
[RFC 2616 §2.2](https://www.rfc-editor.org/rfc/rfc2616#section-2.2). No theorem connects English prose to the model.

- A name is nonempty. `token` gives the positive character ranges left after removing the separators and control
  characters from ASCII. Besides digits and letters, these are the punctuation bytes
  33, 35–39, 42–43, 45–46, 94–96, 124 and 126 in decimal. This excludes 61, the equals sign.
- `octet` allows decimal 33, 35–43, 45–58, 60–91 and 93–126. This includes the equals sign. It excludes double
  quotes, backslashes, commas, semicolons, whitespace, control characters and non-ASCII bytes.
- `every` checks a predicate on each byte, accepting the empty list. `checked` applies it to value bytes.
  `trim` accepts an empty value. A leading double quote requires a second quote at the very end.
  `quoted` tests the last byte of the remaining list and checks everything before it. Its use of natural
  subtraction is safe for the empty list because `closing []` is false. Quotes inside the body fail.
- `sep` counts bytes up to the first equals sign, or all bytes when it is absent. `parse` requires an actual
  separator and checks both fields. It returns the name and raw value. `encode` checks the same fields and
  puts exactly one separator between them. The API performs no whitespace normalization or percent decoding.

## Proof obligations

The [loop invariants](cookie/proofs/Invariants.antt) relate each validation loop to the predicate on its remaining
bytes. The separator loop accounts for the traversed prefix in both the full length and the distance to the
first equals sign. These identities establish the split bound. The [quote proof](cookie/proofs/Lib.antt) uses
the last-byte decomposition to identify the exact interior.

On failure each contract requires rejection by the model. Success fixes every byte of the output, including any
quotes in the raw value. The parser and trimmer return slices borrowed from their inputs. The equations specify
contents and do not express pointer identity.

## Two directions of recovery

The [laws](cookie/specs/Laws.antt) establish the following independently of the Rust reference.

1. `before` proves by induction that a sequence of name bytes preceding a separator contributes exactly its length
   to the split position. `readback` then gives the name and raw value for every valid pair written as bytes.
2. `parts` reconstructs any input containing a separator by concatenating its two parts with that separator.
   `rewrite` proves that every successful parse can be serialized back to the exact original bytes.

The [example](example/src/main.rt) uses the actual writer followed by the reader. The client's contract requires
the original pair on valid fields and failure otherwise. It uses the first law. The printing in the example,
the test generator, comparison driver and benchmarks have no functional correctness claims.

## Limits

The upstream [parser](https://github.com/rwf2/cookie-rs/blob/583059dead6d14ccbc31ce4941047a7bb8c7601e/src/parse.rs)
operates on text, can trim whitespace, and understands attributes. The port rejects syntax outside one whole
strict pair. Agreement with the Rust library on the shared subset is finite test evidence.

The proofs assume the checker, compiler, library contracts, supported target and resource conditions in the
[Rattle threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).
There are no timing, browser policy or authentication guarantees. Only a successful ordinary Bazel build
gives a verdict. This work is unaudited research.
