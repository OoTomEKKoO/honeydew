# FORK_STATUS.md – Stand, Entscheidungen und offene Punkte (Honeydew-Fork)

Übergabe zwischen Sitzungen. **Zuerst lesen, wenn eine neue Sitzung beginnt** (Abschnitt 0 genügt für den Start). `CLAUDE.md` hat die
Arbeitsregeln und die Architektur; diese Datei den Stand. Nach jedem Schritt hier nachtragen. Erledigtes und Überholtes liegt in
`FORK_ARCHIV.md` (nur bei Bedarf lesen). Stand: Tag 4, Synth-Feedback-Paket nach `748ffc6`.

## 0. Aktueller Stand (Tag 5/6, 2.12., Snake Stufe 2 getestet, Rücksprung-Punkt `90f9c5b`)

- **Paket 26 (Tag 6, 3.12., gebaut, wartet auf Test): MSEG-Modul (Id 1010) und eingeklappte Modul-Kategorien.** Neuer Plan des Besitzers (ersetzt den Link-Plan): **ein schlankes Modul, eine Seite, keine Popups, keine Tabs, genau ein Ziel**; drei LFOs/Hüllkurven = drei MSEG-Module hintereinander im Rack, jedes mit **eigener Farbe nach Rack-Reihenfolge** (violett, grün, orange, cyan; `panels::fx::mseg::accent`, Flag `MSEG_SLOT`). Das Link-System (`ModLink`, `HDMx`, Link-Popup aus Paket 25) wurde **zurückgebaut** (Commit `fa1ca9f`, kein Force-Push; Snake Stufe 2 aus Paket 24 bleibt). Gebaut:
  - **DSP** `crates/audio/src/mseg.rs`: Kurve aus bis zu 16 Punkten mit **kubischen Bezier-Segmenten** (vier Griff-Zahlen a, b, c, d je Segment, y als Funktion von x gelöst mit festen Newton-Schritten, keine Allokation); Mode **Loop (LFO) / One-Shot (Envelope)**; Trigger **Sync** (Phase = Song-Beat) und **Audio** (Transient über dem Threshold startet den Zyklus neu); Rate 4 Bars bis 1/32 plus Triolen; **Amount −100…+100 %, Polarity Unipolar/Bipolar** (Bipolar: Amount × (2y−1)). Die Kurve liegt in den **Modul-Params** (Punkte, Griffe), daher hört man jede Änderung sofort ohne Engine-Neuaufbau. Registrierung wie der Modulator (`lib.rs`, `analysis::mseg` liefert Wert und Phase fürs Panel).
  - **Panel** `src/panels/fx/mseg.rs` im EG-Layout des GM Synth: Kurve oben über die Breite, rechts schmale Dropdown-Spalte (Mode, Trigger, Rate, Grid), unten Knobs (Amount, Polarity, Threshold nur bei Audio). Bedienung: **Tippen auf leere Fläche setzt einen Punkt** (Raster-Snap in x), **Ziehen** bewegt Punkte (Enden bleiben bei x = 0 und 1), **Doppeltipp** löscht, der gewählte Punkt zeigt seine **Bezier-Griffe**; Leiste unter der Kurve: Shapes **Duck, Down, Up, Gate** und **DEST** (öffnet das Zielmenü des Racks wie beim Snake, **jedes Modul des Kanals**, zeigt den Zielnamen). Playhead und Punkt laufen mit dem Audio.
  - **Ring am Ziel-Regler** in der Farbe des MSEG, Länge = Amount (negativ nach unten), Punkt = Stand des Reglers (`ui::rack::rings`, `PanelState::rings`, `Control::modulation`). Single Source of Truth: Ziel in `file.modulations` (`HDMd`), Amount/Polarity nur im Modul; der Ring liest beides von dort.
  - **Modul-Auswahlfenster:** Kategorien starten **zugeklappt** mit kleinem Pfeil, ein Tipp klappt auf (`ModulesBrowser::fold_all`, `RowKind::Group`, `Entry::Section`); die Suche zeigt weiter alle Treffer.
  - **Noch offen (nächste Builds):** (1) **MIDI-Trigger** (Neustart bei Note-On; Audio-Module bekommen heute keine Noten, braucht Engine-Verdrahtung wie beim Snake-Trace; bis dahin läuft „MIDI“ wie Sync), (2) **Fullscreen-Editor** (Erweitern-Knopf, im Hochformat nur auf die Breite skaliert), (3) **Freehand-Zeichnen** (wie im Automation-Panel, zuletzt), (4) Ring genauer (Bipolar zeigt nur eine Seite, Bogen hängt am angezeigten statt am Basiswert), (5) Altsysteme angleichen. Der alte Modulator bleibt daneben.
  - **Umgebung:** Für `cargo` in der Cloud `apt-get update` und `libasound2-dev libxkbcommon-dev libwayland-dev libclang-dev` installieren, `rustup target add wasm32-unknown-unknown`.
