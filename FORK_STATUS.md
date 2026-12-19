# FORK_STATUS.md – Stand, Entscheidungen und offene Punkte (Honeydew-Fork)

Übergabe zwischen Sitzungen. **Zuerst lesen, wenn eine neue Sitzung beginnt** (Abschnitt 0 genügt für den Start). `CLAUDE.md` hat die
Arbeitsregeln und die Architektur; diese Datei den Stand. Nach jedem Schritt hier nachtragen. Erledigtes und Überholtes liegt in
`FORK_ARCHIV.md` (nur bei Bedarf lesen). Stand: 12.12. (Tag 10), Rücksprung `5df93f9`.

## 0a. ÜBERGABE Sting (Tag 15, 19.12., Rücksprung `ae807c6`, APK-Lauf 50460018888)

**Sting ist abgeschlossen** (Besitzer: „Passt Übergabe“). Branch `claude/rack-architektur-1796416907`. Stand: FX-Seite mit 4 Plätzen für 4 Kategorien (Drive, Resonator, Shift, Space; Stapeln erlaubt, zweiter Satz Knobs `FX_B0`), eigener FX-LFO (17 Ziele, `FX_TARGETS`, Tiefen über `s::lfo2_amt(k)`), SOUND-LFO mit WAVE als 12. Ziel (`s::lfo_amt(k)`, Zusatz-Tiefen in `LFO_AMT_X0`). Drive-LP/HP als Knobs, HP über `Part::inverted()` (0 % rechts). Eingeklappt (EXPAND aus) sind SOUND und FX `SEQ_HEIGHT` hoch mit Makro-Knobs. Raten-Wechsel-Fehler behoben (`last_rate`, Test `a_new_step_rate_keeps_the_sequence_playing`). LFO-Ring weiß, bei UNI mit echter Spanne.
**Offen/Reste:** (1) Der Kreativ-Code in `crates/audio/src/sting_fx.rs` (und `CR_*`-Params in `sting.rs`) ist ungenutzt und kann gelöscht werden (Param-Plätze dann reserviert lassen oder Format bewusst ändern). (2) Zweites Feedback-Panel (eingeklappte Seiten, WAVE-Zeile, FX ausgeklappt) blieb unbeantwortet. (3) Zurückgestellte Ideen in `ROADMAP.md` (Crossfader/Morph, Pattern-Sounds, Granular-Oszillator). (4) **Nächstes Thema:** Track-Gruppen wie Logic Pro, aufgeräumtes Long-Press-Track-Menü, „Unhide all“ (Entwürfe und Details in `ROADMAP.md`, Abschnitt „Sting FX-Umbau“). (5) Ordner `.claude/` (8,5 GB, alter Hilfsagent-Worktree) nur lokal per `.git/info/exclude` versteckt; Löschen braucht die ausdrückliche Erlaubnis des Besitzers. (6) Alte Branches (z. B. `ccr-44e385ad-0sw9qz`) aufräumen.
Vor dem Start: Besitzer nach dem nächsten Thema fragen, nichts bauen, bis er „Bauen“ sagt.

## 0. Aktueller Stand (Tag 10, 12.12., Rücksprung-Punkt `5df93f9`) und ÜBERGABE

**Zuerst lesen: Dieser Abschnitt reicht für den Start.** Alle früheren Paket-Berichte (26 bis 36) liegen im Archiv (`FORK_ARCHIV.md`, letzter Abschnitt).

**Zuletzt gebaut und vom Besitzer getestet (12.12.):** Branch `claude/rack-architektur-1796416907`, Commit `5df93f9` (APK-Lauf 48944727980, CI grün). Inhalt der letzten Builds:
- **Automation:** Aufnahme-Kern (ein Clip je Parameter, Touch/Latch/Write im REC-Menü, Bereichs-Überschreiben, Gleiten zurück auf die alte Kurve, Take über mehrere Clips wird ein langer Clip), gehaltener Regler spielt allein (`override_wanted`/`without_overridden`), kein Knob-Sprung beim Anfassen (`hide_automation` schaut auf die schwebende Berührung), A-Knopf klappt die Lanes auf und zu, Combine für Automation-Clips.
- **Oberfläche:** Bogen-Knobs in allen Themes, Schalter „Legacy knobs“ (`Settings::legacy_knobs`, wirkt in `Settings::theme()`); Settings-Kategorien starten zu; Haptik in Timeline (`Clips::show` mit `Feel`), Lineal, jedem `widgets::button` und im Sample-Browser; Rack-Navigator: Doppeltipp auf eine Pille klappt das Modul zu/auf.
- **Themes:** 14 eingebaute (0–13); neu: Session Gray (hell, Amber), Console Blue (Navy, Cyan), Rack Green (Wald, Lime), Dark (fast schwarz).
- **Entfernt/gestrichen (Besitzer, 12.12.):** Automation-Ansicht im MIDI-Clip-Editor mit Ghost-Noten, Automation am MIDI-Clip befestigen, Kurve direkt in der Timeline bearbeiten.

