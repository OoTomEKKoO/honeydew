# Flux – synth prototype (parked, design only)

Status: **parked by the owner (Day 15, 19.12.)**. Only a layout draft exists, no engine, params or panel.

## What it is
A three-oscillator morphing synth for portrait phones, inspired by the architecture of a commercial
virtual-analog synth (clean-room: own name, own labels, own look in the Graphite theme; nothing copied).

## Pictures
- `draft_flux_osc.png` – main page: one big oscillator editor (WARP, SHAPE, SKEW, INDEX, FM from the other two,
  LEVEL, TUNE, mode selector for future oscillator types), the other two oscillators as small cards on the right
  (tap = loads into the big area), dual morphing filter (series/parallel), drive, noise, ENV tabs, LFO, Genes strip.
- `draft_flux_genes.png` – Genes page: parent sound, lock groups (OSC/FILTER/MOD/ENV/FX), AMOUNT + SPREAD,
  MUTATE -> 4 children (LISTEN / KEEP), seeded and repeatable, generation history, BACK / APPLY.

## How to redraw
`cargo test --lib flux_synth_draft` (code: end of `src/ui/snapshot.rs`, helpers `flux_*`), output `target/preview/`.
Pure painter drawing, so the pictures show layout and colours, not real DSP (the wave is a rough stand-in).

## Open decisions (not answered by the owner)
- Genes: child grid (as drawn) vs. single mutate button vs. both. Assumption if resumed: grid.
- Pages still undrawn: MOD (matrix, 8 macros, XY pads), ENV, FX, landscape layout.
- Name: "Flux" is a working title only.

## Facts known about the inspiration (public marketing only)
3 flexible oscillators (warp/shape/skew, a phase-mod + waveshaping mode), 2 filters that morph instead of switching,
noise with colour, 2 envelopes, every knob a mod target, 8 macros, 2 XY pads, arpeggiator, MPE, "Genetics" patch
evolution (how it mutates is not documented). If resumed: look for the engine pieces already in `crates/audio`
(wavetable_osc, dual filter, mseg, sting `mutate`) before writing new DSP.