- **ÜBERGABE für die nächste Sitzung (Besitzer, 2.12.): ein Punkt offen (Nr. 2), Nr. 1 ist erledigt.**
  1. **Erledigt (Besitzer, 2.12.): Die Modulationsanzeige an den Zielreglern funktioniert**, der Punkt ist abgehakt. Er ließ sich im Code nicht nachstellen; die Tests `a_snakes_target_on_the_gm_synth_card_follows_the_engine` und `every_effect_knob_in_view_follows_a_snakes_modulation` bleiben als Absicherung. Merke: Ein Regler am Anschlag kann nur in eine Richtung ausschlagen (die Modulation wird auf 0 bis 1 begrenzt).
  2. **Der zweite Punkt kommt vom Besitzer im Freitext zu Beginn der Sitzung** (er hat ihn noch nicht genannt).
  Danach offen bei Snake: Ziele 2 und 3 mit Tabs, Glättung zwischen Schritten, live gespielte Tasten durch Snake (laufen heute unverändert durch).
- **Paket 24 (Tag 5, getestet, Rücksprung-Punkt `90f9c5b`): Snake Stufe 2, Modulation durch die Custom-Seite (ein Ziel).** Feedback: Aufleuchten, Button-Zeile, Speed, ausgeblendete Schritte, Scale-Einrasten und Haptik passen; Ziel-Popup und Name funktionieren, nur die Anzeige an den Zielreglern (siehe Übergabe). Die 16 Custom-Werte steuern pro Schritt einen Parameter eines Moduls **hinter** Snake im Rack: Offset `(2v − 1) · M.Amount` (neuer Parameter `snake::MOD_AMOUNT`, ersetzt auf der Custom-Seite den Swing-Regler, heißt dort „M.Amount"). Technik: `SnakeStep::offset` im Trace → Slab (4 Werte) → `audio_engine/modulation.rs` (Snake ist eine Quelle wie der Modulator; `Modulation` im Kanal, `wired`/`runs` nehmen SNAKE). Ziel wählen: **langer Druck auf „Custom"** → Flag `SNAKE_TARGET` → `RackPanel::snake_menu` (erst Module hinter Snake, dann Parameter, wie das Lock-Menü; `Clear target`). Die Seite zeigt den Parameternamen statt „Custom", wenn er in den Container passt (`SNAKE_TARGET_TEXT`); der Kartenkopf nennt das Ziel wie beim Modulator; der Regler am Ziel bewegt sich mit. Dazu: Aufleuchten nur solange der Ton klingt (`SnakeFlash`), Button-Zeile über die ganze Breite (Random All links über den Seiten), Speed ohne „n", Schritte hinter Steps ausgeblendet (`snake::active_cells`), Notes-Regler rasten auf die Tonleiter (`snake::snap_value`), Haptik (Tippen, Buttons, Seitenwechsel, Notenwechsel). **Offen für später:** Ziele 2 und 3 mit Tabs, Glättung zwischen Schritten, Live-Tasten durch Snake.
- **Paket 23 (Tag 5, in Arbeit): Snake-Oberfläche nach dem Feedback.** Raster-Knöpfe sind jetzt die App-Bogen-Regler (`widgets::paint_arc_dial`, aus `paint_arc_knob` herausgelöst); der **spielende Schritt** wird im Raster markiert (`NoteEffectTrace::Snake`, `analysis::snake`, `snake::SnakeStep`: die Engine meldet wie beim Arpeggiator die Position nach dem Transport-Beat); Seiten-Liste als **dunkler Container** links, bündig mit dem Raster; flache Buttons ohne Rahmen in der obersten Zeile (Random, Reset, Random All, Reset All) plus Erweitern-Knopf; Dropdowns im kompakten App-Stil; Steps, Shift, Octave, Range, Gate, Swing in **einer** Reihe kleiner Regler; **zwei Größen**: kompakt (Standard, 20 U) und erweitert (26,5 U) über den neuen Parameter `LAYOUT` (`snake::LAYOUT`, `fx::snake::height`, `rack::card_height`). Snake-Songs ohne `LAYOUT` laden (fehlende Parameter bekommen Standardwerte). Nachbesserung nach dem ersten Test: Der spielende Schritt blieb unsichtbar, weil Snake im Engine-Meter-Verzeichnis fehlte (`audio_engine/mod.rs`, `traced`); ausgeschaltete Schritte sind ganz dunkel; Button-Schrift 10 pt; Dropdown-Reihen niedriger (kompakt 19,2 U, erweitert 25,6 U).
- **Paket 22 (Tag 5, in Arbeit, noch nicht bestätigt): Snake (Stufe 1).** Neuer Notiz-Effekt `honeydew_audio::snake::SNAKE` (Id **1009**; 1006 gehört dem De-esser) nach dem MDD Snake von Ableton: 6 Seiten × 16 Schritte (Notes, Gates, Velocities, Custom, Chance/Wahrscheinlichkeit, Ratchets) plus 16 Schritt-Schalter, Direction (forwards, backwards, pendulum, random), Speed, Steps, Shift, Shape (8 Pfade über das 4×4-Raster), Fundamental, Scale (12), Octave, Range, Gate Length, Swing. Verhalten (Besitzer): **eigener Sequencer, Noten absolut**; eine gehaltene Note startet die Folge auf dem Taktraster (erste Rasterlinie danach), mehrere gehaltene Tasten sind eine Folge. Wichtige Stellen: Kern `crates/audio/src/snake.rs`, Einbindung `note_effects.rs` (`is_note_effect` ersetzt alle `47..=51`-Prüfungen), Parameter `src/params/snake.rs`, Panel `src/panels/fx/snake.rs` (eigenes 4×4-Raster: Ziehen setzt den Wert, Tippen schaltet den Schritt aus/an, Random/Reset/Random All/Reset All), Menü `modules_browser.rs` (Gruppe NOTE EFFECT), Höhe `rack.rs` (27 U). **Grenzen:** live gespielte Tasten laufen unverändert durch (Snake wirkt nur beim Abspielen von Clips); die Custom-Seite speichert nur Werte (Stufe 2: Modulation auf Parameter nachfolgender Module); kein Live-Playhead im Raster.
- **Paket 20 (Tag 5, getestet, Rücksprung-Punkt `f9121f0` in `STAENDE.md`): Clip-Editor unten, P-Locks, Stift.** Feedback: Aufblitzen, Zoom und Pads sind sauber; die Treppe erschien nicht (zu wenig Platz in der Leiste), deshalb Paket 21: **langer Druck auf den Stift öffnet ein Popup mit „Stepped“** (Treppenknopf und `IconId::Stairs` entfernt; ein Punkt auf dem Stift zeigt Stepped; `PenTap::Stepped`, `MainScreen::pen_menu`); P-Lock-Bedienung bleibt wie sie ist (Besitzer: „so lassen“). Neues Thema der Sitzung. Gebaut:
  - **Clip-Editor statt Tastatur** (Setting `clipEditorBelow`): Knopf mit MIDI-Clip-Symbol (`IconId::MidiClip`) in der oberen Transportleiste, rechts neben den Keyboard-Settings (`TransportSlots::clip_editor`). Der Editor des aktuellen Clips wird in die Tastaturfläche (`regions.keyboard`) gezeichnet, die Playlist/das Rack behalten oben alles (`app.rs`: `wanted`/`below`/`closing`; `MainScreen::editor_below`/`below_wanted`). Eingeklapptes/verstecktes Panel schließt den Editor nicht (kein Aufblitzen, Zoom bleibt); keine Drum-Pads darüber (`drum_editor::after_chrome(.., editor_below)`). Der Knopf in der Einstellungsleiste ist wieder entfernt.
  - **Automation: Stift und Treppe** in der Transportleiste (`IconId::Pencil`, `IconId::Stairs`; `MainScreen::pen`, `PenTap`): der Stift steht neben dem Sample-Browser, solange ein Automation-Clip offen ist; im Zeichenmodus kommt die Treppe (Stufen) daneben. Die Chips auf dem Raster sind weg; der Editor startet immer im Punkte-Modus. Die Knöpfe erscheinen nur, wenn Platz bis REC ist.
  - **P-Locks B:** Das Lock-Menü hat zwei Ebenen (Module des Racks, dann Parameter; `locks::lockable_modules`, `Menu::LockParam`); auch Effekte lassen sich locken (`audio_engine/locks.rs` nimmt jedes Rack-Modul).
  - **P-Locks C:** Einfügen und Duplizieren tragen die Locks der Noten mit (`locks::locks_of`/`carry`, Lock-Zwischenablage); Clip-Teilen und -Kopieren behalten sie (Test in `region.rs`). Verschieben/Löschen ging schon über `reconcile`.
  - **Zurückgestellt (Besitzer):** gleichzeitiges Bedienen von Synth-Regler und Editor mit zwei Fingern (Multitouch).
- **Bestätigt (Besitzer):** `11a131c` (Paket 10, in `STAENDE.md`). Paket 11 (`7b5c907`): Loop-Griffe funktionieren wie gedacht; Rest siehe unten.
- **Neuester Build = Paket 12, vom Besitzer getestet und bestätigt** (Header gefällt; Eintrag in `STAENDE.md`) (Commit siehe `git log`, Branch `claude/honeydew-fork-setup-b6pc8o`). Korrekturen zu Paket 11:
  - **Pad-Schrittlängen komplett zurückgebaut** (Menü, Linie, Griff, Abdunklung, Pad-Linien, Engine `pad_clips`, Feld `pad_loops`): Der Griff ließ sich nicht ziehen, und der Drum-Sequencer ruckelte, besonders beim Hinzufügen von Steps (Besitzer: „sauber rückabwickeln"). Der Loop-Griff in der Playlist bleibt. Der Chunk `HDLp` bleibt (nur noch das Flag „Schleife von Hand gesetzt"); Songs aus den Builds 10/11 mit Pad-Längen laden, die Pad-Längen werden ignoriert.
  - **Track-Kopf:** Die bunte Zelle bleibt 2 U breit; aufgeklappt steht der **Name in einer Zeile oben in der Zelle**, das Symbol darunter (Name dunkel auf der Farbe des aktuellen Tracks, sonst in der Trackfarbe; gekürzt auf die 2 U). Die aufgeklappte Spalte ist wieder 8,25 U breit.
  - Ob das Ruckeln im Drum-Sequencer damit weg ist, muss der Besitzer testen. Wenn nicht, ist die Ursache woanders (nicht im Pad-Umbau); dann gezielt suchen (Profil, `step_seq::show`, Engine-Neuaufbau bei jedem Schritt).
- **Erledigt: Ruckeln im Drum-Sequencer** (Besitzer, 30.11.): Es lag **nicht an der App**, sondern an den Bluetooth-Kopfhörern des Besitzers (die Verzögerung kam im Original genauso). Es ist nichts zu ändern.
- **Pushen (Besitzer wünscht weniger GitHub-Mails):** nur einmal pro Build und erst nach `cargo fmt --check`, Clippy, Tests und wasm-Check; Android-only-Code (`cfg(target_os = "android")`, `src/android.rs`, Java) nach jeder Änderung an den Aufrufstellen gegenlesen (lokal nicht prüfbar). Reine Doku-Commits mit `[skip ci]`.
- **Sitzungen:** nach jedem fertigen Build (Test, APK, Feedback) eine neue Sitzung starten; die Übergabe steht in diesem Abschnitt 0. Das Kontextfenster war nach Paket 9 bis 12 in einer Sitzung zu 57 % voll.
- **Verschoben auf später (Besitzer):** **Snake** (MDD Snake, Notiz-Effekt, mit Modulation) gehört jetzt in die Kategorie **Neue Module** (`ROADMAP.md`, Kategorie 2), nicht mehr in die nächsten Builds. Entwurf: neuer Notiz-Effekt (Id aus Honeydews eigenem Bereich, die Bereichsprüfungen `47..=51` erweitern), Parametertabelle (4 Seiten × 16 Schritte plus Direction, Speed, Steps, Shift, Shape, Fundamental, Scale), Grundlage Arpeggiator (`crates/audio/src/note_effects.rs`, `src/panels/fx/arpeggiator.rs`), Oberfläche nach dem Bild des Besitzers; Stufe 2: „Custom" als Modulation auf Parameter nachfolgender Module (Zielwahl wie beim Modulator, `audio_engine/modulation.rs`).
- **Slicer-Umbau abgeschlossen (Besitzer, 1.12.: „alle Features passen"; Rücksprung-Punkt `de7327d` in `STAENDE.md`).** Was er kann (Pakete 13 bis 19): Marker von Hand, Raster und Notenwerte, Zoom mit Scrollbalken und FOCUS, ZERO-Einrasten, Slice-Einstellungen live ohne Stopp (Gain, Pan, Pitch/Fine, Attack/Decay als S-Kurve, Start als Marker, End, Mode, Reverse, NORM), Playheads, Anhören beim Antippen, Drag and Drop vom Browser und aus Audio-Clips bis in den Slicer (Track-Kopf, Rack-Button), neues Sample setzt Zoom und Werte auf Standard. Technik: `HDSl` (`src/audio_engine/slicer_data.rs`, Version 2), `SliceSettings` + `SliceField` (`crates/audio/src/slicer.rs`), Panel `src/panels/inst/slicer.rs`, `src/ui/file_drag.rs`, `src/app/file_drop.rs`. Kompakte Dropdowns sind in der ganzen App etwas heller (`COMPACT_LIFT`).
  - Die Umbenennung in „Nectar" wurde abgebrochen (es gibt schon eine App dieses Namens); alles bleibt Honeydew (zentral: `APP_NAME` in `src/lib.rs`; Android-`namespace` und Java-Paket müssen wegen der fest verdrahteten JNI-Namen `dev.daijro.honeydew` bleiben, nur `applicationId` ließe sich ändern).
- **Als Nächstes:** neue Sitzung mit einem neuen Thema (der Besitzer nennt es zu Beginn). Slicer-Erweiterungen (Griffe, Choke, Filter, Warp …), Sample-Browser-Umbau, Clips einfärben und Snake stehen **nicht** auf der Roadmap, sondern im Ideen-Parkplatz (`ROADMAP.md`, Kategorie 9).
- **Bekannt:** mp3 im Mehrfachimport klappt nicht; DEST Off bleibt ein Schalter.
- **Arbeitsregeln (CLAUDE.md):** Feedback zu jeder Änderung einzeln im Fragen-Panel (je vier Fragen, vier Antworten, Freitext); nach der Runde erst abstimmen, dann bauen; am Ende jedes Builds den Restplan als kurze Liste nennen; Kontext sparen (gezielt lesen, Testausgaben in Dateien).

## 1. Worum es geht

Der/die Besitzer:in (keine Programmierkenntnisse, arbeitet **nur auf dem Handy, Android, Hochformat**, spricht Deutsch)
entwickelt diesen Fork von Honeydew (Open-Source-DAW in Rust, Vorbild FL Studio Mobile, GPL-3.0) zur besten DAW für
Android („gibt dort keine vergleichbar gute"). Erster Arbeitsbereich: der **GM Synth**. Wünsche: modernes, touchfreundliches
Layout im Hochformat, grafische reaktive Vorschauen (Filter, Envelopes, LFO, Oszillatoren), frei mappbare Envelopes/LFOs mit
Modulationsanzeige am Knopf, Custom-Wellenformen (später Wavetable), ein Farbsystem im Stil von Bitwig/Massive X (eigene
Umsetzung, übertragbar auf andere Module, später ans Theme anpassbar). Der Grundstil der FL-Mobile-Optik soll nicht
zu weit verloren gehen.

## 2. Arbeitsweise (Kurzfassung, Details in CLAUDE.md)

- Branch: `claude/honeydew-fork-setup-b6pc8o` (nur dort pushen, nie `main`, keine PRs ohne Wunsch). Fork: `OoTomEKKoO/honeydew`
  (öffentlich; Original `daijro/honeydew`, Version 0.5.5, unverändert = Commit `ed8fb6c`).
- **Arbeitsablauf mit Builds:** Jeder Push auf `claude/**` startet CI und den Android-Debug-Build. Nach neuem Feedback den Plan einmal abstimmen,
  dann codieren, testen, pushen und bis zur APK durchziehen (Regel in CLAUDE.md). Doku-Commits mit `[skip ci]`.
- Erklärungen in einfachem Deutsch, für das Handy formuliert (GitHub im Browser, APK installieren). Claude sieht die App nicht:
  Screenshots und konkrete Beschreibungen des/der Besitzer:in sind die Grundlage für UI-Arbeit.
- Vor jedem Push lokal: `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
  (ALSA-Entwicklerpakete installieren: `apt-get install -y libasound2-dev libxkbcommon-dev libwayland-dev libclang-dev`).
- APK holen: Link zum Lauf (`gh api repos/OoTomEKKoO/honeydew/actions/runs`), Artifact `honeydew-android-debug` (ZIP mit APK),
  installiert sich als „Honeydew Debug" über die vorige (fester Debug-Schlüssel `android/debug.keystore`). Ein Build braucht
  etwa 8 Minuten.
- Vergleich mit dem Original: Actions → „Android debug APK" → Run workflow, Feld `ref` (gleiche App-ID und Signatur).
- **Fallstrick:** GitHub schaltet Workflows auf Forks von Zeit zu Zeit ab (Banner „Workflows on this fork have been disabled",
  `gh api … dispatches` antwortet „Actions has been disabled"): der/die Besitzer:in muss im Browser auf den grünen Knopf
  „I understand my workflows, go ahead and re-enable them" tippen (github.com/OoTomEKKoO/honeydew/actions). Danach Build mit
  `gh api -X POST repos/OoTomEKKoO/honeydew/actions/workflows/android-debug.yml/dispatches -f ref=claude/honeydew-fork-setup-b6pc8o`.
- Referenztabelle des GM-Synth-Panels (`REFERENCE` in `src/panels/inst/gm_synth.rs`) pinnt Rechtecke je Seite: nach
  Layoutänderungen Zeilen von Hand anpassen (Reihenfolge, Widget-Art, Ränder, Größenregeln, Tinte) und die Rechtecke mit
  `tools/harvest-gmsynth-reference.py` aus den Testmeldungen übernehmen (zweimal laufen lassen).

## 3. Wichtige Fundstellen (Kurzfassung des Archivs)

- **GM Synth** (`crates/audio/src/gmsynth.rs`, Panel `src/panels/inst/gm_synth.rs`): 77 Parameter (75/76 = POS A/B), Zusatzeinstellungen als
  feste Felder im `CSTM`-Blob (`src/panels/cstm.rs`, `grow()`, nur geschrieben wenn benutzt, alte Songs bleiben byte-gleich). Seiten:
  LEVEL, OSC, MOD, FILTER, EG, LFO, VOICES, FX (+ MATRIX). Zwei Tab-Leisten im Hochformat (nur pro Sitzung).
- **Mod-Matrix**: 4 Routen (Quelle LFO/EG, 19 Ziele, Betrag bipolar), `MOD_BASE` 66000; die LFO-/EG-Seiten haben zusätzlich eine feste Route
  (DEST+AMOUNT), sichtbar als Ring am Regler und Hinweis auf der MATRIX-Seite. Live-Werte im Analyse-Block: erst 96 Spektrum-Bänder
  (`live_bands`), dahinter die Zielwerte (`LIVE_TARGETS`).
- **Wavetables** (`crates/audio/src/wavetable.rs`, `wavetable_factory.rs`): 12 Werks-Tabellen + eigene per WAV-Import („Custom", Daten im Song als
  Chunk `HDWt`, Registry in `gmsynth.rs`), Position pro Stimme geglättet (kein Knistern). Oszillator-Menü mit Untermenüs (`SOURCE_GROUPS`).
- **P-Locks** (Piano Roll, Grafikstreifen „Lock"): `Lock{tick,key,target,value}` im Clip, Chunk `HDLk`, `src/ui/piano_roll/locks.rs`,
  Wiedergabe `src/audio_engine/locks.rs`. Locks folgen verschobenen/transponierten/quantisierten Noten (`locks::reconcile`) und fallen beim
  Löschen weg; **Kopieren/Einfügen/Duplizieren und Clip-Teilen tragen sie noch nicht mit.**
- **Design**: Theme „Graphite" (Nr. 9) mit den Theme-Schaltern `knobArc` (massiver Bogen-Regler, Wert nur in der Drag-Blase), `keyShadow`,
  `roomyMenus` (größere abgerundete Popup-Menüs, `ui/popup.rs`). Farbsystem je Seite (`theme::Accent`). Tabs: gewählter Tab in Seitenfarbe.
- **Automation-Editor** (`src/ui/automation/mod.rs`, ~4200 Zeilen): Punkte setzen/ziehen/auswählen; **Zeichenmodus** (Schalter oben rechts im
  Raster, Glatt/Steps, Logik `points::drawn` in `src/song/points.rs`).
- **Referenztabelle** des GM-Synth-Panels (`REFERENCE` in `gm_synth.rs`): nach Layoutänderungen von Hand anpassen und
  `tools/harvest-gmsynth-reference.py` zweimal laufen lassen.
- **Bekannte Fallen**: (1) Der Echtzeit-Thread darf nicht allozieren (`tests/rt_alloc.rs`). (2) Neue Instrument-Parameter ändern die Parameterzahl:
  Tests zu Legacy-Presets/Picks zählen mit (zuletzt 77). (3) Ein Push auf `claude/**` baut sofort; `[skip ci]` im Commit-Text verhindert das.
  (4) Tags lassen sich über den Proxy nicht anlegen, darum `STAENDE.md`. (5) Die GUI lässt sich in der Cloud nicht ansehen.
- **Klang-Befund**: Zwei Saw-Wellen/FM klingen „kaputt", im Original-Honeydew bit-genau genauso; FL Mobile klingt sauberer (siehe 4.G).

## 4. Plan
Der Plan steht jetzt in **`ROADMAP.md`** (Kategorien: UI, neue Module, Klang, Automation und P-Locks, Routing, Import, kleine Tweaks, Projekt, Ideen-Parkplatz). Der alte, ausführliche Plan mit Recherche steht unverändert in `FORK_ARCHIV.md` (Abschnitt „Alter Plan bis 30.11.").

## 5. Bekannte Einschränkungen

- Die Oszillator-FM-Anzeige ist ein **Schnappschuss** (im Klang sieht jeder A-Zyklus einen anderen Teil von B); PITCH B springt in
  Halbtonstufen (FINE B ist stetig). Starke FM (x16) zeigt stauchende Spitzen – das ist der echte Verlauf.
- Envelope-Anzeige: Zeitachse nur grob proportional; Filter-Envelope (Seite FILTER: ATTACK/DECAY/AMOUNT) hat noch keine Anzeige.
- Ein-/Zwei-Seiten-Wahl ist nicht gespeichert. Push-Benachrichtigungen kamen beim Besitzer nicht an (Einstellung dort).
- Windows/macOS/iOS/Web: Code kompiliert weiter (CI Linux: wasm-Check), wird aber nicht getestet.
