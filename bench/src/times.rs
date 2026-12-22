// Copyright 2026 The cookie-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::hint::black_box;
use std::time::Instant;

fn measure(data: &str) {
    let mut best = u64::MAX;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..1000000 {
            black_box(crate::parse(black_box(data)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{} bytes, {} ns per 1000 reads", data.len(), best / 1000);
}

pub fn all() {
    measure("a=b");
    measure("theme=\"blue=2\"");
    measure("group=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef");
}
