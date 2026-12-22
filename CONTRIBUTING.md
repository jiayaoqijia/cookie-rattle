# Contributing

Use [private reporting](SECURITY.md) for security concerns. For other issues, give a minimal synthetic input,
the exact bytes expected and the relevant grammar rule.

1. For a grammar change, review [the model](cookie/specs/Lib.antt) against the two RFCs first.
2. Preserve the public contracts and [both round trips](cookie/specs/Laws.antt).
3. Add tests for valid and invalid inputs. Explain any divergence from the upstream Rust parser.
4. Run the [quickstart](README.md#quickstart) on x86-64 Linux. Report the full build exit and comparison count.
   Include both sets of timings for performance changes.
5. Credit third-party material in [THIRD_PARTY.md](THIRD_PARTY.md). Contribute under GPL-3.0-only.
