# Padlab – sampler + sequencer module (draft, working title)

Idea of the owner (Day 15): bring the Elektron-style workflow into the app as one module with its OWN step sequencer,
trig conditions and per-step parameter locks. Locks live inside the module (lesson of the removed global P-lock system:
two systems for the same thing confused; inside the module they cannot collide with song automation).

Pictures v2, hardware look (v1 flat draft was rejected by the owner) (`cargo test --lib padlab_draft`, code at the end of `src/ui/snapshot.rs`, output `target/preview/`):
- `draft_padlab_main.png`: sample window with start/loop/end handles, page tabs (TRIG SRC FLTR AMP LFO FX), eight
  knobs A-H (locked ones cyan with the base value as an orange tick), 16 tracks, held-step strip, 16 pads, LOCK row.
- `draft_padlab_trig.png`: trig sheet of the held step: 20 conditions, chance, micro timing, retrig, velocity, list of
  the step's locks (tap x removes one).

Not decided yet: engine reuse (DW sampler / drums), pattern chaining, FX page contents, MIDI tracks (the app has its own).
