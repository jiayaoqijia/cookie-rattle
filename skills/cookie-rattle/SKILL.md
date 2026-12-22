---
name: cookie-rattle
description: Use strict HTTP cookie pairs from Rattle. Check token names, parse raw values and surrounding quotes, and prove exact read and write round trips.
license: GPL-3.0-only
---

Read the [API](../../README.md#api), [proof limits](../../SOUNDNESS.md) and [input policy](../../SECURITY.md)
before using this unaudited prototype.

- Use the Bazel label `@cookie_rattle//cookie:cookie` and import from `cookie`. Keep the application's compiler
  and package pins. The module name is `cookie_rattle`.
- Feed a single cookie pair to `parse`. Both returned byte slices borrow from the input. Preserve the raw value
  for exact serialization. Call `value_trimmed` separately when a consumer needs the bytes between the quotes.
- Check for `None` on invalid inputs. Empty values are valid. Embedded equals signs are data after the separator.
  Spaces and semicolons are invalid even inside quotes. Never concatenate unvalidated fields into a header.
- The functions do not support whole headers, cookie attributes, storage or authentication. Use synthetic data.
- For proofs see the [client](../../example/src/main.rt), [client proof](../../example/proofs/Lib.antt)
  and [recovery laws](../../cookie/specs/Laws.antt). Run an ordinary Bazel build and the Rust comparison
  after changes. Development targets provide no verdict.
