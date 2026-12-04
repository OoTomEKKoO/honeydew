# ROADMAP.md – Plan des Forks, nach Kategorien (Stand 1.12., Slicer abgeschlossen)

Der Besitzer sortiert hier; Claude trägt nach jedem Build nach. Kurzfassung: **was schon da ist**, **was als Nächstes kommt**,
**was später kommt**, und **Ideen ohne Termin** (Parkplatz). Die ausführlichen alten Pläne mit Recherche stehen in
`FORK_ARCHIV.md` (Abschnitt „Alter Plan bis 30.11."). Die Kennungen (A1, B3, C1 …) stammen aus diesem alten Plan. Entschieden am 30.11.: Kategorien passen so; **S-Pen/Stifteingabe ist gestrichen** (nicht auf der Roadmap, nicht im Parkplatz).

Aufwand: **S** klein, **M** mittel, **L** groß.

## 0. Als Nächstes
1. **Neue Sitzung, neues Thema:** der Besitzer nennt es zu Beginn (der Slicer-Umbau ist abgeschlossen, Rücksprung-Punkt `de7327d` in `STAENDE.md`).
2. Danach nach Absprache aus den Kategorien unten. Zurückgestellte Punkte und Slicer-Erweiterungen liegen im Ideen-Parkplatz (Kategorie 9), nicht hier.

## 1. Oberfläche und Bedienung (UI)
**Offen**
- **Automation direkt in der Zeitleiste** (L, B1/B2): Zeile aufklappen und anzeigen, dann Punkte setzen/ziehen, zeichnen, Auswahl und Zwischenablage; Voraussetzung ist die gemeinsame Zeit- und Wertgeometrie von Playlist und Editor.
- **Marker-Spur mit Text** (S bis M, D2; `Section` gibt es schon).
- **Gestaltung weiter** (M, F): Kartenkopf sparen, Theme-Akzente, VOICES- und FX-Seite im neuen Stil, Ein-/Zwei-Seiten-Wahl speichern, auf andere Module übertragen.
- **MIDI-Controller** (S bis M, D7): erst klären, was fehlt (MIDI-Learn überall, Presets, Pitchbend, USB-OTG, Bluetooth-MIDI).
- **Latch/Touch-Schalter** für die Automationsaufnahme im Transport (S bis M; Kern in `app/auto_record.rs` vorhanden).
- **Track-Stacks (Ordnerspuren)** (L, Idee des Besitzers vom 4.12., noch nicht abgestimmt; Details im nächsten Abschnitt):
  - Eine übergeordnete Spur fasst mehrere Spuren zusammen. Jede Unterspur behält ihr eigenes Channel-Rack. Die Ordnerspur bekommt ebenfalls ein Rack, das nur Audio-Effekte laden kann, keine Instrumente.
  - Das Audio aller Unterspuren läuft automatisch zuerst über das Send-Menü in die Ordnerspur. Der Master-Send der Unterspuren wird automatisch stumm geschaltet, solange sie im Stack liegen.
  - Ordnerspuren bekommen im Spur-Header ein eindeutiges Symbol.
  - **Anlegen:** den ersten Track lang drücken und im Menü „Add Trackstack" wählen. Weitere Tracks werden automatisch aufgenommen, wenn man sie per Drag zwischen zwei Tracks zieht, die schon im Stack sind.
  - **Einklappen:** Prüfen, ob das heutige Einklappen von Tracks nur optisch ist oder auch funktional (Audio, Auswahl).
  - **Ausblenden aufräumen:** Das lange Drücken auf den Header eines Stacks hat schon „Hide tracks", aber keine Funktion zum Wieder-Einblenden, ausgeblendete Tracks sind „verschwunden". Das wird zusammen mit dem Stack konsolidiert (Einblenden ergänzen).
  - **Gesten:** Auf dem Stack-Header schnell nach unten wischen klappt die Tracks aus, schnell nach oben wischen blendet alle aus.
  - Offene Punkte zum Klären, wenn das Thema drankommt: Verschachtelung (Stack in Stack?), Dateiformat (neue Felder, Lesen alter Songs bleibt kompatibel), Mixer-Darstellung, Solo/Mute des Stacks, Automation und Latenzausgleich im Routing.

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
- **Arpeggiator-Update** (L, C3): eigene Muster pro Schritt (Pitch, Velocity, Länge, Wahrscheinlichkeit), polyrhythmische Spuren.
- **Modulator: mehr LFO-Formen, Grafik, MSEG** (L, A3).
- **EQ mit mehr Bändern und Analyser** (M, D4).
- **Trance Delay aufwerten** (M): 3/16-Timing, moderne Oberfläche.

**Erledigt**
- **Slicer-Umbau** (1.12., bestätigt, `de7327d`): Marker von Hand/Raster/Notenwerte, Zoom mit Scrollbalken und FOCUS, ZERO-Einrasten, Slice-Einstellungen live (Gain, Pan, Pitch/Fine, Attack/Decay als S-Kurve, Start/End, Mode, Reverse, NORM), Playheads, Anhören beim Antippen, Drag and Drop bis in den Slicer, neues Sample setzt auf Standard.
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
- **Sample-Browser-Umbau** (M bis L, zurückgestellt 1.12., Besitzer denkt noch darüber nach): **Kategorien-Leiste** oben im Theme; **automatischer Index** (neue User-Samples werden selbst eingeordnet; Cache im Nutzerordner, Neu-Einlesen bei Änderungen). Grundlage: `ui/preset_picker.rs`, `ui/views/sample_picker.rs` (`show_browser`), `ui/search_bar.rs` (Suche und Walk), `ui/file_drag.rs`. Dazu die Projekt-Sample-Crate (unten).
- **Clips manuell einfärben** (S, D1, zurückgestellt 1.12.).
- **Snake** (L, MDD Snake aus Ableton als Notiz-Effekt, zurückgestellt 30.11.): Stufe 1 Noten/Gates/Velocities, Stufe 2 „Custom" als Modulation auf Parameter nachfolgender Module. Entwurf: neuer Notiz-Effekt (Id aus Honeydews eigenem Bereich, die Bereichsprüfungen `47..=51` erweitern), Parametertabelle (4 Seiten × 16 Schritte plus Direction, Speed, Steps, Shift, Shape, Fundamental, Scale), Grundlage Arpeggiator (`crates/audio/src/note_effects.rs`, `src/panels/fx/arpeggiator.rs`) und Zielwahl des Modulators (`audio_engine/modulation.rs`).
- **Slicer-Erweiterungen** (1.12., aus der Funktionsliste nach dem Umbau, keine Zusage): **Griffe für Fades und Kürzungen** direkt im Wellenform-Fenster ziehen; **Choke-Gruppen** (ein Slice schneidet andere ab); **Filter je Slice** (Tief-/Hochpass, braucht neue DSP); **Marker live setzen** (per Knopf an der Playhead-Stelle, während das Sample läuft); **Einstellungen kopieren/einfügen** (Slice auf Slice oder auf alle); **Loop-Crossfade** im Loop-Modus; **Warp/Tempo-Sync** (Time-Stretch ans Song-Tempo, großer Umbau der Audio-Engine); **Mischen und Umsortieren** der Slices; **Export** als einzelne Samples oder Drum-Kit.
- **Schrittlänge pro Pad im Drum-Sequencer** (Polymeter im Step-Sequencer, 30.11.): wurde gebaut und wieder zurückgebaut (Griff ließ sich nicht ziehen, Bedienung umständlich). Der Weg wäre ein neues, einfacheres Konzept; die Datenfelder und der Engine-Teil waren fertig und getestet (Git-Verlauf, Commit `645b7a7`).
- **Rack-Scrollleiste mit Einrasten** (D5): als Griff gebaut, dann entfernt (schwer zu greifen, verstellte Knobs). Neu denkbar als ruhige Randleiste.
- **Zweiter Finger bedient die Oberfläche, während der erste zieht** (J): geht mit egui nicht allgemein; nur pro Widget möglich (die Transportleiste wurde probiert und entfernt, nicht gewünscht).
- **Level per Halte-Geste im zugeklappten Track-Kopf, Mute-Schalter dort**: probiert, störte das Verschieben der Tracks; entfernt.
- **UI-Idee: Projekt-Sample-Crate** (30.11., Besitzer): ein Symbol am rechten Rand einer Sample-Zeile markiert das Sample; pro Projekt eine Crate (im Song gespeichert, Pfade, fehlende Dateien ausgegraut) mit **Mini-Browser** nur für die markierten Samples, mit Vorhören und Drag and Drop; erreichbar als **dritter Punkt im Insert-Menü einer Audiospur** (neben „New Clip" und „Paste", `ui/insert.rs`), später auch als Reiter im Sample-Browser oder aus dem Slicer. Beachten: die Griffzone der Scroll-Leiste liegt am rechten Rand der Liste; beim ZIP-Export entscheiden, ob Crate-Samples mitgehen. Der Besitzer will zuerst den normalen Browser optimieren.
