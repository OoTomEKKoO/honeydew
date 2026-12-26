# Groove – a groovebox home screen (design only, nothing built)

> **Abgelehnt vom Besitzer:** gute Ansätze, aber zu generisch, zu weit weg vom Rest („eine App in der App"), darf nicht wie
> ein Spielzeug wirken. Eine Szenen-Ansicht gefällt grundsätzlich. Nachfolger: `prototypes/session`.

Status: first proposal, 22.12., answering the owner's "groovebox immediacy is missing, I don't feel like using the app".
**Not to be built until the owner says "so bauen".** Redraw: `node prototypes/groove/draw.js [filter]`.

## The finding
The app has a timeline, editors and menus, but no place to play. A new song is an empty timeline with a `+`
(`heute_neuer_song.png`, rendered from the app). Depth is there; the way in is missing.

## The proposal
- One screen, GROOVE, beside today's timeline (SONG): eight parts, the picked part's sound as an XY field, its eight best
  values, and 16 big keys that never move. The loop keeps running.
- The 16 keys mean STEPS, KEYS (scale only), SCENES or PUNCH (effects while held).
- A scene is a section of the timeline (`Song::sections`), so there is no second song system beside it.
- No P-locks (the owner dropped them on 10.12.): knob moves with REC are automation, as today.
- Upright, lying and DeX use the same pieces, placed differently.
- FLUX and SHARD would come after it and find their place in it (a part's sound, PUNCH).

## Stages
1. The screen with parts, XY, eight values, STEPS and one starter kit. 2. KEYS and SCENES. 3. PUNCH. 4. Lying, DeX.

## Not checked yet
Whether the engine can jump to another section exactly at the bar's end; which eight values each module shows; whether
the built-in drums are enough for a good starter kit (the debug APK has no sound library).
