# Besonderheiten (bewusste Kompromisse, falls es mal Probleme gibt)

Hier stehen Stellen, an denen die App absichtlich anders arbeitet, als man erwarten würde. Wenn später etwas komisch
klingt oder sich komisch verhält, zuerst hier nachsehen. Pro Eintrag: Was ist es, warum, welche Folgen, wo im Code.

## FM Mod: Carrier, der kein Wavetable-Osc ist (Verzögerungs-FM)

**Was.** Unter dem FM Mod kann jedes Instrument stehen (MiniSynth, SuperSaw, 3x Osc, GM Synth, DW Sampler, Slicer,
SoundFont, Transistor Bass). Nur der Wavetable-Osc verbiegt seine eigene Lesephase (echte Phasenmodulation, pro Taste).
Alle anderen Instrumente sind eine „Black Box": sie liefern fertiges Audio, ihre Phase ist nicht erreichbar. Deshalb
wird ihr Ausgangssignal durch eine **modulierte Verzögerung** geschickt: `y(t) = x(t - d(t))`, `d` folgt dem Modulator.
Bei einem Sinus ist das exakt eine Phasenmodulation.

**Folgen (mögliche Ursachen bei Klangproblemen).**
- Ein **Akkord** wird als *ein* Signal verbogen, nicht Stimme für Stimme (Zwischenmodulation zwischen den Tönen).
- Die Verzögerung ist eine **Zeit**: hohe Töne bekommen mehr Phasenhub als tiefe. `Key Track` gleicht das teilweise aus.
- **Latenz**: Der Carrier kommt um die Mittel-Verzögerung später (bis ca. 1,6 ms × Amount × Multiplikator, maximal
  etwa 13 ms bei Amount 100 % und 8x). Sie gleitet in ca. 30 ms mit dem Amount: Wer den Amount-Regler schnell dreht,
  hört ein kurzes Tonhöhen-Schwanken (wie ein Vibrato).
- **Clamp**: Der Hub wird auf die Mittel-Verzögerung begrenzt (sehr starke Modulation wird gekappt).
- **Anti-Alias** (2x/4x): Das Signal wird per Halbband-Filter hochgerechnet, mit kubischer Interpolation gelesen und
  wieder heruntergerechnet. Beim Umschalten des Faktors wird die Verzögerungsleitung geleert (kurzer Aussetzer möglich).
- **Bypass-Unterschied**: Auch bei Amount 0 läuft das Signal noch kurz durch die Leitung (ca. 3 Samples Verzögerung),
  bis der Amount-Gleiter unten ist.

**Mono-Mix des Modulators.** Ist der Modulator kein Wavetable-Osc, oder steht ein Effekt zwischen Modulator und Mod,
hört der Carrier den Modulator als **gemischtes Mono-Signal** statt pro Taste. (Der Wavetable-Modulator ohne Effekt
bleibt pro Taste: eine Modulator-Stimme verbiegt die Carrier-Stimme derselben Taste.)

**Effekte zwischen Modulator und Mod.** Sie laufen nur auf dem Modulator-Signal (`FmLink::render_pre`, aufgerufen in
`process_rack`), nicht auf dem Mix. Das Modulator-Signal wird dafür vorab gerendert und vom Carrier einmal „abgeholt"
(`take_pre`). Fehlt ein Block (z. B. Carrier ausgeschaltet), rendert der Carrier den Modulator wie sonst selbst.

**Echtzeit.** Alles ist im Konstruktor angelegt, keine Speicheranforderungen im Audio-Thread (Test
`the_fm_carrier_and_the_block_rendered_ahead_allocate_nothing`). Die Modulator-Mutex wird nur vom Audio-Thread im Betrieb
genommen.

**Wo im Code.**
- `crates/audio/src/fm_carrier.rs` (Carrier mit Verzögerungsleitung, Halbband-Oversampling, Amount-Hüllkurve)
- `crates/audio/src/fm_mod.rs` (`FmLink`, `Modulator::Wave/Other`, `render_pre`, `take_pre`, `FmPre`)
- `crates/audio/src/wavetable_osc.rs` (der „echte" Carrier; nimmt den Vorab-Block ebenfalls)
- `src/audio_engine/generators.rs` (`fm_chains`: baut Modulator, Mod und Carrier zusammen)
- `src/audio_engine/mod.rs` (`process_rack`, Bereich der Effekte zwischen Modulator und Mod)
- Tests: `crates/audio/tests/wavetable_osc.rs`, `src/audio_engine/generators.rs`, `src/audio_engine/mod.rs`

**Wenn es Probleme gibt, zuerst prüfen.** (1) Klickt es beim Amount-Drehen? → Glättung der Mittel-Verzögerung
(`CENTRE_GLIDE_SECONDS`). (2) Klingt ein Akkord matschig? → Mono-Mix-Verhalten, evtl. pro Taste eine Instanz nachrüsten
(mehr CPU). (3) Aliasing? → Anti-Alias auf 4x. (4) Zu viel/zu wenig FM bei hohen/tiefen Tönen? → `SWING_SECONDS` und
Key Track.
