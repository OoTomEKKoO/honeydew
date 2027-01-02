# FORK_STATUS.md – Stand und Auftrag (2.1.)

Kurz halten: nur, was jetzt gilt. Ist ein Auftrag erledigt und vom Besitzer bestätigt, wandert er ins `FORK_ARCHIV.md` (dort gilt: nur im Notfall lesen).

## 0. Auftrag: der nächste Build (Übergabe vom 2.1.)

**Wer das liest, baut ihn.** Der Besitzer hat die Übergabe so bestellt: „Alles Wichtige für den neuen Build zusammenfassen und dann Übergabe an eine neue Sitzung, die führt den Build dann aus.“ Ablauf wie in `CLAUDE.md`: durchziehen, kleine Commits, Zwischenstände mit `[skip ci]` sichern, alles in **eine** APK, danach Push-Nachricht, Link, Umfrage-Seite.

**Ausgangspunkt:** Zweig `claude/exciting-johnson-fcsrtx`. Letzte APK: 2.1., Lauf 53259822570 auf `7551397`. ★ Klang-Referenz bleibt `2bc7d7e` (`STAENDE.md`). Alle Hörseiten und Umfragen sind beantwortet, nichts ist mehr offen.

**Entschieden im Fragen-Panel (2.1.):**
- **Aufteilung:** „Reparaturen noch hier … neue Funktionen sauber in neuer Sitzung mit ausführlicher Übergabe.“ Also A und B baut die Sitzung vom 2.1., **C und D (FLIP, COMP) baut die neue Sitzung**. Dafür fehlt noch der genaue Ablauf „Slice antippen, Zoom auf den Slice usw.“: sauber ausarbeiten und hier beschreiben.
- **EQ-Zoom:** nur auf dem Lineal der Frequenzen: hoch/runter zoomt, seitlich verschiebt, Doppeltipp stellt zurück. Im Bild selbst zoomt nichts mehr.
- **OTT:** C Voll ab Werk, B Dicht als Preset für den ganzen Beat.
- **STAIRS:** eine Stufe je Rasterschritt, passt sich der Länge an.

### A. Fehler und Nachbesserungen

- [x] **Analyzer fällt aus, LEVEL zeigt nichts** (nach der APK behoben, noch nicht am Handy geprüft). Ursache: Die Seite war nur eine Bildschirm-Einstellung; drehte man einen Knob, sprang die Engine auf die Seite zurück, mit der sie gebaut wurde, und das Fenster blieb leer. Jetzt wie ein Parameter (`SongAudioEngine::set_setting`). RESET wurde außerdem bei jeder Änderung am Song wiederholt (`AudioLink::resend_settings`). Test mit echter Engine: `the_analyzer_goes_on_while_a_finger_turns_its_knobs`.
- [x] **SPECTRUM, drei Bänder stehen in Stille** (behoben, kein eigener Test): TILT hob auch Stille an.
- [ ] **SPECTRUM:** „Bei 10K springt das letzte Band“, die Skala endet bei 10K (als Standard ok). Nur echte Werte zeigen, unsauberes oberstes Band beheben.
- [ ] **PHASE:** Bei AGAINST sitzt der Klang ganz am Bildanfang, der Anfang ist kaum zu sehen, die Phase lässt sich erst am Ende beurteilen → etwas Vorlauf zeigen. Er fragt, ob Welle und Größenverhältnisse wirklich stimmen: mit Messung im Test belegen und ihm kurz erklären. BEST testet er noch.
- [ ] **SCOPE:** „Zoom hat manchmal Probleme“. Kann derselbe Fehler gewesen sein; ZOOM im Test bei laufendem Ton prüfen.
- [ ] **☰-Menü im Analyzer:** schiebt man es nach unten, liegt es über Transportleiste und Tastatur.
- [ ] **DECAY und SKEW, zum zweiten Mal gemeldet:** Linie muss von Punkt zu Punkt sauber laufen, gleichmäßig gezeichnet, nicht plötzlich senkrecht abbrechen. Gesehen in Wavetable Osc und FM, dazu bei schiefen Kurven der Modulatoren.
  Ursache (gelesen): `over_time` in `src/ui/mod_window.rs` zeichnet `1 - fall(exp(-4.6 t), bend)`; am Ende bleibt 0,01, `fall` macht daraus bei voller Krümmung 0,32, dann springt die Linie auf 0. Die MOD-Leiste (`bent_stage`, `src/song/mods.rs`) ist genormt, aber steil: Zahl und Verteilung der Zeichenpunkte prüfen. Bild und Klang müssen zusammen stimmen; der Klang ändert sich nur nach einer Hörprobe. Test: kein Sprung bis zum Punkt.
