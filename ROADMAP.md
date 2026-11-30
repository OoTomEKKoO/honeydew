# ROADMAP.md – Plan des Forks, nach Kategorien (Stand 30.11., Paket 12)

Der Besitzer sortiert hier; Claude trägt nach jedem Build nach. Kurzfassung: **was schon da ist**, **was als Nächstes kommt**,
**was später kommt**, und **Ideen ohne Termin** (Parkplatz). Die ausführlichen alten Pläne mit Recherche stehen in
`FORK_ARCHIV.md` (Abschnitt „Alter Plan bis 30.11."). Die Kennungen (A1, B3, C1 …) stammen aus diesem alten Plan. Entschieden am 30.11.: Kategorien passen so; **S-Pen/Stifteingabe ist gestrichen** (nicht auf der Roadmap, nicht im Parkplatz).

Aufwand: **S** klein, **M** mittel, **L** groß.

## 0. Als Nächstes
1. **Sampler-Umbau** (nächster Build, Besitzer 30.11.): Der Sampler (Basis: der Slicer, Kategorie 2) versteht **Drag and Drop** (Sample aus Browser oder Zeitleiste ziehen, länger über dem Instrument-Rack halten, dann in den Slicer ablegen) und bekommt neue Funktionen **nach dem Vorbild des Samplers in Bitwig und Ableton (Simpler/Sampler)**. Welche Funktionen zuerst, klärt die neue Sitzung per Fragen-Panel; Kandidaten: Start/Ende und Loop-Modi, manuelle Slice-Marker, Hüllkurve und Länge pro Slice, Filter und Modulation je Sample, Tonhöhe/Fein, Warp. Der **Sample-Browser-Umbau** (Kategorien, Index) ist zurückgestellt, bis der Besitzer ihn durchdacht hat.
2. **Kleiner Build mit einem neuen Feature.** Vorschlag (noch nicht bestätigt): **Clips einfärben** (S, D1); der Besitzer entscheidet in der neuen Sitzung.
2. Danach nach Absprache aus den Kategorien unten.

## 1. Oberfläche und Bedienung (UI)
**Offen**
- **Sample-Browser optimieren** (M bis L, nächster Build): **Kategorien-Leiste** oben im Theme; **automatischer Index** (neue User-Samples werden selbst eingeordnet; Cache im Nutzerordner, Neu-Einlesen bei Änderungen). Grundlage: `ui/preset_picker.rs`, `ui/views/sample_picker.rs` (`show_browser`), `ui/search_bar.rs` (Suche und Walk), `ui/file_drag.rs`.
- **Automation direkt in der Zeitleiste** (L, B1/B2): Zeile aufklappen und anzeigen, dann Punkte setzen/ziehen, zeichnen, Auswahl und Zwischenablage; Voraussetzung ist die gemeinsame Zeit- und Wertgeometrie von Playlist und Editor.
- **Clips manuell einfärben** (S, D1).
- **Marker-Spur mit Text** (S bis M, D2; `Section` gibt es schon).
- **Gestaltung weiter** (M, F): Kartenkopf sparen, Theme-Akzente, VOICES- und FX-Seite im neuen Stil, Ein-/Zwei-Seiten-Wahl speichern, auf andere Module übertragen.
- **MIDI-Controller** (S bis M, D7): erst klären, was fehlt (MIDI-Learn überall, Presets, Pitchbend, USB-OTG, Bluetooth-MIDI).
- **Latch/Touch-Schalter** für die Automationsaufnahme im Transport (S bis M; Kern in `app/auto_record.rs` vorhanden).

**Erledigt (auf dem Handy bestätigt oder getestet)**
- Playlist: Navigator-Leiste (Ziehen, Zoom mit zwei Fingern, Ein/Aus im Transport), Loop-Griffe am Clip-Ende (oben wiederholt, unten verlängert; Polymeter), schwebende Clip-Leiste als runde Karte mit größerer Schrift, Insert-Menü als Karte.
- Track-Köpfe: Pan/Level als Knobs, zugeklappt 2 U, aufgeklappt mit Name oben in der bunten Zelle.
- Farbmenü mit drei Paletten (Vivid, Pastel, Earth).
- Editoren auf halber Höhe, Rack-Menüs, Transport mit Sample-Browser-Knopf, Browser blendet sich beim Ziehen aus.
- Haptik: kräftiger Tick bei Fenstern und Play/Stop/Rec, feiner Tick pro angezeigtem Reglerschritt, abschaltbar.
- Themes (Graphite, Bogen-Regler, Modulationsring mit Live-Punkt).

## 2. Neue Module (Instrumente und Effekte)
**Offen**
- **Wavetable-Filter** (L, Vorbild: *Filtertable* von Kilohertz, neu, ganz oben): ein Effekt, der aus einer **Wavetable einen Filter berechnet** und auf das Audiosignal des Racks anwendet. Wavetables laden und durchmorphen, die gewählte Tabelle wirkt als Filterkurve. Grundlage: die Filter-Basis des GM Synth (mit Zusatztypen und DRIVE), als Panel in den vorhandenen Filter-Effekt eingebaut (`src/panels/fx/filter.rs`, `crates/audio`); Wavetable-Laden und Morphen wie beim GM-Synth-Oszillator (`gm_waveshapes`, Wavetable-Import per WAV).
- **Sampler-Update auf Basis des Slicers** (L, neu, ganz oben; ersetzt die früheren Punkte „Slicer-Regler" (C4) und „Sampler-Umbau" (E2)):
  - **Slices manuell wählen und setzen**: Wellenform mit ziehbaren Slice-Markern; einen einzelnen Slice antippen und bearbeiten.
  - **Hüllkurve pro Slice** (Envelope), die beim Spielen des Slices wirkt, und **Länge pro Slice** einstellbar. Sehr kurze Slices ergeben fast einen Oszillator.
  - **Sample per Drag-and-Drop in den Slicer**: Ein Sample aus dem Browser oder aus der Zeitleiste gedrückt halten und ziehen; hält man es **länger über dem Instrument-Rack-Symbol/-Panel**, öffnet sich das Instrument-Rack, und man legt das Sample direkt in den Slicer ab. Grundlage: `ui/file_drag.rs` (Ziehen aus dem Browser, Ablegen auf Pads), Slicer-Karte `src/panels/inst/slicer.rs`.
- **Snake** (L, MDD Snake aus Ableton als Notiz-Effekt, später): Stufe 1 Noten/Gates/Velocities, Stufe 2 „Custom" als Modulation auf Parameter nachfolgender Module. Grundlage: Arpeggiator plus Zielwahl des Modulators.
- **Arpeggiator-Update** (L, C3): eigene Muster pro Schritt (Pitch, Velocity, Länge, Wahrscheinlichkeit), polyrhythmische Spuren.
- **Modulator: mehr LFO-Formen, Grafik, MSEG** (L, A3).
- **EQ mit mehr Bändern und Analyser** (M, D4).
- **Trance Delay aufwerten** (M): 3/16-Timing, moderne Oberfläche.

**Erledigt**
- GM Synth mit Wavetable-Oszillatoren (12 Tabellen, POS A/B, 3D-Vorschau), Mod-Matrix, Hüllkurven mit Zeitachse, Filter mit Zusatztypen und DRIVE, Spektrum, LFO-Notenwerte.
- Custom-WAV und Single-Cycle-Import (A2).
- Modulator-Modul (Hüllkurve, LFO, Zufall) mit Zielwahl.

## 3. Klang
**Offen**
- **Warp-Modi für Wavetables** (M, A1).
- **Mehr Hüllkurven/LFOs im GM Synth** (S bis M, A4; EG/LFO pro Stimme, freie Hz-Rate).
- **Hüllkurven-Punkte mit dem Finger ziehen** (M).
- **Oszillator-Qualität** gegen FL Mobile messen und verbessern (Interpolation, Aliasing) und **Filter „steril"** (Sättigung, Resonanz).

## 4. Automation und P-Locks
**Offen**
- **P-Locks vervollständigen** (M bis L): Locks folgen Kopieren/Verschieben/Teilen, Drum-/Step-Editor, Kanalregler.
- **Automation im Piano Roll zeichnen** (L, B3).

**Erledigt**
- P-Locks Stufe 1 im Piano Roll, Locks folgen Noten.
- Zeichenmodus im Automations-Editor (Punkte/Zeichnen, glatt/Stufen).

## 5. Routing, Rack und Sequencing
**Offen**
- **Rack-Zweige** (L, C1): Instrument plus eigene Effektkette, eigene Note-Quelle je Zweig; Skizze vorher abstimmen.
- **Drum-Sends** (M, C2): Drum-Rack-Sequenzen an Synths per MIDI-Sends.

**Erledigt**
- Drum-Editor: Sample auf ein Pad ziehen, neues Pad durch Ziehen unter die letzte Zeile, Autoscroll am Rand.
- Clip-Schleife frei auf dem Raster (Polymeter in der Playlist).

## 6. Import, Dateien und Ablegen
**Offen**
- **mp3 im Mehrfachimport** klappt nicht (S bis M).

**Erledigt**
- Ablegen von außen auf Android (Dateimanager im Mehrfenstermodus/DeX), Mehrfach- und Ordner-Import, Browser blendet sich beim Ziehen aus, Importieren im Hintergrund.

## 7. Kleine Tweaks
- **DEST Off als Menüeintrag** statt Schalter (S bis M; größerer Umbau).
- Name im aufgeklappten Track-Kopf wird bei langen Namen auf 2 U gekürzt: bei Bedarf Schrift/Aufteilung nachbessern.
- Haptik: eigener Tick fürs Einrasten (Raster, Snap), falls gewünscht.

## 8. Projekt und Veröffentlichung
- Upstream-Änderungen von `daijro/honeydew` gezielt übernehmen (cherry-pick; Repo mit `add_repo` anhängen).
- Vor einer Veröffentlichung: GPL-Pflichten, Name/Branding prüfen (siehe `CLAUDE.md`), FL-Mobile-Kompatibilität der Songs prüfen.
- Später: **Desktop-/DeX-Modus** (L, E1): Tastenkürzel, Hover, Mausrad, Rechtsklick-Menüs, dichtere Skalierung.

## 9. Ideen (Parkplatz, keine Zusage und kein Termin)
Hier landen Gedanken, die nicht auf der Roadmap stehen sollen, aber nicht verloren gehen dürfen. Neue Einträge: Datum, ein Satz, Herkunft.
- **Schrittlänge pro Pad im Drum-Sequencer** (Polymeter im Step-Sequencer, 30.11.): wurde gebaut und wieder zurückgebaut (Griff ließ sich nicht ziehen, Bedienung umständlich). Der Weg wäre ein neues, einfacheres Konzept; die Datenfelder und der Engine-Teil waren fertig und getestet (Git-Verlauf, Commit `645b7a7`).
- **Rack-Scrollleiste mit Einrasten** (D5): als Griff gebaut, dann entfernt (schwer zu greifen, verstellte Knobs). Neu denkbar als ruhige Randleiste.
- **Zweiter Finger bedient die Oberfläche, während der erste zieht** (J): geht mit egui nicht allgemein; nur pro Widget möglich (die Transportleiste wurde probiert und entfernt, nicht gewünscht).
- **Level per Halte-Geste im zugeklappten Track-Kopf, Mute-Schalter dort**: probiert, störte das Verschieben der Tracks; entfernt.
- **UI-Idee: Projekt-Sample-Crate** (30.11., Besitzer): ein Symbol am rechten Rand einer Sample-Zeile markiert das Sample; pro Projekt eine Crate (im Song gespeichert, Pfade, fehlende Dateien ausgegraut) mit **Mini-Browser** nur für die markierten Samples, mit Vorhören und Drag and Drop; erreichbar als **dritter Punkt im Insert-Menü einer Audiospur** (neben „New Clip" und „Paste", `ui/insert.rs`), später auch als Reiter im Sample-Browser oder aus dem Slicer. Beachten: die Griffzone der Scroll-Leiste liegt am rechten Rand der Liste; beim ZIP-Export entscheiden, ob Crate-Samples mitgehen. Der Besitzer will zuerst den normalen Browser optimieren.
