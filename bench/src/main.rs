// Copyright 2026 The cookie-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

fn main() {
    times::all();
}

fn parse(data: &str) -> (usize, usize) {
    let (n, v) = cookie::parse(data.as_bytes()).unwrap();
    (n.len(), v.len())
}
