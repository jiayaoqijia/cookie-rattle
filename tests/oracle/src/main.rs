// Copyright 2026 The cookie-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use cookie::Cookie;
use std::{collections::BTreeSet, str::from_utf8};

// Use exclusion lists from the RFCs, independently of the port's positive ranges.
fn token(s: &[u8]) -> bool {
    !s.is_empty() && s.iter().all(|&b| b.is_ascii_graphic() && !b"()<>@,;:\\\"/[]?={}".contains(&b))
}

fn value(s: &[u8]) -> bool {
    let body = match s {
        [b'"', inner @ .., b'"'] => inner,
        _ => s,
    };
    body.iter().all(|&b| b.is_ascii_graphic() && !b"\",;\\".contains(&b))
}

fn pair(s: &[u8]) -> bool {
    let Some(i) = s.iter().position(|&b| b == b'=') else { return false; };
    token(&s[..i]) && value(&s[i + 1..])
}

fn block(out: &mut Vec<u8>, s: &[u8]) {
    out.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    out.extend(s);
}

fn main() {
    let mut rows = BTreeSet::new();
    let mut push = |n: &[u8], v: &[u8]| {
        rows.insert((n.to_vec(), v.to_vec(), [n, b"=", v].concat()));
    };
    for a in 0..=255 {
        push(&[a], b"");
        push(b"x", &[a]);
        push(b"x", &[34, a, 34]);
        for b in 0..=255 {
            push(&[a], &[b]);
            push(&[a,b], b"z");
            push(b"x", &[a,b]);
        }
    }
    for n in ["", "theme", "user name", "x=", "__Host-site", "a;b", "x\t", "a\r\nb", "π", " %", "$"] {
        for v in ["", "light", "abc==", "a,b", "+%20", "\"a=b\"", "\"\"", "a;b", "a; Path=/", "a b",
                  "\"", "\"abc", "abc\"", "🔑", "\r\n", "a\\b", "\u{0}"] {
            push(n.as_bytes(), v.as_bytes());
        }
    }
    for len in [31,32,33,127,128,255,256,4095,4096,4097,65536] {
        push(&vec![b'n'; len], b"abc");
        push(b"a", &vec![b'='; len]);
        push(b"a", &[vec![b'b'; len], vec![b';']].concat());
    }
    for s in [b"".as_slice(), b"x", b"no-pair", b"a; b", b"\x00\xff", b" whitespace "] {
        rows.insert((vec![], vec![], s.to_vec()));
    }

    let mut out = Vec::new();
    let mut counts = [0; 4];
    let mut writes = 0;
    for (n, v, input) in &rows {
        block(&mut out, n);
        block(&mut out, v);
        block(&mut out, input);
        out.push(token(n) as u8);
        out.push(value(v) as u8);
        if value(v) {
            let c = Cookie::new("x", from_utf8(v).unwrap());
            block(&mut out, c.value_trimmed().as_bytes());
        }
        if token(n) && value(v) {
            let c = Cookie::new(from_utf8(n).unwrap(), from_utf8(v).unwrap());
            block(&mut out, c.to_string().as_bytes());
            writes += 1;
        }
        // Observe the upstream parser even where the strict grammar rejects the input.
        let observed = from_utf8(input).map(Cookie::parse);
        if pair(input) {
            let c = observed.unwrap().unwrap();
            out.push(1);
            block(&mut out, c.name().as_bytes());
            block(&mut out, c.value().as_bytes());
            block(&mut out, c.value_trimmed().as_bytes());
            block(&mut out, c.to_string().as_bytes());
            counts[0] += 1;
        } else {
            out.push(0);
            counts[match observed { Ok(Ok(_)) => 1, Ok(Err(_)) => 2, Err(_) => 3 }] += 1;
        }
    }
    println!("{} rows, parse [accepted, loose only, both rejected, non UTF-8] {:?}, {} writes", rows.len(), counts, writes);
    std::fs::write(std::env::args_os().nth(1).unwrap(), out).unwrap();
}