- [ ] **STAIRS** in der MOD-Leiste: „macht keinen Sinn“, immer 4 Stufen, passt sich der Länge nicht an, liegt nach einer Längenänderung nicht mehr im Raster → Stufen folgen Länge und Raster.
- [ ] **Sting, GATE und DECAY:** prüfen und mit Test belegen, dass kurzes GATE mit langem DECAY richtig zusammenspielt, auch mit Akzent.
- [ ] **EQ One, Zoom mit zwei Fingern:** „riskant“, verstellt leicht den EQ → einfachere, ungefährliche Lösung.
- [ ] **OTT, Knobs:** immer noch zu klein (zweite Meldung) → genau die Standardgröße der anderen Module.
- [ ] **Haptik:** alle Buttons vibrieren jetzt zu lang, „es brummt“. Stark und anders als der Knob-Klick, aber kurz (`chosenHaptic` in `HoneydewActivity.java`).
- [ ] **Drum-Browser:** Das Rack dahinter lässt sich schlecht hochziehen, wenn es tief steht und noch zu sehen ist; der Griff reagiert nicht sauber.
- [ ] **Eigene Sounds im Drum-Editor:** Ein Kick bekommt beim Hinzufügen einen anderen Namen und eine andere Farbe (blau, im Browser rot) → Name und Farbe wie im Browser.
- [ ] **Limiter, Presets** „klingen zu ähnlich“: deutlicher unterscheiden.

### B. Klang, der schon gewählt ist (Hörseite 8, 2.1.)

Werte und Entwürfe: `tools/fork/klang/cards13.json`.
- [ ] **OTT:** Drums, Lead und Fläche „C Voll“, ganzer Beat „B Dicht“. FAT: auf Drums „Neu 100 %“, auf dem Beat kaum ein Unterschied.
  Formeln: B = FAT-Antrieb 4x, Anheben 0,92 statt 0,76, 18 statt 60 ms, RELEASE halb, bis −90 dB, Linie +5 dB, Höhen +1, Endstufe 2,5x. C = FAT 10x, sonst wie B, Höhen +4, Endstufe 3x. (A Fett = FAT 9x, Endstufe 2x.)
- [ ] **EQ One, DYNAMIC:** „Mittel“, Steigen/Fallen/Pegel 4/90/6 ms statt 8/140/10.

### C. FLIP

- [ ] **ORIGINAL immer da und zurückholbar** („non-destruktiv“, wichtig). Heute nur versteckt über einen zweiten Tipp, und Änderungen von Hand überschreiben es (`follow` in `src/ui/audio_editor/flip.rs`, `Flips::base`). Lösung, vom Besitzer gesehen: ein eigenes festes Feld ORIGINAL vor den vier Feldern.
- [ ] **Einen einzelnen Slice neu flippen**, wenn nur er nicht passt. Bearbeitet man einen Slice, kommt er in den Fokus: von selbst passend gezoomt, nur dieser Slice ändert sich, einfacher Ablauf. Auch für COMP mitdenken.

### D. COMP im Audio-Editor (Entwurf abgenommen: „Passt so. Muss ich dann erstmal testen.“)

Für Frage-und-Antwort-Sequenzen. Bilder: Test `src/app/tests/comp_draft.rs` zeichnet `target/preview/draft_comp_{ask,flip,two,three}.png`. **Zuerst ansehen**, genau so bauen.
- **Zweites Sample in den Editor ziehen:** Blatt von unten mit vier Bildern: COMP (eigene Lane), MIX (sauber zu einem Audio verschmolzen), ADD TO END, REPLACE.
- **Lanes A/B/C** (höchstens 3) teilen sich die Höhe, jede mit eigener Farbe und Taste links. CLIP, WARP, SLICE und FLIP gelten für die gewählte Lane.
- **Seite COMP:** CUT und FADE fallen weg, die Lanes werden höher. Wischen holt den Teil in diese Lane. Raster ist das oben links. Die Zeile PLAYS zeigt das Ergebnis; es kommt immer nur eine Audiospur heraus.
- **Muster:** TRADE, ANSWER (B, wo A Pause macht), 3 + 1, FILL END, HALVES. Dazu DICE, vier Felder und KEEP wie bei FLIP; Felder lassen sich auf die Timeline und in den Sampler ziehen.
- B wird beim Reinziehen an Tempo und Länge von A angepasst; die Nähte blenden kurz und ohne Klick.
- Die übrigen Reiter bleiben auf der COMP-Seite antippbar, ein Tipp führt dorthin zurück.
- Neues Speicherformat mit Test für alte Dateien, Undo in einem Schritt, kein Allozieren im Audio-Thread.
- Der Entwurfs-Test `comp_draft.rs` kommt weg, sobald echte Tests da sind.

