# M419B B-Chain EQ

The room's correction of a cinema's loudspeakers, for the Ward-Beck XTM and the Ward-Beck Audio Tap: 31
third-octave faders (20 Hz … 20 kHz, ±12 dB) on each output of the
[M419 Cinema Processor](https://github.com/WardBeckSystems/Cinema-Processor.WBSps.ca), set with its pink noise and
an analyser, as a cinema's B-chain is.

Made its own module on 2026-12-13 (2026|59): the B-chain had been two units of the M419, its faders too small to use
without the magnifier. It stands in the XTM's MONITORING ▸ CINEMA bucket, the bucket after the M419: one M419B for each
group of outputs of a 7.2.4 room.

| M419B | Outputs |
|-------|---------|
| FRONT | L R C LFE1 LFE2 |
| SURROUND | Lss Rss Lrs Rrs |
| HEIGHTS | Ltf Rtf Ltr Rtr |

## How to use

Start on the M419 beside it: PINK NOISE on one loudspeaker, an analyser in the middle of the seats. Here, push the key of
the same output and set the faders until the analyser reads flat. Then the next output. The faders show one output at a
time; each output keeps its own 31.

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| Output keys | the group's outputs | the output the faders show (lit); dim: not in the room's FORMAT (its B-chain is kept) |
| Faders | 31 bands, −12 … +12 dB | the shown output's bells (third-octave wide) |
| FLAT | | the shown output's 31 faders to 0 dB |

## Reuse it

- **In a Rust program:** the crate `wbs-bchain` is one output's 31 bands, with no Tap and no thread. Make one `BChain` for
  each loudspeaker, `set` its gains, then `run` each sample. See [rust/examples/use_it.rs](rust/examples/use_it.rs).
- **In a page:** `m419bHtml` in [web/M419B.ts](web/M419B.ts) only draws. The page gives it the gains and handles the faders.
- It has no API and no flow of its own: the M419 runs it.

## How it works

`rust/src/lib.rs`, crate `wbs-bchain`: one `BChain` per output, 31 bells (Ward-Beck-Plugin-Core's filter-design,
matched bells a third of an octave wide); a flat band is no bell, a band above 0.45 × the rate is left out. The M419
(`wbs-cinema`) runs thirteen of them after its decoder and before each output's DELAY, LEVEL and MUTE; the gains come
in `POST /api/cinema {"eq": {"<output>": [31 dB] or {"<band 1-31>": dB}}}` and `{"flat": "<output>"}`.

## Layout

- `rust/`: the crate `wbs-bchain` and its example (in the Audio Tap's workspace, where this repo is `modules/B-Chain-EQ.WBSps.ca`).
- `web/`: the face (M419B.ts, M419B.css), drawn by the XTM's CINEMA bucket (src/views/cinema-view.ts).
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
