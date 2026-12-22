// Copyright 2026 The cookie-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

fn main() {
    times::all();
}

fn parse(data: &str) -> (usize, usize) {
    let c = cookie::Cookie::parse(data).unwrap();
    (c.name().len(), c.value().len())
}
