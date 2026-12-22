# Security

This port is unaudited research software. Keep it out of production. Use
[private vulnerability reporting](https://github.com/jiayaoqijia/cookie-rattle/security/advisories/new)
for potential security problems. Include both revisions, the expected behavior, the observed result and a
minimal synthetic input. Keep real cookies, credentials, private data and secrets out of reports and logs.

## Input policy

- Parse exactly one cookie pair. A full request header can contain many pairs. A Set-Cookie response can
  contain attributes. Decide which syntax is present and process it with the appropriate full-header parser.
- Limit sizes before buffering inputs. The grammar has no length cap. Parsing checks bytes and serialization
  allocates output. Resource exhaustion and timing fall outside the proof.
- The API preserves case, percent signs and surrounding quotes. Apply application-specific rules before
  using a value. Never assume a percent-decoded string still satisfies the original byte constraints.
- Validate origin, scope, lifespan, prefix restrictions, duplicate names and required attributes separately.
  Even a perfectly formed pair may be malicious. No API here authenticates, signs or encrypts data.

## Upstream advisories

[RUSTSEC-2017-0005](https://rustsec.org/advisories/RUSTSEC-2017-0005.html) concerns Max-Age handling.
[RUSTSEC-2026-0594](https://rustsec.org/advisories/RUSTSEC-2026-0594.html) concerns private cookie jars.
Neither feature is implemented here. The proofs cover neither advisory. See [SOUNDNESS.md](SOUNDNESS.md).
