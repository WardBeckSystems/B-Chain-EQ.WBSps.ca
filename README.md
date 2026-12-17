# M419B B-Chain EQ

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M419B B-Chain EQ** | 31 FADERS FOR EACH CINEMA LOUDSPEAKER | [#cinema-2](https://xtm.wbsps.ca/#cinema-2) | new module | [wbs-bchain](https://github.com/WardBeckSystems/M419B-B-Chain-EQ.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The room's correction of a cinema's loudspeakers, for the Ward-Beck XTM and the Ward-Beck Audio Tap: 31
third-octave faders (20 Hz … 20 kHz, ±12 dB) on each output of the
[M419 Cinema Processor](https://github.com/WardBeckSystems/M419-Cinema-Processor.WBSps.ca), set with its pink noise and
an analyser, as a cinema's B-chain is.

Made its own module on 2026-12-13 (2026|59): the B-chain had been two units of the M419, its faders too small to use
without the magnifier. It stands in the XTM's MONITORING ▸ CINEMA bucket, the bucket after the M419: one M419B for each
group of outputs of a 7.2.4 room.

| M419B | Outputs |
|-------|---------|
| FRONT | L R C LFE1 LFE2 |
| SURROUND | Lss Rss Lrs Rrs |
| HEIGHTS | Ltf Rtf Ltr Rtr |

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M419B B-Chain EQ" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: CINEMA in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M419B for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#cinema-2](https://xtm.wbsps.ca/#cinema-2). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the key of an output.
2. WATCH the screen name that output.
3. PUSH FLAT to set all 31 to 0.
4. SET the 31 faders to flatten the room.
5. LISTEN: the tone of that loudspeaker changes.
<!-- /made:use -->

Start on the M419 beside it: PINK NOISE on one loudspeaker, an analyser in the middle of the seats. Here, push the key of
the same output and set the faders until the analyser reads flat. Then the next output. The faders show one output at a
time; each output keeps its own 31.

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| Output keys | the group's outputs | the output the faders show (lit); dim: not in the room's FORMAT (its B-chain is kept) |
| Faders | 31 bands, −12 … +12 dB | the shown output's bells (third-octave wide) |
| FLAT | | the shown output's 31 faders to 0 dB |

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M419B | in | the MXL flow that you pick | 13 | – |
| M419B | out | `wbs-cinema-out` | 13 | – |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `cinema/surround` is `GetCinemaSurround` and `SetCinemaSurround`; by OSC, the address `/cinema/surround`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. The answers below are from a Tap with no settings, cut where "…" stands. Send a body with `curl -s localhost:8467/<route> -d '<body>'`. The plugin `cinema` of the Tap answers here; its code is not in this repo.

**`GET /api/cinema`**

```json
{
  "input": { "flow": "", "label": "", "channels": 0, "dbfs": -120 },
  "output": {
    "flow": "wbs-cinema-out",
    "channels": 13,
    "names": ["L", "R", "… 11 more"],
    "dbfs": [-120, -120, "… 11 more"],
    "played": [true, true, "… 11 more"]
  },
  "mode": "steered",
  "format": "5.1",
  "formats": ["5.1", "7.1", "… 3 more"],
  "surround_ms": 15,
  "noise": "off",
  "noise_db": -20,
  "eq": {
    "L": [0, 0, "… 29 more"],
    "R": [0, 0, "… 29 more"],
    "C": [0, 0, "… 29 more"],
    "LFE1": [0, 0, "… 29 more"],
    "LSS": [0, 0, "… 29 more"],
    "RSS": [0, 0, "… 29 more"],
    "LRS": [0, 0, "… 29 more"],
    "RRS": [0, 0, "… 29 more"],
    "…": "5 more keys"
  },
  "level_db": [0, 0, "… 11 more"],
  "delay_ms": [0, 0, "… 11 more"],
  "mute": [false, false, "… 11 more"],
  "steer": [0, 0, 0, 0],
  "bands": [20, 25, "… 29 more"],
  "…": "1 more key"
}
```

**`POST /api/cinema`**. The answer is the new state, as `GET` gives it.

```jsonc
{"flow":"wbs-flow-ref-tone"}
{"mode":"steered"}
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
<details>
<summary><code>cinema</code>: 42 kinds of parameter</summary>

| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `cinema/input` | M419 · INPUT | text | – | – | – | get, set |
| `cinema/mode` | M419 · MODE | enum | passive, steered, through | – | – | get, set |
| `cinema/surround` | M419 · SURROUND DELAY | number | 0 … 30 | ms | 0.5 | get, set |
| `cinema/format` | M419 · FORMAT | enum | 5.1, 7.1, 5.1.4, 7.1.4, 7.2.4 | – | – | get, set |
| `cinema/noise` | M419 · PINK NOISE | enum | off, L, R, C, LFE1, LSS, RSS, LRS … (15) | – | – | get, set |
| `cinema/noise_level` | M419 · NOISE LEVEL | number | −60 … 0 | dBFS | 0.5 | get, set |
| `cinema/l/level` | M419 L · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/l/delay` | M419 L · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/l/mute` | M419 L · MUTE | bool | true, false | – | – | get, set |
| `cinema/r/level` | M419 R · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/r/delay` | M419 R · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/r/mute` | M419 R · MUTE | bool | true, false | – | – | get, set |
| `cinema/c/level` | M419 C · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/c/delay` | M419 C · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/c/mute` | M419 C · MUTE | bool | true, false | – | – | get, set |
| `cinema/lfe<n>/level`, n = 1, 2 | M419 LFE1 · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/lfe<n>/delay`, n = 1, 2 | M419 LFE1 · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/lfe<n>/mute`, n = 1, 2 | M419 LFE1 · MUTE | bool | true, false | – | – | get, set |
| `cinema/lss/level` | M419 LSS · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/lss/delay` | M419 LSS · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/lss/mute` | M419 LSS · MUTE | bool | true, false | – | – | get, set |
| `cinema/rss/level` | M419 RSS · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/rss/delay` | M419 RSS · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/rss/mute` | M419 RSS · MUTE | bool | true, false | – | – | get, set |
| `cinema/lrs/level` | M419 LRS · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/lrs/delay` | M419 LRS · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/lrs/mute` | M419 LRS · MUTE | bool | true, false | – | – | get, set |
| `cinema/rrs/level` | M419 RRS · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/rrs/delay` | M419 RRS · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/rrs/mute` | M419 RRS · MUTE | bool | true, false | – | – | get, set |
| `cinema/ltf/level` | M419 LTF · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/ltf/delay` | M419 LTF · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/ltf/mute` | M419 LTF · MUTE | bool | true, false | – | – | get, set |
| `cinema/rtf/level` | M419 RTF · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/rtf/delay` | M419 RTF · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/rtf/mute` | M419 RTF · MUTE | bool | true, false | – | – | get, set |
| `cinema/ltr/level` | M419 LTR · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/ltr/delay` | M419 LTR · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/ltr/mute` | M419 LTR · MUTE | bool | true, false | – | – | get, set |
| `cinema/rtr/level` | M419 RTR · LEVEL | number | −40 … 12 | dB | 0.5 | get, set |
| `cinema/rtr/delay` | M419 RTR · DELAY | number | 0 … 50 | ms | 0.1 | get, set |
| `cinema/rtr/mute` | M419 RTR · MUTE | bool | true, false | – | – | get, set |

</details>

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-bchain`](https://github.com/WardBeckSystems/M419B-B-Chain-EQ.WBSps.ca/tree/main/rust/src)

| Public item | What it does |
|---|---|
| `const BANDS: usize = 31` | The bands. |
| `const EQ_DB: f64 = 12.0` | The gain range of a band, dB. |
| `struct BChain` | One output's B-chain: the gains and the bells they make. |
| `fn new(rate: u32) -> BChain` (`BChain`) | Makes a flat B-chain at `rate`. |
| `fn set(&mut self, gains: &[f64; BANDS], rate: u32)` (`BChain`) | Sets the 31 gains (dB, clamped to ±EQ_DB) and the rate, and designs the bells again (a flat band is no bell; a band above 0.45 × the rate is left out). |
| `fn gains(&self) -> &[f64; BANDS]` (`BChain`) | The gains now, dB. |
| `fn run(&mut self, x: f64) -> f64` (`BChain`) | Runs one sample through the bells. |
| `fn db(&self, hz: f64) -> f64` (`BChain`) | Gives the response at `hz`, dB. |

### Face

| Export | File | What it is |
|---|---|---|
| `const BANDS` | [web/M419B.ts](web/M419B.ts) | The bands and their gain range. |
| `const CENTRES` | [web/M419B.ts](web/M419B.ts) | The 31 centres, Hz (rust: THIRD_OCTAVES). |
| `const GROUPS` | [web/M419B.ts](web/M419B.ts) | The three groups of a 7.2.4 room. |
| `const fader` | [web/M419B.ts](web/M419B.ts) | The fader of band `i` (0 … 30). |
| `m419bHtml(g, v, first)` | [web/M419B.ts](web/M419B.ts) | Gives the HTML of the M419B of group `g`: the module id is `M419B.<group>` (data-ir-mod of its faders and FLAT, data-bce-sel on its output keys). |

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-bce`, `data-bce-mod`, `data-bce-sel`, `data-rack-break`, `data-rack-units`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
The crate `wbs-bchain` is a member of the workspace of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap), where this repo is `modules/B-Chain-EQ.WBSps.ca`. It builds there, not alone. Another crate of the workspace uses it with:

```toml
[dependencies]
wbs-bchain = { path = "../../B-Chain-EQ.WBSps.ca/rust" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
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
```

Build and test:

```sh
git clone --recurse-submodules https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap && cd Ward-Beck-Audio-Tap
cargo test -p wbs-bchain
cargo run -p wbs-bchain --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a Tap plugin**: `wbs-bchain` plugs into the Audio Tap. Put it in the dependencies of `host/`; the host finds its `plug()`. Leave it out, and the Tap runs without it.
- **Its engine** is the plugin `cinema` of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap): use it through the routes above.
- **As a face**: the XTM mounts this repo as `B-Chain-EQ.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/cinema-view.ts`):

  ```ts
  import { GROUPS, m419bHtml, fader } from '../../B-Chain-EQ.WBSps.ca/web/M419B';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- **In a Rust program:** the crate `wbs-bchain` is one output's 31 bands, with no Tap and no thread. Make one `BChain` for
  each loudspeaker, `set` its gains, then `run` each sample. See [rust/examples/use_it.rs](rust/examples/use_it.rs).
- **In a page:** `m419bHtml` in [web/M419B.ts](web/M419B.ts) only draws. The page gives it the gains and handles the faders.
- It has no API and no flow of its own: the M419 runs it.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs B-Chain-EQ.WBSps.ca
```
<!-- /made:test -->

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
