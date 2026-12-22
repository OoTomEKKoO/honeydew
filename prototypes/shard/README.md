# Shard – buffer slicer with effect ramps (design only, nothing built)

Status: drafts, 22.12. **Not to be built until the owner says "so bauen".** Redraw: `node prototypes/shard/draw.js [filter]`.

## How it works
- A ring buffer keeps the last bars. A pattern (1, 2, 4 or 8 bars) is cut into slices; each slice says where it reads
  (READ), how fast and which way (SPEED, REVERSE), how often it repeats (REPEAT, ACCEL, DROP) and its own envelope
  (SLOPE, CURVE). A DRY slice lets the input through.
- **Effect lanes:** up to eight, freely filled and sorted (top to bottom is the signal path). Each slice has its own ramp
  FROM > TO with a CURVE on two values per effect (DRAW switches). RAMP: SLICE, STAIRS or REPEAT.
- **GEN:** seeded generator with locks (CUTS, TIME, SHAPE, FX), MUTATE, MORPH old > new, FILL BIAS, ANCHOR.
- **LIVE:** eight pattern slots as performance banks, quantised start, HOLD / LATCH, CHAIN, LOW KEEP for the bass.
- Two read heads crossfade at every jump; the buffer is allocated once, nothing on the audio thread. Slices follow the
  song's beat. At most the eight lanes' effects run; one without a ramp sleeps.

## The 30 effects (first value / second value is worked out per effect when built)
| Group | Effects |
|---|---|
| FILTER | FILTER, COMB, VOWEL, PHASER, FLANGER, TILT |
| DIRT | DRIVE, FOLD, CRUSH, RING, VINYL, ERODE |
| PITCH | PITCH, SHIFT, FORMANT, CHORD, STRINGS, CHORUS |
| TIME | DELAY, REVERB, FREEZE, GRAINS, SCRATCH, SMEAR |
| SPACE | PAN, WIDTH, GATE, TREMOLO, PUNCH, SQUASH |

## Pictures
`shard_1_cut`, `shard_2_funktion` (how a slice reads), `shard_3_fx`, `shard_4_effekte` (the picker), `shard_5_gen`,
`shard_6_live`, `shard_7_aufbau` (gestures, signal flow).

## Open
- Stages (CUT with the buffer first, then FX, then GEN and LIVE)? Is the S Pen input wanted (dropped on 30.11.)?
