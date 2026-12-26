# Flux – synth prototype (design only, nothing built)

Status: picked up again on 22.12. at the owner's wish (they know it as the "Continua" prototype); worked out into
eight pages. **Not to be built until the owner says "so bauen".** Clean-room: own name, labels and look, nothing copied.

## Pictures (redraw: `node prototypes/flux/draw.js [filter]`, shared parts in `prototypes/kit.js`)
| Picture | What it shows |
|---|---|
| `flux_1_osc.png` | Three oscillators, sub, noise. The wave is an XY field: SHAPE across, WARP up, two fingers SKEW |
| `flux_2_filter.png` | Two filters with a point each, MORPH low > band > high > notch, SERIES / PARALLEL / SPLIT |
| `flux_3_modulieren.png` | Modulation in three touches: tap a source, drag any field, tap again |
| `flux_4_mod.png` | The sources' editor and the list of what the source moves |
| `flux_5_play.png` | Eight macros, two XY pads with a recorded LOOP, voices, glide, arp, MPE |
| `flux_6_fx.png` | Four free effect slots (the same effects and colours as SHARD) |
| `flux_7_genes.png` | The gene map: parent in the middle, four children at the corners, every sound in between |
| `flux_8_aufbau.png` | Signal flow, what the app has already, the stages |

`draft_flux_*.png` are the first drafts (19.12.), replaced by these.

## How it works
- **Oscillator types:** ANALOG, PHASE, HARMONIC (64 partials), TABLE, STRING. SHAPE, WARP and SKEW exist in all.
- **Modulation:** ENV 1 (amp), ENV 2, LFO 1, LFO 2, MSEG, VEL, KEY, PRESS and the eight macros; every field is a target,
  up to 32 routes per sound, per voice where the source is.
- **GENES:** AMOUNT is the children's distance from the parent, SPREAD from each other; locks per section; seeded, so
  repeatable. The map only blends param values, so it costs nothing while playing. Choices that cannot be blended
  (oscillator type, effect) switch at the half way.
- **Engine pieces to reuse** (`crates/audio`): `wavetable_osc`, `dual_filter` / `filter_models`, `mseg`, `fm_mod`,
  `three_osc/arp`, Sting's `mutate`.

## Stages
1. OSC (ANALOG, TABLE), FILTER, two envelopes, two LFOs, modulation by dragging; measure voices on the phone.
2. Macros, XY pads, effect slots, arp. 3. GENES. 4. PHASE, HARMONIC, STRING, MSEG, MPE.

## Open
- Final name; which stage-1 parts matter most to the owner; landscape layout is not drawn.
- Voice count and CPU on the phone are unmeasured.
