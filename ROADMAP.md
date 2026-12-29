# ROADMAP.md – Plan des Forks, nach Kategorien (Stand 12.12.; Abschnitt 4 und „Erledigt am 12.12.“ aktuell)

Der Besitzer sortiert hier; Claude trägt nach jedem Build nach. Kurzfassung: **was schon da ist**, **was als Nächstes kommt**,
**was später kommt**, und **Ideen ohne Termin** (Parkplatz). Die ausführlichen alten Pläne mit Recherche stehen in
`FORK_ARCHIV.md` (Abschnitt „Alter Plan bis 30.11."). Die Kennungen (A1, B3, C1 …) stammen aus diesem alten Plan. Entschieden am 30.11.: Kategorien passen so; **S-Pen/Stifteingabe ist gestrichen** (nicht auf der Roadmap, nicht im Parkplatz).

Aufwand: **S** klein, **M** mittel, **L** groß.

## Erledigt am 12.12. (Übersicht)
Arc-Knobs in allen Themes plus „Legacy knobs“, vier neue Themes (Session Gray, Console Blue, Rack Green, Dark), Settings-Kategorien eingeklappt, Haptik in Timeline und Sample-Browser, Doppeltipp auf Navigator-Pille, Automation-Paket (Abschnitt 4).

## Nächste Schritte (Stand 29.12., nach dem Korrektur-Build)
1. **Korrektur-Build** (neuer Sampler mit FORM, Modulatoren, Wavetable Osc, Panels in Tipp-Reihenfolge): fertig, wartet auf den Handy-Test. **Danach offen:**
   - Effekte je Slice im Audio-Editor, mehr FLIP-Effekte. ZONES im Sampler nur, falls gewünscht (alte Songs damit spielen weiter).
   - Slicer aus dem Menü, sobald der Sampler „wirklich gut geworden ist“.
   - FM auf weitere Ziele.
   - **MOTION, LENGTH als Auswahl**: AUTO, 1/2 Beats, 1/2/4/8 Takte, auch nach der Aufnahme.
2. Preset-Menü im Stil des Sound-Browsers, für alle Module.
3. EQ/Comp im Mixer, Sting als MIDI-Effekt, Continua-Synth, weitere Paletten, eigener Name und eigenes Symbol, GENERATE ganz zuletzt.
Erledigt aus der Liste darunter: Wavetable Osc neu (Teil von „Universal-Osc“), FM über MOD.

## NACH DER MODERNISIERUNG (Besitzer, 25.12.) – nur gemerkt, erst planen und Bilder, dann bauen
Reihenfolge: Osc, dann Sampler, dann Sting.
1. **Universal-Osc:** der Wavetable Osc wird komplett auf die neue Architektur umgebaut (Höhe, Look). Ein Modul mit umschaltbaren Modi (Wavetable, Granular, später mehr). Erst ein gemeinsames Design festlegen; jeder Modus fügt sich in dieselben Plätze ein, damit das Modul vorhersehbar bleibt. Ersetzt den Einzelplan „Granular Osc“ in Abschnitt A.
2. **Sampler:** großes Sampler-Modul, Vorbild Bitwig 6.1, nach unseren Design-Regeln, tiefe Funktionen, gute Steuerung. **Löst den Slicer ab.** Aus dem Slicer übernehmen: z. B. den Sample-Import. Nicht übernehmen: UI; Slice-Marker und Slice-Ende sind dort nur teilweise gut. Vorher genau absprechen. Alte Songs mit Slicer müssen weiter laden.
3. **Sting als MIDI-Effekt:** Vorbild Sting 2.2 für Ableton, mit Modi usw.

## Als Nächstes (Stand 26.12.)
Der vierte Gehäuse-Build (eine Öffnungshöhe, zwölf massive Themes mit Theme-Editor, eine Palette, Modul-Symbole, neuer Browser, Mixer mit kleinen Geräten) wartet auf den Handy-Test. Danach, jeweils erst Bilder: EQ/Comp im Mixer, klarerer Audio-Workflow; dann Universal-Osc, Ultimate Sampler (ersetzt Slicer), Sting als MIDI-Effekt; Vibration insgesamt neu bewerten.
**Ganz ans Ende verschoben (Besitzer, 26.12.):** GENERATE im Piano Roll. Der Code (`piano_roll/ideas.rs`, `generate_page.rs`) bleibt verwahrt, wird aber aus der Oberfläche genommen, bis die Grundlagen stimmen.

## Noch offen aus der Abstimmung (24.12., Artefakt `2f6df103`), Kurzfassung der Antworten
- **1 Drums (ja):** Pads statt Waben, aber Lösung für mehr als 8 Sounds; Step-Raster kaum erkennbar, flach und leblos. **2 Neue-Spur-Menü (ja). 3 Leerer Clip öffnet groß (ja). (1 bis 3 gebaut am 25.12.)**
- **4 Spur im Rack wechseln (Idee ja, Entwurf nein):** bei großen Projekten zu viel Scrollen. **6 Rack:** Kette oben, klare Symbole je Modul, Wet und Volume zugeklappt; Scrollen darf keine Regler verstellen.
- **7 Melodie-Pads (ja):** mit Oktave hoch/runter. **8 Noten schieben (später):** Tasten mit Pfeilen zum Ziehen; Länge folgt dem Raster, ohne Snap stufenlos. **9 KEEP (ja):** auch für Automation, darf keinen Platz fressen. **10 Drum-Reihe füllen (ja):** in das GROOVE-Panel, nicht doppelt.
- **12 Mixer (ja):** unten Kanalzug mit EQ, Analyser (nur aktiv, wenn sichtbar), Sends mit +. Offene Frage: man muss sehen, wo ein Wert versteckt den Klang ändert.
- **16 CONTROL = letzter Regler (ja):** mit KEEP und Modulation zusammendenken, keine fünf ähnlichen Funktionen. Modulation ist uneinheitlich und füllt das Rack.
- **19 Samples als halbe Seite (anders):** auf dem heutigen Browser aufbauen, kein Herz. **21 Ein Stil (ja). 28 Einstellungen (anders):** übersichtlich, kein Funktionsverlust. **31 Querformat:** sehr durchdacht ausarbeiten, ein Modul muss ganz hineinpassen.
- **Später:** 17 Songs als Karten, 18 Projekt-Seite, 20 Undo-Verlauf, 23 Noten mit Namen. **Nein:** 22, 24, 25, 26, 29.

## DECK (Besitzer, 23.12.) – ruht, Experiment getrennt von der App (siehe `FORK_STATUS.md`)
- [x] **Build 1:** Panel mit acht Reglern, Tastenreihen und 16 Pads, PLAY / STEPS / EDIT, Reglerseiten je Modul, neue Regleroptik, Haptik nach Stärke (gebaut, aus der App wieder entfernt, Commit `e3e09bd`).
- [ ] **Build 2:** P-Locks (Schritt halten, Modulregler drehen), MOD-Geste, fester Kanalzug je Spur.
- [ ] **Build 3:** Modulkarten für das Display, Kette mit Vorhören, Noten leichter auswählen.
- [ ] **Build 4:** Shape, Capture, Motion, Querformat, Skins.

## A. AKTUELLER PLAN (Besitzer, 4.12.) – Modulares Rack. Alles andere unten ist zurückgestellt.

**Der komplette frühere Plan (Kategorien 0 bis 9 unten) ist ZURÜCKGESTELLT.** Vieles davon ist durch das modulare Rack überholt. Wir sehen ihn uns erst wieder an, wenn dieser Plan durch ist (Track-Stacks, MAP/Routing im GM Synth, Wavetable-Import, Filter-Ausbau u. a. liegen dort). Nichts davon jetzt anfangen.

**Arbeitsweise:** Schritt für Schritt, jedes Modul einzeln abstimmen, **mit so vielen Fragerunden (Fragen-Panel) wie nötig**: welche Funktion und welche UI-Teile aus dem GM Synth wiederverwendet werden. Neue Module sollen klein sein und nur richtig eingebettet werden müssen (das Rack übernimmt Bus, Reihenfolge, Sperrregel). Vor jedem Bau neuer UI gibt es **gemeinsame Bausteine mit festen Namen** (Knob klein/mittel/groß, Slider, Button klein/groß, Dropdown, Anzeige); ohne U, „pro Reihe" oder „Zeile".

**Reihenfolge (Stand 4.12.):**
1. **UI-Standards: ENTFÄLLT (Besitzer, 4.12.).** Entscheidung: gar kein Standard. Jedes neue Modul wird einzeln gestaltet; alte Karten bleiben unverändert. (Die Größentabelle aller Elemente war nicht zielführend: 100 Knob- und 58 Slider-Größen.) `UI_BAUSTEINE.md` und Maßstab-Blatt werden nicht angelegt.
2. **Kleiner Test (Claude, `crates/audio`, kein App-Umbau):** zwei einfache Test-Oszillatoren und der Spuren-Bus: FM Stimme für Stimme, ohne Allokation, plus Worst-Case- und CPU-Vergleich mit dem GM Synth.
3. **Modul „Wavetable Osc" abstimmen** (Fragerunden): welche Funktion und welche UI aus dem GM Synth, danach bauen.
4. **Modul „Mod"** abstimmen und bauen (Ring, FM, Sync, Arp-Schalter).
5. Später: Stimmen-Module (Filter, Hüllkurve, Gain, Waveshaper) und weitere Module nach Bedarf. Nicht alle Teile des GM Synth herauslösen, nur die, die der Besitzer auswählt.

**Modul „Granular Osc" (geplant, Besitzer, 5.12.; nur Planung, erst nach dem Mod).** Kopie des Wavetable Osc, ein Granular-Oszillator, der Samples lädt. Layout, Reglerzahl, Kopfzeilen-Felder und Level-ADSR bleiben. Anzeige: Sample-Wellenform, Positions-/Scan-Marke und aktive Grains. Zuordnung: WT Pos → Position, PHA → Reverse (oder Spray), Warp 1 → Grain Size (5–500 ms), Warp 2 → Spray, Blend → Density, MODE links → Grain-Hüllkurve (Hann/Triangle/Perc/Flat), MODE rechts → Scan-Modus (Free/Freeze/Pitch-Track/Random). Kopfzeile: OCT SEM FIN UNI (Grain-Stimmen) RAN (Tonhöhen-Jitter), dazu Detune, Spread, Pan, Level. Overlays angepasst. Vorgehen: erst PNG Stück für Stück. Offene Punkte: Sample im Song speichern oder nur Pfad, Grain-/Stimmen-Obergrenze (CPU), Zuordnung der Overlays, Modulation der Position sichtbar machen.

**Architektur kurz:**
- **Rack = Synth, Signalfluss nur von oben nach unten, kein freies Routing.** Der GM Synth und alle alten Instrumente und Effekte bleiben unverändert und laufen auf dem alten Weg (der neue Weg schaltet sich nur ein, wenn ein neues Modul im Rack steht; Test mit identischem Audio vor und nach dem Umbau).
- **Modultypen:** (1) `Wavetable Osc` (ein Oszillator, mit Hüllkurve und Lautstärke pro Stimme), (2) `Mod` (Ring, FM, Sync, später mehr), (3) Stimmen-Module (später), (4) normale Effekte (Delay, Reverb, …: arbeiten auf der Mischung, hinter den Oscs), (5) Noten-Effekte (Arp, Snake: wirken wie heute auf die Instrumente darunter), (6) Modulatoren (MSEG: wirken auf jedes Modul, einen Block später, nicht pro Stimme).
- **Routing:** Zwei Oscs ohne Mod werden summiert. `Osc 1 – Mod – Osc 2`: Osc 1 = Modulator (stumm, optional Regler „Modulator-Pegel" am Mod), Osc 2 = Carrier; Ketten von oben nach unten.
- **Zwischen Modulator und Carrier** nur Mod und Stimmen-Module; normale Effekte dort **ausgegraut und überbrückt** (Zustand wird beim Bauen aus der Reihenfolge berechnet, der Ein/Aus-Schalter bleibt unberührt). Keine Zustandszeilen, keine Klammern, keine Effekte pro Stimme.
- **Noten-Effekte am Mod:** Schalter „Arp wirkt auf beide / nur Carrier / nur Modulator". Verschiedene Noten für Modulator und Carrier: alle Modulator-Stimmen werden zu einem Signal gemischt, das jede Carrier-Stimme hört; gleiche Noten: Stimme für Stimme.
- **Technik:** Spuren-Bus pro Kanal (eine Spur je Stimme: Audio, Phase, Vermerke wie Taste, Anschlag, gedrückt), fest angelegt beim Bauen der Engine; ein Thread pro Kanal, keine Locks, keine Allokation im Audio-Thread (`tests/rt_alloc.rs` wird erweitert). Die Engine löst die Reihenfolge beim Bauen in feste Regeln auf (`generators::build`, `process_rack`, `Instrument` bekommt optionale Bus-Methoden). Unison-Kopien einer Stimme werden vor dem Bus zu einem Signal gemischt.
- **CPU:** Man bezahlt nur, was im Rack steht (Schätzung, nicht gemessen: bei gleichem Funktionsumfang 5 bis 20 % mehr als der GM Synth, bei kleinem Rack deutlich weniger). Stimmen- und Unison-Obergrenzen kommen aus dem Worst-Case-Test.
- **Später, nicht jetzt:** „Stimme klingt noch nach" im Bus (kurzes Stimmen-Delay), Stimmen-Varianten von Distortion und Delay, Warp-Modi im Osc. Reverb pro Stimme ist nicht vorgesehen.
- **Paket A verworfen** (Balance, FM/Ring im GM Synth): zwei lokale Commits `2227cd6`, `41ec320` auf dem lokalen Branch `claude/gmsynth-modulation-1796410004`, nicht gepusht. Erkenntnisse für den neuen Osc: Equal-Power-Balance (`cos`/`sin`), FM/Ring ohne direkt hörbaren Modulator, weicher Übergang statt harter Schwelle bei Osc.-Mod.


## 0. (ZURÜCKGESTELLT, siehe A) Als Nächstes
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
- **Playlist, Transport, Köpfe, Klavierfarben, Drum-Hüllkurve, Snake neu** (25.12., großer Build, wartet auf den Handy-Test).
- **Audio-Editor: WARP und SLICE** (22.12., Build 4, wartet auf den Handy-Test): Warp-Marker mit Lupe, Tighten, Swing, Modi; Slices mit eigenen Reglern, Umsortieren, Dice, To Clips, To Pads; Fade-Griffe; große Felder unter der Transportbar.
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

## 4. Automation (P-Locks sind entfernt, siehe Ideenfriedhof)
**Offen**
- Snake-Map-Knopf und Lane abschalten; der Knob zeigt unter Snake-Modulation keine Bewegung.

**Erledigt**
- Automation-Aufnahme (Touch/Latch/Write, ein Clip je Parameter, Gleiten zurück, Take über mehrere Clips wird ein Clip), gehaltener Regler spielt allein, kein Sprung beim Anfassen, A-Knopf klappt Lanes auf/zu, Combine für Automation-Clips (12.12.).
- Zeichenmodus im Automations-Editor (Punkte/Zeichnen, glatt/Stufen).
- (P-Locks Stufe 1 im Piano Roll: gebaut und wieder entfernt, 10.12.)

**Gestrichen (Besitzer, 12.12.)**
- Automation im MIDI-Clip-Editor ansehen/bearbeiten (Ghost-Noten, Lane-Tabs), Automation am MIDI-Clip befestigen, Kurve direkt in der Timeline bearbeiten, „Automation im Piano Roll zeichnen“.

## 5. Routing, Rack und Sequencing
**Offen**
- **Rack-Zweige** (L, C1): Instrument plus eigene Effektkette, eigene Note-Quelle je Zweig; Skizze vorher abstimmen.
- **Drum-Sends** (M, C2): Drum-Rack-Sequenzen an Synths per MIDI-Sends.
- **Modulares Rack** (L): steht seit 4.12. als **Aktueller Plan** ganz oben (Abschnitt A).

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
- **Eigene Identität (Besitzer, 27.12.; dran, wenn die Modernisierung komplett durch ist):** sauber vom ursprünglichen Projekt (`daijro/honeydew`) abgrenzen, alles korrekt
  nach GPL-3.0. Eigener Name, eigenes Symbol, eigene Texte und Farben, eigene Android-App-ID (dann eine neue App neben der alten: vorher Songs und Einstellungen
  mitnehmen!), eigener Update-Weg statt des Upstream-Links. Bleiben muss: Lizenz GPL-3.0-or-later, alle Copyright-Hinweise und `THIRD_PARTY_NOTICES.md`, Sound-Credits,
  gut sichtbar „basiert auf Honeydew von daijro“, Hinweis auf eigene Änderungen und Link zum vollständigen Quellcode. Vorher: Namen auf Verwechslung prüfen, keine
  FL-Studio-Bezüge in der Werbung, Vorschläge für Namen und Symbole als Bilder.
  Dabei auch aufräumen: Java-Teil der alten App-Updates (`installApk`, `HoneydewUpdate`, Recht zum Installieren von Apps); die Sound-Bibliothek kommt noch aus den Releases von `daijro/honeydew`.
- Vor einer Veröffentlichung: GPL-Pflichten, Name/Branding prüfen (siehe `CLAUDE.md`), FL-Mobile-Kompatibilität der Songs prüfen.
- Später: **Desktop-/DeX-Modus** (L, E1): Tastenkürzel, Hover, Mausrad, Rechtsklick-Menüs, dichtere Skalierung.

## 9. Ideen (Parkplatz, keine Zusage und kein Termin)
Hier landen Gedanken, die nicht auf der Roadmap stehen sollen, aber nicht verloren gehen dürfen. Neue Einträge: Datum, ein Satz, Herkunft.
- **Ideenfriedhof: P-Lock-System** (gebaut 27.11. bis 8.12., entfernt 10.12., Besitzerentscheid: „alles ist Automation“). Es hatte drei Schichten: (1) Piano Roll: Lock-Lane mit drei Tabs, Lock-Menü Modul → Parameter, Locks folgen Noten (Kopieren, Verschieben, Teilen), Datenmodell `Lock` im Clip, Chunk `HDLk`, Engine `audio_engine/locks.rs`; (2) Drum-/Step-Sequencer: Lock-Lane mit Tabs, Drum-Hits mit Locks in der Engine; (3) Step-Pads: 4×4-Pad-Panel, Halten eines Steps und Knob drehen, CLEAR, SHIFT, dynamische Lock-Tabs. Fundort des letzten Standes: Commit `54521d8` (Branch `claude/rack-architektur-1796416907`); zurückholen: `git show 54521d8` ansehen oder per `git revert` dieses Rückbaus. Lehre: Der Lock hing am Step/an der Note, Automation hängt an der Zeit; zwei Systeme für dasselbe machten die App unübersichtlich und hielten den Regler beim Halten auf allen Steps hörbar. Die Ideen daraus (Step halten und Regler drehen schreibt Automation, Pad-Panel mit Sample-Namen) können später in die Automation einfließen.
- **Sample-Browser-Umbau** (M bis L, zurückgestellt 1.12., Besitzer denkt noch darüber nach): **Kategorien-Leiste** oben im Theme; **automatischer Index** (neue User-Samples werden selbst eingeordnet; Cache im Nutzerordner, Neu-Einlesen bei Änderungen). Grundlage: `ui/preset_picker.rs`, `ui/views/sample_picker.rs` (`show_browser`), `ui/search_bar.rs` (Suche und Walk), `ui/file_drag.rs`. Dazu die Projekt-Sample-Crate (unten).
- **Clips manuell einfärben** (S, D1, zurückgestellt 1.12.).
- **Snake** (L, MDD Snake aus Ableton als Notiz-Effekt, zurückgestellt 30.11.): Stufe 1 Noten/Gates/Velocities, Stufe 2 „Custom" als Modulation auf Parameter nachfolgender Module. Entwurf: neuer Notiz-Effekt (Id aus Honeydews eigenem Bereich, die Bereichsprüfungen `47..=51` erweitern), Parametertabelle (4 Seiten × 16 Schritte plus Direction, Speed, Steps, Shift, Shape, Fundamental, Scale), Grundlage Arpeggiator (`crates/audio/src/note_effects.rs`, `src/panels/fx/arpeggiator.rs`) und Zielwahl des Modulators (`audio_engine/modulation.rs`). **Später (Besitzer, 11.12.): einzelne Lanes des Snake abschaltbar** (nicht benutzte Lanes deaktivieren, wie bei Redjets und anderen Notiz-Effekten); Ziele des Snake künftig per blinkendem Map-Knopf wählen (wie beim MSEG).
- **Slicer-Erweiterungen** (1.12., aus der Funktionsliste nach dem Umbau, keine Zusage): **Griffe für Fades und Kürzungen** direkt im Wellenform-Fenster ziehen; **Choke-Gruppen** (ein Slice schneidet andere ab); **Filter je Slice** (Tief-/Hochpass, braucht neue DSP); **Marker live setzen** (per Knopf an der Playhead-Stelle, während das Sample läuft); **Einstellungen kopieren/einfügen** (Slice auf Slice oder auf alle); **Loop-Crossfade** im Loop-Modus; **Warp/Tempo-Sync** (Time-Stretch ans Song-Tempo, großer Umbau der Audio-Engine); **Mischen und Umsortieren** der Slices; **Export** als einzelne Samples oder Drum-Kit.
- **Schrittlänge pro Pad im Drum-Sequencer** (Polymeter im Step-Sequencer, 30.11.): wurde gebaut und wieder zurückgebaut (Griff ließ sich nicht ziehen, Bedienung umständlich). Der Weg wäre ein neues, einfacheres Konzept; die Datenfelder und der Engine-Teil waren fertig und getestet (Git-Verlauf, Commit `645b7a7`).
- **Rack-Scrollleiste mit Einrasten** (D5): als Griff gebaut, dann entfernt (schwer zu greifen, verstellte Knobs). Neu denkbar als ruhige Randleiste.
- **Zweiter Finger bedient die Oberfläche, während der erste zieht** (J): geht mit egui nicht allgemein; nur pro Widget möglich (die Transportleiste wurde probiert und entfernt, nicht gewünscht).
- **Level per Halte-Geste im zugeklappten Track-Kopf, Mute-Schalter dort**: probiert, störte das Verschieben der Tracks; entfernt.
- **UI-Idee: Projekt-Sample-Crate** (30.11., Besitzer): ein Symbol am rechten Rand einer Sample-Zeile markiert das Sample; pro Projekt eine Crate (im Song gespeichert, Pfade, fehlende Dateien ausgegraut) mit **Mini-Browser** nur für die markierten Samples, mit Vorhören und Drag and Drop; erreichbar als **dritter Punkt im Insert-Menü einer Audiospur** (neben „New Clip" und „Paste", `ui/insert.rs`), später auch als Reiter im Sample-Browser oder aus dem Slicer. Beachten: die Griffzone der Scroll-Leiste liegt am rechten Rand der Liste; beim ZIP-Export entscheiden, ob Crate-Samples mitgehen. Der Besitzer will zuerst den normalen Browser optimieren.

### Modul "SHARD" (Entwurf vom 22.12., wartet auf „so bauen“)
Ring-Puffer-Slicer mit Effekt-Rampen pro Slice, Generator und Pattern-Slots. Bilder in `prototypes/shard/`, offene Fragen in `FORK_STATUS.md`.

### Synth "FLUX" (Entwurf vom 22.12., wartet auf „so bauen“)
Morph-Synth mit Zieh-Modulation, XY-Pads und Klang-Landkarte. Bilder, Funktionsweise und Stufen in `prototypes/flux/README.md`.

### Modul "Wavetable Osc" – Beschlüsse (Besitzer, 4.12.)
- Klangquelle: **eine Welle mit Position** (wie Serum), keine A/B-Mischung.
- Stimmung: Oktave, Halbton, Feinstimmung; Start-Phase / Key-Sync; **Phase-Random-Knob: ganz heruntergedreht = immer gleiche Phase**.
- Unison: Anzahl + Verstimmung + Stereo (Kopien werden pro Stimme zu einem Signal summiert).
- Oberfläche: Wavetable-Auswahl als Liste, Pegel-Regler im Osc. Orientierung am **Serum-Oszillator** (Screenshot folgt vom Besitzer).
  Wavetable-Anzeige oben links im Modul, größer als bisher (ein Osc weniger auf dem Panel), Bedienelemente darunter und rechts daneben,
  Knob-Größe wie bisher, Rest Schritt für Schritt. Anzeige wie bei Serum: hochauflösend, schräg von oben (3D-Wellenstapel) mit Rahmen.
- Offen: Screenshot abwarten, dann Layout und Anzeige abstimmen; danach bauen.
- **Abgestimmt nach Serum-Screenshot (4.12.):** Kopfzeile (Ein/Aus, Name) + Tabellen-Zeile mit Liste und Pfeilen; OCT/SEM/FIN (ohne CRS);
  Unterleiste mit Phase + RAND; Knobs Unison, Detune, Blend, Pan, Level, WT POS; **2 Warp-Slots wie Serum** mit Modi **Sync, Bend+/-, PWM** (weitere später);
  **3D-Anzeige gleich wie Serum**; **Klang + Oberfläche in einem Build**, kleine Commits, Zwischenstände, nur ein Push am Ende.
- **Stand 5.12.:** Wavetable Osc läuft (Engine, Tests, Karte mit 3D-Anzeige, Tabellen-Menü in der Anzeige, ein Warp-Slot sichtbar, zweiter nur in der Engine).
  Besitzer ist unsicher, ob der neue Weg (modulares Rack) sich lohnt. **Entscheidung (5.12.): Osc mit 1–2 Screenshot-Runden auf guten Stand bringen, dann entscheiden**,
  ob Mod-Modul und Rack-Konzept weiterverfolgt werden oder zurück zum GM Synth. Bis dahin kein Mod-Modul.

### Nächster Build (abgestimmt 13.12., noch nicht gebaut)
- **Gestrichen (Besitzer):** „Sting-Pattern als Clip speichern“ und Trance-Gate-Presets.
- **Neu:** Gleitende Animationen appweit etwas beschleunigen (kürzere Dauern, einheitlich).
- **Neu:** Scrubber im Sting in der Kanalfarbe (statt fester Akzentfarbe).
- Weiter offen: OTT-Presets prüfen, Projekt-Sample-Crate, Dualfilter-/Wavetable-Visualiser, Branch-Aufräumen, `STAENDE.md` (bewährt: `42ec84a`; Sting/Delay-Build `22002db`, Lauf 49164850275).

### Sting-Perfektionsbuild (Plan, Feedback Tag 14.12., noch nicht gebaut; weiteres Feedback folgt)
- **Slides schöner:** geschwungene, verjüngte Linie statt eckiger Strecke; Noten laufen sichtbar ineinander über.
- **Modulationspunkt:** der Mod-Ring der LFO-Ziele bekommt den Live-Punkt (der Engine-Wert des LFO geht über die Analyse an die Karte, `Modulation.now`).
- **Expand-Animation app-weit:** Inhalt bleibt während der Höhenanimation sichtbar (`shown` in `ui/rack.rs` blendet ihn bisher aus), Feder mit leichtem Überschwingen (Material-3-expressive-Gefühl), Inhalt wird auf die Kartenhöhe geclippt.
- **FILL:** sichtbar machen (Knopf leuchtet bis zum Fill-Takt, Marker in der Roll) und den Fill hörbarer machen.
- **Automation:** alle Sting-Parameter und alle Scrubber automatisierbar (Scrubber ins Automations-Menü).
- Optional: Ratchet-Reihe unter TIE (selbst wählen, welche Steps ratschen).

### Sting FX-Umbau (Besitzer, Tag 14, 18.12.) – gebaut im Build nach `d6a3000`
- 4 Plätze für 4 Kategorien (Drive, Resonator, Shift, Space; Stapeln erlaubt): erster Scrubber je Zeile wählt die Kategorie, Reihenfolge = Platzfolge. Eigener FX-LFO (17 Ziele, alle FX-Knobs), SOUND-LFO mit WAVE als Ziel. Drive: LP/HP als zwei Knobs (je 0 % außen). **Creative wurde auf Wunsch des Besitzers (Tag 14) wieder entfernt** (klang schlecht); der Code ist vollständig entfernt. Eingeklappt (EXPAND aus) sind SOUND und FX so niedrig wie SEQ und zeigen nur Makro-Knobs.
- **Danach (übernächster Build): Track-Gruppen wie in Logic Pro** (Entwurf als PNG schon abgesprochen): Gruppen-Kopfzeile mit Name, Einklapp-Pfeil und Submix-Regler; Tracks einer Gruppe stehen immer zusammen (Klammer in der Gruppenfarbe); Track zwischen zwei Gruppen-Tracks ziehen = in die Gruppe; Lang-Drücken → „Zur Gruppe hinzufügen“ (Track rutscht an die Gruppe). **Lang-Drücken-Menü aufräumen** (Abschnitte Track / Gruppe / Channel / Ansicht, Löschen rot und unten im Abschnitt) und **„Ausgeblendete anzeigen“** ergänzen (heute gibt es „Hide track“, aber keinen Weg alle zurückzuholen; `src/ui/track_menu.rs`).
- **Ideen-Parkplatz (eingefroren):** Crossfader/Morph A↔B im Sting (LOG-A/LOG-B-Fader, bei diskreten Parametern Doppel-Render mit Überblendung), Sound pro Pattern, weitere SEQ-Tricks, Granular-Oszillator, Wobble-Erweiterungen. **Verworfen (Besitzer):** WAVE-Sweet-Spots, Änderungen an der Resonanz.
- **Weitere Creative-Ideen (noch nicht gebaut):** Freeze, Tape-Stop, Reverse-Hall, Shimmer, Octaver, Tilt-EQ, Stereobreite, Auto-Pan.

