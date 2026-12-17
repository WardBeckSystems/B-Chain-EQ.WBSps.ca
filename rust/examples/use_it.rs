// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! One output, 6 dB up at 1 kHz. Run: `cargo run -p wbs-bchain --example use_it`.
use wbs_bchain::{BChain, BANDS, THIRD_OCTAVES};

fn main() {
    let mut gains = [0.0; BANDS];
    gains[THIRD_OCTAVES.iter().position(|hz| *hz == 1000.0).unwrap()] = 6.0;
    let mut eq = BChain::new(48000);
    eq.set(&gains, 48000);
    let out: Vec<f64> = (0..480).map(|i| eq.run((i as f64 * 0.1309).sin() * 0.1)).collect();
    assert_eq!(out.len(), 480);
    assert!((eq.db(1000.0) - 6.0).abs() < 0.05);
}
