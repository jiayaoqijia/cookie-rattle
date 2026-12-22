# Sources and licenses

The implementation, tests, contracts and proofs in this repository are GPL-3.0-only.

- [RFC 6265 §4.1.1](https://www.rfc-editor.org/rfc/rfc6265#section-4.1.1) and
  [RFC 2616 §2.2](https://www.rfc-editor.org/rfc/rfc2616#section-2.2) define the cookie pair, token and value
  grammars. This port implements those rules independently.
- [cookie 0.18.4](https://crates.io/crates/cookie/0.18.4) provides the Rust reference for the tests and benchmarks.
  The [source revision](https://github.com/rwf2/cookie-rs/tree/583059dead6d14ccbc31ce4941047a7bb8c7601e)
  ships under [MIT](licenses/cookie/LICENSE-MIT) or [Apache-2.0](licenses/cookie/LICENSE-APACHE).
  Cargo downloads the crate. Its archive SHA-256 is
  `6d1051564d50bd034562c2205b1757823903e6bdf5f9cc4b0bb1d3d757889010`.
- [Rattle and AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
  are separate build dependencies under the licenses in their repository.
