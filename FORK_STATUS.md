# FORK_STATUS.md – Stand und Auftrag (2.1.)

Kurz halten: nur, was jetzt gilt. Ist ein Auftrag erledigt und vom Besitzer bestätigt, wandert er ins `FORK_ARCHIV.md` (dort gilt: nur im Notfall lesen).

## 0. Stand: FLIP und COMP sind gebaut (2.1.), jetzt ist der Besitzer dran

**A, B, C und D sind fertig und zusammen in einer APK** (Lauf 53304261652, auf `310917f`). Nächster Schritt: Der Besitzer testet und beantwortet die Umfrage (https://claude.ai/artifact/DXLTiJRrNnNxzc3yHfTa9Q, Datenbank-Sammlung `answers`); schreibt er „Fertig“, Antworten lesen, hier sichern, Plan abstimmen. ★ Klang-Referenz bleibt `2bc7d7e` (`STAENDE.md`).

**Entschieden im Fragen-Panel (2.1.):** EQ-Zoom nur über das Lineal · OTT „C Voll“ ab Werk, „B Dicht“ als Preset · STAIRS folgen dem Raster und der Länge · Reparaturen in der alten Sitzung, neue Funktionen in einer neuen.

### A und B. Erledigt am 2.1. (in die Umfrage zur nächsten APK, je eine Karte)

| Was | Ergebnis | Test |
|---|---|---|
| Analyzer fiel aus, LEVEL leer | Die Seite läuft jetzt wie ein Parameter (`set_setting`) | `the_analyzer_goes_on_while_a_finger_turns_its_knobs` |
| SPECTRUM: Balken in Stille, springende Höhen | Misst jetzt bis −120 statt −90 dB (`view::QUIET`); TILT hob vorher einen Rest aus dem Nichts hoch | `the_highest_bands_say_what_is_there` |
| PHASE | Ein Achtel Vorlauf vor dem Schlag. Gemessen: Höhe, Zeit und SHIFT beider Wellen stimmen, beide im selben Maßstab | `phase_draws_both_waves_as_they_are` |
| SCOPE ZOOM | War wirklich ein Fehler: Beim Zoomen während der Wiedergabe blieb es leer oder grob bis zum nächsten Durchlauf. Der ganze Abschnitt bleibt jetzt in voller Auflösung | `the_scope_is_zoomed_while_it_sounds` |
| ☰-Menüs nach unten geschoben | Verschwinden hinter Transport und Tasten (galt für alle Module) | `the_menu_goes_down_behind_the_transport_and_the_keys` |
| DECAY, RELEASE, SKEW | Linie läuft gleichmäßig von Punkt zu Punkt. In Wavetable Osc und FM **nur das Bild**; bei gebogenen MSEG-Wegen auch der Verlauf, mit gleicher Mitte wie vorher | `a_bent_way_has_no_wall`, `a_bent_fall_is_drawn_without_a_wall` |
| STAIRS | Eine Stufe je Rasterschritt, folgt SNAP und LENGTH (4 bis 64) | `stairs_have_a_step_for_each_cell` |
| Sting GATE und DECAY | War richtig: GATE bestimmt allein die Länge, DECAY allein, wie schnell das Filter schließt, auch mit Akzent | `a_short_gate_and_a_long_decay_go_together` |
| EQ One | Zoom nur auf dem Lineal (hoch/runter zoomt, seitlich verschiebt, Doppeltipp zurück); DYNAMIC „Mittel“ 4/90/6 ms | `the_scale_brings_the_window_closer` |
| OTT | „C Voll“, DEPTH ab Werk 100 %, Preset „Whole Beat“ = B. Knobs so groß wie in Filter One. **Alte Songs mit OTT werden lauter** (das alte war etwa 9 dB leiser als der Eingang) | `a_beat_comes_out_about_as_loud_as_it_went_in` |
| Haptik | Buttons 16 statt 48 ms, Play 14+20, Stop 20, Langdruck 22 (`chosenHaptic`). Nur am Handy zu beurteilen | – |
| Drum-Browser | Der Griff über dem Editor ist frei; neue Trommel kommt sicher in Sicht | `the_editor_behind_the_browser_goes_with_its_handle` |
| Eigene Sounds im Drum-Editor | Name und Farbe wie im Browser, auch eine selbst gewählte Art | `a_lane_is_titled_by_its_kind`, `every_lane_of_a_kit_has_a_colour_of_its_own` |

Die Limiter-Presets („klingen zu ähnlich“) sind zu E gewandert: Sie hängen am Klang, über den er erst entscheidet.

### C. FLIP, erledigt am 2.1.

ORIGINAL hat ein eigenes Feld und bleibt, wie es war (`Flips::base`). Ein Tipp auf einen Slice (FLIP und SLICE) holt ihn heran; dann gilt alles nur für ihn (`Tools::focus`, `clip_ops::flip_one`, Ansicht in `src/ui/audio_editor/fine.rs`). Zurück: Taste `SLICE n`, Android-Zurück oder ein anderer Reiter. Tests in `src/app/tests/blocks.rs`.

**Von Claude entschieden (Umfrage):** FLIP im Fokus ändert den spielenden Take statt ein neues Feld zu füllen · der Zoom gilt auch auf SLICE · von Hand geänderte Takes werden beim Drehen an den Knobs nicht neu gewürfelt · ein gesperrter Slice lässt sich im Fokus nicht würfeln · im Querformat gibt es die Taste `SLICE n` nicht, zurück geht es mit Android-Zurück.

### D. COMP, erledigt am 2.1.

Plan, Muster und Lanes `src/song/comp.rs`; Klang `crates/audio/src/comp.rs`; Seite und Wischen `src/ui/audio_editor/comp.rs`; Blatt beim Hineinziehen und Tasten `src/app/comp.rs`; Datei `HDCm`/`HDLa` in `src/flm/`; Bild in der Timeline `SampleCache::composite`. Tests mit dem Finger: `src/app/tests/comp.rs`. Folgen stehen in `BESONDERHEITEN.md`.

**Von Claude entschieden (Umfrage):** beim Hineinziehen beginnt es mit ANSWER, wenn A wirklich Pausen hat, sonst mit TRADE · C ändert den Plan nicht · Lane-Taste halten (auf COMP tippen) öffnet „Plays all through“ und „Remove from the clip“ · kurze Sounds laufen mehrmals durch · MODE steht weiter auf CLIP, WARP und SLICE, „lane B“ nur auf FLIP · bei mehreren Lanes ersetzt REPLACE die gewählte · FADE gilt für den ganzen Clip.

### E. Nicht in diesem Build

- **Limiter, Klang, Presets und Bild:** Die Presets „klingen zu ähnlich“. Er hört den alten Limiter (Legacy) lieber. Sein Bild: Legacy-Aufbau gut, der Visualizer nimmt die ganze Höhe und sitzt in der Mitte, denn senkrechte Auflösung zählt mehr als waagerechte. Erst Hörseite „Legacy gegen Limiter One“ und PNG, dann bauen.
- **Automations-Build (danach dran):** Sehr viele neue Knobs und Buttons sind nicht automatisierbar. Alles durchgehen und als Ziele führen, auch sinnvolle Buttons der Module und des Gehäuses; erst Liste zeigen. Automation in der Timeline übersichtlicher (erst PNG).
- **Leistung:** Er baut ein Projekt mit 16 Spuren zum Test und meldet sich. Bisher 40 % bei 5 normalen Spuren mit 3 bis 5 Modulen.

### Passt (Umfrage 2.1., 25 von 26 beantwortet)

Pin-Fenster, Knobs des Limiters, FLIP-Effekte, FLIP speichern und ziehen, Browser-Filter, Stufen greifen (bis auf STAIRS), GATE auf SOUND, Export-Menü. Der im Freitext angekündigte Screenshot kam nicht an.

## 0b. Wunsch vom 2.1.: eigene Identität (abstimmen, noch nicht bauen)

Besitzer: „als nächstes“ eigener Name, eigenes App-Symbol, eigene Credits für unseren Anteil, alles sauber mit GPL-3.0; Credits und Würdigung der Arbeit von daijro. Beschreibung der App, später ein ausführliches Manual mit Bildern und Erklärungen. Gefragt: Aufwand, Ideen für Identität und Namen, ob dabei Code oder Tests kaputtgehen. Rahmen: `ROADMAP.md` Abschnitt 4.

- **Innen bleibt es `honeydew`** (Crate, `libhoneydew.so`, Datei-Chunks `HD…`, Speicherschlüssel): sonst brechen Songs, und Upstream-Änderungen passen nicht mehr. Sichtbar ändern: `APP_NAME` (`src/lib.rs`), Name und ID in `android/app/build.gradle`, Symbol (`src/icons/logo.rs`, `assets/branding/`), Credits (`src/ui/views/credits.rs`), Links im Menü (`src/ui/main_menu/mod.rs`), README.
- **Entschieden (2.1.): keine neue App, nichts neu bauen, nur sauber als eigenes Projekt abgrenzen.** Die App-ID bleibt vorerst; Name und Symbol kommen mit dem nächsten APK-Update, Songs und Einstellungen bleiben. Erst vor einer Veröffentlichung für andere neu besprechen (die ID trägt daijros Namen und verträgt sich nicht neben dem Original).
- **Richtung: Gerät.** Faceplate scheidet aus (zu nah an Faceplant). Entwürfe als PNG gezeigt: Knurl (Empfehlung), Detent, Bezel, Chassis; gezeichnet mit `tools/fork/identity/make.js`. Wartet auf seine Wahl. Nur grobe Websuche, keine Markenprüfung; Namen auf „-werk“ meiden (App-Reihe Tonwerk).
- **Name: Bezel gefällt ihm am besten (2.1.), Logo und Farben des ersten Entwurfs nicht** (Ocker, Display mit Wellenform). Neue Entwürfe getrennt: 6 Logos (1–6), 6 Farbwelten (A–F), `tools/fork/identity/bezel.js`; wartet auf seine Wahl. Namensprüfung: keine Musik-App gefunden, aber andere Apps heißen Bezel (Uhren-Marktplatz Bezel Inc. mit US-Markenanmeldung 3/2025 für eine App, Handy-Spiegelung von Nonstrict, Mockup-Apps). Vor einer Veröffentlichung klären oder Zusatz wählen.
- **Bezel ist verworfen (2.1.)**, weil andere Apps so heißen. Neue Namen gewünscht: erst auf Apps und Marken prüfen, dann zeigen.
- Vorgeschlagen nach grober Prüfung (Websuche, GitHub, keine Markenprüfung): Kupferton (Empfehlung), Fadenza, Tonblech, Rackett, Knobhaus, Copperdeck. Vergeben: Faderhaus (Plugin-Firma), Klangpult, Pultwerk. Wartet auf seine Wahl, dann Logo und Farben.
- **Alle sechs verworfen („komplett Kacke“, 2.1.).** Er will eine Marke wie Serum: ein aufgeladenes Wort mit eigener Bildwelt, kein Wort, das das Gerät beschreibt, keine flachen 08/15-Symbole. Gezeigt (2.1.): Ichor, Marrow (Empfehlung), Pulp, Molt als Bildwelten, `tools/fork/identity/README.md`; wartet auf seine Wahl. Keine Musik-Software dieser Namen gefunden, Markenprüfung offen; Molt und Marrow heißen auch Programmier-Projekte. Im Audiobereich vergeben: Cinnabar, Feral.
- **Bildwelten Ichor/Marrow/Pulp/Molt verworfen („Griff ins Klo“, 2.1.): „Die ersten waren noch die besten Ideen.“** Nicht weiter in diese Richtung zeichnen; erst klären, welche ersten gemeint sind (Melonen-Namen oder Knurl/Detent/Bezel/Chassis).
- **Geklärt (2.1.): Namen Knurl und Detent, flache klare Logos, die ersten Farben** (Knurl Kupfer/Graphit, Detent Petrol/Glut). Je drei Logos gezeigt (`tools/fork/identity/two.js`), wartet auf seine Wahl. Namensprüfung: Knurl ist auch ein elektronisches Cello von Rafaele Andrade (Musik!); Detent heißen die Firma Detent Software (Notiz-App für Apple) und ein Android-Startbildschirm auf GitHub. Keine Marke geprüft.
- **Gewählt (2.1.): Knurl mit dem K** (geriffelter Stamm). Acht Farben gezeigt (`tools/fork/identity/farben.js`): 1 Kupfer, 2 Graphit, 3 Blech, 4 Petrol, 5 Ocker, 6 Stahlblau, 7 Flaschengrün, 8 Ziegelrot; wartet auf die Farbe.
- **Farbe entschieden (2.1.): 2 Graphit ist das Logo, 3 Blech (hell) die Zweitfassung**, gedacht für Dark und Light Mode. Erst nur Graphit einbauen, Blech gleich mit, wenn es einfach geht. Nächster Schritt: PNG von Menü, Credits und Startbildschirm, dann „so bauen“.
- **Sorge des Besitzers (2.1.): mehrere andere Apps heißen Knurl.** Gefunden: „Knurl: Strength Training Coach“ (Knurl LLC, iOS, Fitness), Knurl Maker (Fusion-Plugin), knurl.com (Software-Projekte), das Cello von Rafaele Andrade. Keine Marke gefunden, Register (DPMA, EUIPO, USPTO) aber von hier nicht durchsuchbar. Der Zusatz „Studio“ ist verworfen. Vorschlag: schlicht „Knurl“, im Store höchstens eine beschreibende Unterzeile; wartet auf seine Entscheidung.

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
