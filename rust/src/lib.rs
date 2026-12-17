// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M419B B-Chain EQ: the room's correction of one loudspeaker output, 31 third-octave bells (20 Hz … 20 kHz,
//! ±12 dB each), as a cinema's B-chain is set with pink noise and an analyser.
//!
//! Why its own crate (user, 2026-12-13, with a picture of the M419's B-chain under the magnifier: the B-chain EQ its
//! own module, M419B, with faders big enough to use): the face and the DSP of the M419B live in one repo
//! (B-Chain-EQ.WBSps.ca); the M419 Cinema Processor (wbs-cinema) runs one [`BChain`] per output, the M419B's face sets
//! the gains through the M419's API (/api/cinema `eq`).
//!
//! Build with it: one output, 6 dB up at 1 kHz.
//!
//! ```
//! use wbs_bchain::{BChain, BANDS, THIRD_OCTAVES};
//!
//! let mut gains = [0.0; BANDS];
//! gains[THIRD_OCTAVES.iter().position(|hz| *hz == 1000.0).unwrap()] = 6.0;
//! let mut eq = BChain::new(48000);
//! eq.set(&gains, 48000);
//! let out: Vec<f64> = (0..480).map(|i| eq.run((i as f64 * 0.1309).sin() * 0.1)).collect();
//! assert_eq!(out.len(), 480);
//! assert!((eq.db(1000.0) - 6.0).abs() < 0.05);
//! ```

use wbs_filter_design::biquad::{self, Cascade, Coef};
use wbs_filter_design::rbj::{self, Shape};
pub use wbs_filter_design::THIRD_OCTAVES;

/// The bands. Why: third octaves, as the M402G's, 20 Hz … 20 kHz.
pub const BANDS: usize = 31;
/// The gain range of a band, dB. Why: a room correction, not a tone control.
pub const EQ_DB: f64 = 12.0;

/// One output's B-chain: the gains and the bells they make.
pub struct BChain {
    gains: [f64; BANDS],
    rate: f64,
    cas: Cascade,
}

impl BChain {
    /// Makes a flat B-chain at `rate`. Why: the M419 makes one per output.
    pub fn new(rate: u32) -> BChain {
        BChain { gains: [0.0; BANDS], rate: rate.max(8000) as f64, cas: Cascade::new(BANDS) }
    }

    /// Sets the 31 gains (dB, clamped to ±EQ_DB) and the rate, and designs the bells again (a flat band is no bell; a
    /// band above 0.45 × the rate is left out). The filter state is kept. Why: the API changes the gains while audio runs.
    pub fn set(&mut self, gains: &[f64; BANDS], rate: u32) {
        self.rate = rate.max(8000) as f64;
        for (g, v) in self.gains.iter_mut().zip(gains) {
            *g = v.clamp(-EQ_DB, EQ_DB);
        }
        let q = rbj::q_of_width(1.0 / 3.0);
        let fs = self.rate;
        let secs: Vec<Coef> = (0..BANDS)
            .filter(|&b| self.gains[b].abs() > 1e-6 && THIRD_OCTAVES[b] < fs * 0.45)
            .map(|b| rbj::section_matched(Shape::Bell, THIRD_OCTAVES[b], q, self.gains[b], fs))
            .collect();
        self.cas.set(&secs);
    }

    /// The gains now, dB. Why: the tests and the M419's status.
    pub fn gains(&self) -> &[f64; BANDS] {
        &self.gains
    }

    /// Runs one sample through the bells. Why: the M419's per-sample output loop.
    #[inline]
    pub fn run(&mut self, x: f64) -> f64 {
        self.cas.run(0, x)
    }

    /// Gives the response at `hz`, dB. Why: the face could draw it; the tests check it.
    pub fn db(&self, hz: f64) -> f64 {
        biquad::db(self.cas.coefs(), hz, self.rate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The index of a band's centre. Why: the tests name bands by frequency.
    fn band(hz: f64) -> usize {
        THIRD_OCTAVES.iter().position(|f| (*f - hz).abs() < 0.5).unwrap()
    }

    #[test]
    fn flat_passes_untouched() {
        let mut b = BChain::new(48000);
        for i in 0..100 {
            let x = (i as f64 * 0.37).sin();
            assert_eq!(b.run(x), x);
        }
        assert!(b.db(1000.0).abs() < 1e-12);
    }

    #[test]
    fn a_band_reads_its_gain_at_its_centre_and_little_two_octaves_away() {
        let mut g = [0.0; BANDS];
        g[band(1000.0)] = 6.0;
        let mut b = BChain::new(48000);
        b.set(&g, 48000);
        assert!((b.db(1000.0) - 6.0).abs() < 0.05, "{:.3}", b.db(1000.0));
        assert!(b.db(250.0).abs() < 0.3 && b.db(4000.0).abs() < 0.3);
        // a −12 dB cut at 63 Hz, and a sine there measured through the filter
        let mut g = [0.0; BANDS];
        g[band(63.0)] = -12.0;
        b.set(&g, 48000);
        let n = 48000;
        let (mut i_rms, mut o_rms) = (0.0, 0.0);
        for i in 0..n {
            let x = (std::f64::consts::TAU * 63.0 * i as f64 / 48000.0).sin();
            let y = b.run(x);
            if i > n / 2 {
                i_rms += x * x;
                o_rms += y * y;
            }
        }
        let db = 10.0 * (o_rms / i_rms).log10();
        assert!((db + 12.0).abs() < 0.3, "63 Hz cut {db:.2}");
    }

    #[test]
    fn gains_clamp_and_high_bands_drop_at_low_rates() {
        let mut b = BChain::new(48000);
        b.set(&[20.0; BANDS], 48000);
        assert!(b.gains().iter().all(|g| *g == EQ_DB));
        // at 32 kHz the 16 k and 20 k bands are above 0.45 × the rate: no bell, so no gain at 20 kHz beyond its neighbours'
        let mut g = [0.0; BANDS];
        g[BANDS - 1] = 12.0;
        b.set(&g, 32000);
        assert!(b.db(10000.0).abs() < 1e-9);
    }
}
