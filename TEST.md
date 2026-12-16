# Test: M419B B-Chain EQ

## Automated

`cargo test -p wbs-bchain` in the Audio Tap (where this repo is `modules/B-Chain-EQ.WBSps.ca`). Known answers:

- **flat_passes_untouched**: a flat B-chain passes every sample exactly; 0 dB at 1 kHz.
- **a_band_reads_its_gain_at_its_centre_and_little_two_octaves_away**: +6 dB at 1 kHz reads +6 ± 0.05 dB there and
  within 0.3 dB of flat two octaves away; a −12 dB cut at 63 Hz measures −12 ± 0.3 dB on a 63 Hz sine.
- **gains_clamp_and_high_bands_drop_at_low_rates**: +20 dB is held to +12; at 32 kHz the 20 kHz band is left out.

The M419's tests (`cargo test -p wbs-cinema`) run the B-chain inside the processor (b_chain_noise_and_mute).

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs B-Chain-EQ.WBSps.ca
```

## By hand

Start the Audio Tap and open the XTM, MONITORING ▸ CINEMA, the second bucket.

1. Pick an output key: its screen shows it, the faders show its 31 bands.
2. PINK NOISE on that output (on the M419); with an analyser in the room, pull the bands to a flat response.
3. FLAT puts the shown output back to 0 dB.