**PLAN Tag 10 (Besitzer, 12.12., abgestimmt; Reihenfolge, je ein Build):** (1) **Browser-Modernisierung**, (2) **FM Mod universell** (zwischen allen Instrumenten), (3) **OTT als neues eigenes Modul** (Multiband bleibt), (4) **Trance Delay aufwerten** (3/16, moderne Oberfläche), (5) **Trance Gate** (16-Schritt-Muster). **Sample-Browser-Wünsche:** Kategorien-Leiste oben (mehrere Filter grenzen ein, plus Wortsuche), automatischer Index mit Tags aus dem Sample-Namen (Cache im Nutzerordner), farbige Kacheln, Kategorie schnell von Hand änderbar, größere Zeilen, **Halten und Ziehen scrollt durch die Samples und spielt jedes sofort vor**, Sterne (Favoriten), Ordner erstellen/verschieben für User-Samples. Nicht überladen. **Modul-Browser:** Suche direkt in der Zeile oben, Kategorien klarer (kein MISC), Kacheln, Zuletzt benutzt und Favoriten. Entwürfe (PNG) waren abgestimmt; Schrift ist die App-Schrift (Open Sans SemiCondensed), Optik im Theme (runde Bänder, Kreis-Buttons).
**Paket 37 (Tag 10, Build 1 von Browser, in Arbeit): Modul-Browser Teil 1.** Neue Kategorien statt SYNTH/ECHO/LEVEL/FILTER/MISC: INSTRUMENTS, MODULATORS (jetzt mit dem Effekt „Modulator“), DYNAMICS, EQ & FILTER, DISTORTION, REVERB & DELAY, MOVEMENT, STEREO, PITCH & TIME, NOTE EFFECTS, TOOLS, LEMON STUDIO (`SECTIONS` in `src/ui/modules_browser.rs`; kein Modul fehlt, jede Id steht in genau einer Kategorie). Farbstreifen links am Kategorie-Band (`section_hue`, aus den Pastell-Tönen des Themes). Suchzeile steht beim Öffnen schon da (`SearchBar::show_idle`), die Tastatur kommt erst beim Antippen; Escape/Zurück schließt den Browser sofort, solange die Zeile unberührt ist (`SearchBar::idle`), ein Tipp auf „Search“ gibt der Zeile den Fokus. **Noch offen für Teil 2:** Kacheln, Zuletzt benutzt, Favoriten (Stern), Anzahl pro Kategorie. Danach Sample-Browser.
**Feedback zu Paket 37 (Besitzer, 12.12.; APK-Lauf 48956582986, Commit `2f8da70`) und Auftrag für den nächsten Build:** Kategorien „viel klarer“; **Snake gehört zu NOTE EFFECTS** (kein Modulator); Farbstreifen/Pastell **nicht gut** (Farben doppelt, zu flach): zwölf **eindeutige, kräftige** Farben, und die Farbe auch an den **Suchergebnissen**; **Kacheln** wie im Entwurf; die **Lemon-Module (Lemon Reverb, Lemon Limiter) nur unter LEMON STUDIO**; der **Clear-Knopf** der Suche soll **abgerundet** sein; der Search-Knopf links stört (Suche ist die Zeile oben); **die Suche öffnet noch das Eingabe-Overlay** (Android: `HoneydewActivity.editText` öffnet einen `AlertDialog`, `src/android_text.rs`): der Besitzer will **direkt oben in der Zeile tippen**, ohne Overlay (braucht eine Java/JNI-Lösung mit lebendem Text, nur per APK testbar, vorher abstimmen). Der Besitzer sagt, ich hätte das **alte Theme mit unseren PNGs vermischt**: das Ergebnis soll **genau dem abgestimmten PNG-Entwurf** folgen. **Der Sample-Browser soll im selben (nächsten) Build kommen**, nicht erst danach. Neue Regel (CLAUDE.md): erst **PNG-Vorschau aus der echten App** (`src/ui/snapshot.rs`) schicken, **nicht pushen/bauen**, bis der Besitzer „so bauen“ sagt; den APK-Link immer nennen.
**Paket 38 (Tag 10, Browser-Build, in Arbeit, noch nicht gepusht): Modul- und Sample-Browser nach dem ersten PNG-Entwurf.** Entscheidungen des Besitzers: genau der erste Entwurf (volle Farbkacheln, kleine Schrift, kleiner runder Farbbalken links, Pille rechts); Text auf Farbe nicht schwarz (`search_bar::ink_on`: dieselbe Farbe, dunkel); Chips ganz in der Farbe; **keine Favoriten/Zuletzt**; Live-Tippen in der Suchzeile (Schalter `Classic text input dialog` = altes Overlay); Vorhören per Halten und Ziehen, Kategorie von Hand ändern und Ordner anlegen/verschieben kommen **im nächsten Build**. **Gebaut:** Modul-Browser (`src/ui/modules_browser.rs`): Startseite mit 2 Kacheln je Zeile (`RowKind::Tile`), Tipp öffnet die Kategorie (`ModulesBrowser::open`, Zurück-Pfeil, Kopf `Modules | Dynamics`), Suche/A-Z flach mit Balken und Kategorie-Pille (`Mark::Pill`), Palette `section_color` (feste 12 Farben, Snake bei NOTE EFFECTS, Lemon Reverb/Limiter nur unter LEMON STUDIO), Search-Knopf weg (`SideButton::SearchLine`), Suchzeile als Pille mit rundem Clear, immer sichtbar (`SearchBar::show_idle`/`always`/`idle`). Sample-Browser (`src/ui/preset_picker.rs`, `with_tags()` im Sample-Picker): Tag-Chips (`src/ui/sample_tags.rs`: Kick, Snare, Hat, Perc, Bass, Synth, Vocal, FX aus dem Dateinamen; dazu One-shot/Loop; beide Gruppen schränken gemeinsam ein), Balken und Pille am Sample, Chip-Reihe (`Chrome::chips`, Tipp kommt als `PanelClick::Button(buttons.len()+i)`). Live-Tippen: Java `HoneydewActivity.editTextLive` (unsichtbares 1x1-Fenster, `onTextLive`), Rust `android_text::edit_inline`; **nur per APK testbar**. Vorschau-Bilder: `cargo test --lib is_written_as_pictures` (`target/preview/modules_*.png`, `samples_*.png`).
**Branch-Hinweis:** Die Sitzung startete fälschlich auf einem alten `ccr-…`-Branch (184 Commits zurück); der Besitzer hat entschieden: gearbeitet wird auf `claude/rack-architektur-1796416907` (nur `claude/**` löst den APK-Build aus). Alte Branches später aufräumen (Besitzer hat keinen Überblick).

**Offen (siehe `ROADMAP.md`):** Snake-Map-Knopf und Lane abschalten, FM Mod universell, Sample-Browser-Ausbau, veralteter Lane-Name „Soundfontplayer“ (nicht nachgestellt), Knob zeigt unter Snake-Modulation keine Bewegung, Lücke in der Transportleiste (Screenshot nötig), Granular Osc, Stimmen-Module.

**Für die neue Sitzung:** (1) `CLAUDE.md`, dann diese Datei, dann `ROADMAP.md` Abschnitt A. (2) Der Besitzer nennt das nächste Thema; vorher nichts bauen. (3) Cloud-Umgebung: `apt-get update` und `libasound2-dev libxkbcommon-dev libwayland-dev libclang-dev` installieren, `rustup target add wasm32-unknown-unknown`. (4) Vor jedem Push: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (Ausgabe in eine Datei, ~5 Minuten), `cargo check --workspace --target wasm32-unknown-unknown`. (5) Ein bewährter Build bekommt einen Eintrag in `STAENDE.md`.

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
- **P-Locks:** entfernt (Paket 31, 10.12.); Fundort `54521d8`, siehe Ideenfriedhof in `ROADMAP.md`.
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