### E. Nicht in diesem Build

- **Limiter, Klang und Bild:** Er hört den alten Limiter (Legacy) lieber. Sein Bild: Legacy-Aufbau gut, der Visualizer nimmt die ganze Höhe und sitzt in der Mitte, denn senkrechte Auflösung zählt mehr als waagerechte. Erst Hörseite „Legacy gegen Limiter One“ und PNG, dann bauen.
- **Automations-Build (danach dran):** Sehr viele neue Knobs und Buttons sind nicht automatisierbar. Alles durchgehen und als Ziele führen, auch sinnvolle Buttons der Module und des Gehäuses; erst Liste zeigen. Automation in der Timeline übersichtlicher (erst PNG).
- **Leistung:** Er baut ein Projekt mit 16 Spuren zum Test und meldet sich. Bisher 40 % bei 5 normalen Spuren mit 3 bis 5 Modulen.

### Passt (Umfrage 2.1., 25 von 26 beantwortet)

Pin-Fenster, Knobs des Limiters, FLIP-Effekte, FLIP speichern und ziehen, Browser-Filter, Stufen greifen (bis auf STAIRS), GATE auf SOUND, Export-Menü. Der im Freitext angekündigte Screenshot kam nicht an.

## 1. Für später (nicht bauen, erst abstimmen)

- **Hörproben zuerst:** Limiter (siehe E), DROPS („Rest des Sounds überlagert den Klang des Drops“), Würfel im Wavetable Osc (mehr Überraschungen, hinten in der Tabelle „Müll“), Room One: kleiner Raum und kräftigerer Hall, Drums, Einzelstücke (gezupfte Saite, Sub, Flanger, AIR).
- Presets für alle Plugins (Hörseite, Behalten/Weg), **Drum Synth** in Richtung Baby Audio Tekno, aber besser bedienbar, Convolution Reverb, Filter aus Sample oder Wavetable.
- **Gruppen:** Solo auf einer Gruppe schaltet alle Tracks darin mit solo.
- **Freeze:** Änderungen sperren, bis er auftaut, mit Option in den Settings.
- **Zwei Modulatoren auf einem Knob:** Farbe des zuletzt berührten.
- **Knackser bei größerem Puffer** (müsste umgekehrt sein): Ursache suchen.
- Sampler: Slice-Doppeltipp und Löschen gingen am 30.12. nicht; ob das noch so ist, im Test nachstellen. Spur mit Sampler zeigt zuerst das Rack (abstimmen). Reverb 2 zurück in die Liste (Wunsch vom 30.12.).
- CAPTURE: mehr als vier Fächer, mehrere zusammen herausziehen (freie Idee vom 1.1.).

**Nicht wieder vorschlagen:** PRINT, LINE, GRAB, Sting-Karte in der MOD-Leiste, Multieffekt mit gemalter Stärke (er meldet sich), zweiter Klang je Akzent, LOOP, Saiten und Metall in Sting, PUNCH in Distortion One, 3D im Analyzer, RING, ENHANCE, Lemon Limiter, Vocoder. **FM klingt, wie es klingt: nichts ändern.**

**Umgang:** Der Besitzer achtet auf Zeit und Kontingent: vor großen Arbeiten Dauer nennen. „Der Sound ist heilig“: keine Einsparung auf Kosten des Klangs, aber auch nicht wieder 10 % Akku und warmes Handy. Keine neuen Namen für Standardfunktionen.

## 3. Danach: Fork aufräumen

Erledigt am 29.12.: alte Doku ins Archiv, überholte Entwurfsbilder (230 MB) gelöscht, tote Verweise in Kommentaren entfernt.

