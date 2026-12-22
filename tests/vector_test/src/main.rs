// Copyright 2026 The cookie-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use cookie::*;

fn block<'a>(file: &'a [u8], pos: &mut usize) -> &'a [u8] {
    let i = *pos;
    let len = u32::from_le_bytes([file[i], file[i + 1], file[i + 2], file[i + 3]]) as usize;
    *pos += 4 + len;
    &file[i + 4..*pos]
}

fn main() {
    let file = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut pos = 0;
    let mut passed = 0;
    while pos < file.len() {
        let n = block(&file, &mut pos);
        let v = block(&file, &mut pos);
        let input = block(&file, &mut pos);
        let good_name = file[pos] == 1;
        let good_value = file[pos + 1] == 1;
        pos += 2;
        assert!(valid_name(n) == good_name);
        let payload = value_trimmed(v);
        assert!(payload.is_some() == good_value);
        if let Some(inner) = payload {
            assert!(inner == block(&file, &mut pos));
        }
        let output = serialize(n, v);
        assert!(output.is_some() == (good_name && good_value));
        if let Some(bytes) = output {
            assert!(bytes.as_slice() == block(&file, &mut pos));
            let (a, b) = parse(&bytes).unwrap();
            assert!(a == n && b == v);
        }
        let pair = parse(input);
        assert!(pair.is_some() == (file[pos] == 1));
        pos += 1;
        if let Some((name, value)) = pair {
            assert!(name == block(&file, &mut pos));
            assert!(value == block(&file, &mut pos));
            assert!(value_trimmed(value).unwrap() == block(&file, &mut pos));
            let bytes = serialize(name, value).unwrap();
            assert!(bytes.as_slice() == block(&file, &mut pos));
            assert!(bytes.as_slice() == input);
        }
        passed += 1;
    }
    assert!(passed == 197343);
    println!("vector_test: {} passed, 0 failed", passed);
}
