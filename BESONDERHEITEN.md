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

## FM in der MOD-Leiste (Aufräum-Build, 29.12.)

**Was.** Jede Taste hat ihren eigenen Modulator, und das Instrument wird dafür je Taste einzeln gerechnet. Die Wellen sind bandbegrenzt.
**Folgen.** Ein Akkord mit FM kostet mehr CPU als vorher. Bei MONO, GLIDE und mit einem Arpeggiator bleibt es eine gemeinsame Spur. Alte FM-Songs klingen sauberer als früher
(ihr Anti-Alias 2x zählt jetzt als 4x). RATIO geht in beide Richtungen gleich weit: feste Werte alter Songs werden übersetzt, eine **aufgenommene Automation auf RATIO** kann daneben liegen.
**Release.** Die Taste loslassen beendet FM nicht mehr: der Ton bleibt, bis die Stimme ausgeklungen ist (langes RELEASE kostet deshalb länger CPU).
**Wo.** `crates/audio/src/fm_tone.rs`, `fm_lanes.rs`, `fm_carrier.rs`.

## Sampler: alte Songs klingen in CYCLES und GRAINS etwas anders

**Was.** Die Körner lesen nie über das Ende des Sounds, überlappen in Phase, und POSITION setzt den Kopf, statt zur Laufposition addiert zu werden. CYCLES gleitet bei jedem Wert.
**Folgen.** Sauberer und ohne Knacken, aber nicht bitgleich mit dem Build vom 29.12. davor. SPEED, GATE, ECHO und SIZE RND alter Songs wirken weiter, haben aber keinen Knob mehr.
**Slices nach Zahl.** `SENS` im `CSTM` über 1 heißt „so viele Treffer“ (`crates/audio/src/slicer.rs`, `sensitivity_for`). Nur der Sampler liest das; der alte Slicer nimmt dafür 1.
**Wo.** `crates/audio/src/sampler/`.

## Wavetable Osc: Liste der WARP-Modi

**Was.** `WARP_MODES` hat 33 Plätze, die Karte bietet nur zwölf an (`WARPS_OFFERED`). Die anderen gibt es nur für alte Songs; ein freier Platz ist „Off“.
**Warum.** Ein Song speichert den Modus als Anteil an der Liste. Neue Modi kommen deshalb immer **zwischen** die alten, nie ans Ende.
**STUTTER und SHUFFLE** schneiden die Welle und klingen hart; sie werden wie FOLD und ODD doppelt so fein gerechnet (etwas mehr CPU).

## Stille Racks ruhen

**Was.** Ein Rack, in dem nichts klingt und nichts mehr ausklingt, wird nicht gerechnet, bis wieder ein Ton oder Audio kommt (`process_or_rest`).
**Folgen.** Fehlt einmal der Anfang eines Tons oder ein sehr leiser Nachhall: zuerst hier suchen.

## CAPTURE: zwei Minuten nur für die ersten Spuren

Der Song und die ersten acht Spuren, die klingen, werden 2 Minuten behalten (je 23 MB, erst wenn etwas klingt), alle weiteren 30 Sekunden. Weiter vorn im Tape sind diese Spuren still.
**Wo.** `crates/audio/src/capture.rs`, `LONG` und `SHORT`.

## Verdecktes wird nicht gezeichnet

**Was.** Am Ende jedes Bildes fällt weg, was ganz unter einer geschlossenen Metallplatte liegt (`src/ui/covered.rs`).
**Folgen.** Fehlt irgendwo ein Stück der Oberfläche: zuerst hier suchen. Der Test `what_is_left_out` vergleicht die Bildschirme Pixel für Pixel mit und ohne.

## Der Ton schläft

**Was.** Der Audio-Ausgang wird angehalten, wenn nichts spielt: voreingestellt nur, wenn die App im Hintergrund ist (`settings.audio_sleep`, `app.rs` `rest_audio`). Berührung, Taste oder ein Ton weckt ihn.
**Folgen.** Ein Nachhall endet beim Verlassen der App. Fehlt nach dem Aufwachen der Anfang eines Tons: „Audio sleep“ auf „Never“ stellen und vergleichen.

## Der EQ einer Spur steht ganz am Ende

**Was.** Jede Spur hat ihren EQ fest hinter allen Modulen und vor dem Fader, auch der Master (`Rack::own_eq`). Im Rack ist er nicht zu sehen, nur im Mixer. Der erste Tipp legt ihn an.
**Folgen.** Auf dem Master sitzt er hinter einem Limiter: Hebt man damit an, kann es wieder über 0 dB gehen. Das Anlegen ist ein Schritt in UNDO. Bei CLASH bleibt die Spur unter AGAINST gespeichert wie ein Sidechain.

## Limiter One: AUTO hört, statt vorher zu rechnen

**Was.** AUTO misst beim Spielen die lauten Stellen und stellt LOUD selbst (`limiter_one.rs`, `Ear`). Was es gefunden hat, steht im Song (LOUD und ein unsichtbarer Wert HEARD), sobald die Karte beim Spielen zu sehen war.
**Folgen.** Ein Export fängt mit dem Gefundenen an. Lief der Song nie mit offener Karte, sucht AUTO im Export die ersten Sekunden. Der Ton kommt rund 5 ms später; diese Verzögerung gleicht die App (wie bei jedem Limiter bisher) zwischen den Spuren nicht aus.

## Analyzer: nur die sichtbare Seite rechnet

Gerechnet wird nur die Seite, die offen ist, und nur, solange sie jemand sieht (Karte oder schwebendes Fenster). Ausnahme ist die
Lautstärke: Sie läuft immer mit, damit LEVEL auch zeigt, was vorher war; das kostet fast nichts. Steht der Song und ist es 5 s still,
bleibt das Bild stehen und die App zeichnet nicht weiter.

- SHIFT, FLIP, MONO TO und HEAR MONO ändern den Klang der Spur. In Ruhestellung geht der Klang Bit für Bit unverändert durch.
  HEAR MONO wird nicht gespeichert.
- Die 3D-Ansicht gibt es nicht mehr (Besitzer, 2.1.). Alte Songs öffnen mit ihren Einstellungen: Aus PITCH und SETTINGS wird SPECTRUM,
  aus LOUDNESS wird LEVEL.
- Das schwebende Fenster gehört zur laufenden App, nicht zum Song: Nach einem Neustart ist es zu.
- Highest (zwischen den Samples) ist auf etwa 0,1 dB genau.

## COMP: mehrere Sounds in einem Clip

**Was.** Lane A ist der Clip selbst, B und C hängen an ihm (`slot.file.comp`, Datei `HDCm` und `HDLa`). Aus allen Lanes wird vorher **ein** Klang gerechnet (`crates/audio/src/comp.rs`); der Audio-Thread spielt nur diesen.
**Folgen.**
- Der Clip ist immer so lang wie A. Was kürzer ist, wird auf einen glatten Teil gestreckt und läuft mehrmals durch; was länger ist, wird gestaucht.
- LEVEL, PAN, SPEED und REV gehören zur Lane und sind im fertigen Klang. Hat der Clip dafür eine Hüllkurve, steht der Wert von A beim Anlegen auf Normal, sonst zählte er doppelt.
- FADE am Rand gilt für den ganzen Clip, nicht für eine Lane.
- Eine ältere App liest A und lässt B und C weg.