Noch zu tun, **jeweils erst mit dem Besitzer absprechen**, was weg kann:
- **Alte Ansichten – angehalten am 30.12., wartet auf „Zieh das Aufräumen durch“ (Besitzer, abends oder nachts).** Alles dafür liegt in `tools/fork/cleanup/README.md`: Schritte, Regeln, Werkzeuge, angefangener Teil als Patch. Vorher nichts daran machen. Fertig (`9f04f6a`, 5036 Unit-Tests grün): alle Tests im echten Aussehen; alte Menüs, Dialoge, Klaviatur und Drum-Mixer über dem Raster entfernt. Was übrig ist, erreicht man in der App nicht.
- **Vor der nächsten APK noch offen:** clippy, wasm, Audio, Integration; in `RELEASE_NOTES.md` die beim Umstellen behobenen Fehler: hohe Karte im Rack rastet auch am Fuß ein, FACTORY-Klänge ohne Ordner lassen sich vorhören, zugeklappte Tasten werden nicht mehr unsichtbar gezeichnet und gehaltene Akkorde enden, Strg+K öffnet und schließt die Tasten, Strg+F in SONGS.
- **Große Arbeiten ohne sichtbaren Nutzen** vorher mit Dauer und Kontingent anmelden und bei deutlich mehr Aufwand nachfragen (Besitzer, 30.12.).
  - Schon weg, weil es das nur in der alten Ansicht gab: `sample_row::the_row_replaces_the_keyboard_while_an_audio_clip_is_current`; DICE in `a_held_slice_moves…`.
  - Gehen erst **mit** dem alten Code (Drum-Mixer über dem Raster, den kein Tipp mehr öffnet, `deck::header_tap`): `the_drum_mixer_starts_folded_in…`, `the_expanded_column_is_15_u…`, `the_drum_mixer_column_is_15_u…`, `a_new_song_keeps_the_drum_mixer…`, `a_new_song_keeps_the_free_grids_drum_mixer…`, `a_folding_mixers_spacer…`.
- **Erledigt 30.12.:** Java-Teil der alten App-Updates samt Installationsrecht und `lemon-effects.yml` entfernt. `ios.yml` ruht (startet nur von Hand), `release.yml` bleibt für spätere Veröffentlichungen.
- **GitHub:** Pull Request Nr. 1 ist geschlossen (30.12.). Die Zweige `claude/rack-architektur-1796416907` und
  `claude/elegant-hopper-7ava93` sind vollständig in unserem enthalten; löschen kann sie nur der Besitzer am Handy.

**Bleibt absichtlich, auch wenn es ungenutzt aussieht:** GENERATE (`src/ui/piano_roll/ideas.rs`, `generate_page.rs`, kommt ganz zuletzt) · alter Slicer und FM Mod (alte Songs) · ZONES im Sampler (`zones.rs`, alte Songs) ·
`prototypes/flux` und `shard` (Ideen des Besitzers) · Reader für FL-Dateien.

## 4. Wichtige Stellen unserer Erweiterungen

| Was | Wo |
|---|---|
| Aussehen, Bauteile, Themes | `src/ui/widgets/gear.rs`, `pick.rs`, `src/theme/look.rs`, `src/ui/contrast.rs`, `src/ui/housing.rs` |
| Öffnungshöhen, Einrasten, Schließen | `src/ui/split.rs`, `src/ui/panel_resize.rs`, `src/ui/leaving.rs`, `src/panels/mod.rs` |
| Kopf- und Transportplatte | `src/ui/main_screen.rs`, `src/ui/main_screen/deck.rs` |
| Modulatoren | Daten `src/song/mods.rs`, Engine `src/audio_engine/mod_sources.rs`, Leiste `src/ui/mod_bar.rs`, Fenster `src/ui/mod_window.rs` |
| CAPTURE, ROUNDS, Menüs von unten | `src/ui/capture.rs`, `src/ui/rounds.rs`, `src/ui/sheet.rs` |
| Editoren (untere Blöcke) | `src/ui/piano_roll/deck.rs`, `src/ui/audio_editor/deck.rs`, `src/ui/step_seq/deck.rs` |
| Browser, Mixer | `src/ui/modules_browser/`, `src/ui/preset_picker.rs`, `src/ui/mixer/housed.rs` |

## 5. Fallen, in die wir schon getappt sind

- **Höhen auf ganze Pixel runden** (`panel_resize::collapsed`), und zwar überall mit derselben Funktion; sonst springt etwas um 1 px, oder der erste Tipp auf KEYS tut nichts.
- **Knob-Wert beim Drehen:** Klang und Bild müssen denselben Weg nehmen; eine neue Hüllkurvenstufe beginnt bei 0, sonst wird die Spitze nie erreicht.
- **Eingebaute Sounds sind keine Dateien:** Pfade über `project_files::built_in` auflösen.
- **Tests im alten Layout beweisen nichts** für die App: `roomy_menus = true` setzen.
- **Was im Testbild stimmt, kann am Handy fehlen**, wenn ein Zustand jeden Frame neu gebaut wird. Den Weg über `src/app/tests/` nachstellen, nicht nur das Bauteil.
- Clippy der CI (1.91.0) ist strenger als das lokale: genau diese Version nehmen.
