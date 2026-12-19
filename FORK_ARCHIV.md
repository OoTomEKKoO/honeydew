# FORK_ARCHIV.md – Erledigtes und Überholtes (Honeydew-Fork)

Verlauf der ersten vier Tage, aus `FORK_STATUS.md` ausgelagert, damit diese Datei kurz bleibt. **Nur bei Bedarf lesen**
(zum Beispiel wenn man wissen will, warum etwas so gebaut wurde). Alles hier ist erledigt oder durch spätere Entscheidungen
überholt; maßgeblich sind `CLAUDE.md`, `FORK_STATUS.md` und der Code. Zeitangaben wie „lokal, noch nicht gebaut" in den
Überschriften sind historisch: **alles in diesem Archiv ist gebaut** (bis Commit `748ffc6`).

## 3. Erledigt (alles im GM Synth, auf dem Handy getestet, soweit nicht anders vermerkt)

- **Zusatzfilter EXTRA** (Off/BP/Notch/Comb) – `crates/audio/src/gmsynth.rs` (`FILTER_EXTRA` 16300, `ladder`, `CombLines`).
- **FM RANGE** x1/x4/x8/x16 (`FM_RANGE` 32100, x1 = Original) – der Besitzer bestätigt: bringt hörbar etwas (Serum-artig körniger).
  Das „FM" des GM Synth ist Phasenmodulation (A bei φ_A + (B+1)·m·scale gelesen).
- **Speicherung kompatibel:** Zusatzeinstellungen im CSTM-Blob **hinter** den ersten 20 Bytes, nur wenn benutzt (`panels/cstm.rs`
  `GMSYNTH`, `grow()`); Songs ohne sie bleiben byte-gleich. *Ungeprüft:* ob FL Studio Mobile Songs mit eingeschaltetem
  EXTRA/FM RANGE fehlerfrei öffnet.
- **Zwei Tab-Leisten / zwei Seiten gleichzeitig** im Hochformat (`PartKind::Pager`, `build::pager`,
  `PanelState::{tab, tab2, dual_tabs, pick_tab}`, untere Leiste = Control-ID `LOWER_TABS` 1, Karte 18 U `GMSYNTH_PORTRAIT`,
  eine Seite 11 U `GMSYNTH_SINGLE`, Umschalter „One page"/„Two pages" im ≡-Menü der Karte, **nur pro Sitzung**, nicht gespeichert).
  Tab-Reihenfolge: **LEVEL, OSC, MOD, FILTER, EG, LFO, VOICES, FX** (Seitenindex 0..7).
- **Tabs auch mit zweitem Finger** (während eine Taste gehalten wird): `widgets/list.rs` `item_list_index` (Muster Issue #68).
- **Alle Slider im GM Synth sind Knobs.** Kompakte Menüs (`Leaf::compact`, `paint_compact` in `widgets/spinner.rs`: einzeilig,
  sonst Beschriftung über dem Wert, nie überlappend), `text_toggle` für KBD/VEL/MONO/AUTO, Menüs/Schalter in einer **Spalte am
  rechten Rand** (`with_side`), Knobs unten, Anzeigen oben (`picture`, `knobs`, `page`, `line` in `gm_synth.rs`).
- **Oszillator-Anzeigen** (OSC-Seite, A und B nebeneinander): Auswahlfeld per Tippen auf die Anzeige (`widgets::tap_picker`,
  Spinner mit `.draw`), ganzer Zyklus mit seitlichem Rand, pixelfein, A zeigt Ring/FM/Sync-Modulation (`curve_a`, B um die
  Mitte des A-Zyklus gelesen), B mit PHASE B, BALANCE als Deckkraft/Vorzeichen.
- **Filter-Anzeige** (FILTER-Seite): Frequenzgang log 20 Hz–20 kHz, −30…+24 dB, Cutoff-Linie und Resonanz-Ring, **Ziehen setzt
  CUTOFF (x) und RES (y)** (`gmsynth::filter_response`, per Zeitbereichstest gegen den echten Filter geprüft, auch mit Resonanz).
- **Envelope-Anzeigen** auf LEVEL, EG, MOD (`gmsynth::envelope_preview`: echte Exponentialkurven stufenweise, Breite je Stufe
  logarithmisch nach Zeit, echte Zeiten als Beschriftung, gegen die echte `Envelope` geprüft) und **LFO-Anzeige** (`lfo_preview`),
  nur Anzeigen. *Letzter Test steht aus:* bewegt sich die Envelope-Anzeige sichtbar mit den Knöpfen (war einmal zu starr).
- **Dunkle Popup-Menüs** (`ui/popup.rs`: `menuFill`-Panel, Labels `label_ink`, aktueller Eintrag `background`-Balken).
- **Farbsystem v1** (`theme::Accent`, `Ink::Accent`, `build::tint`): Osc gelb, Mod orange, Filter cyan, Level blau, Envelope grün,
  LFO violett, FX magenta; VOICES Kanalfarbe. Färbt Knob-Bogen/-Zahl, Menüwerte, Kurven. Kontrasttest. *Meinung des Besitzers steht aus.*
- Infrastruktur: Android-Debug-Workflow (`android-debug.yml`, mit optionalem `ref`), Windows/macOS-CI nur manuell, GPL-Merkzettel,
  Fork öffentlich, Commits als „Claude" ohne E-Mail, Link zur Sitzung in den Commit-Texten (Besitzer ok damit).

## 3b. Gebaut (Tag 2): Spektrum, bewegter Filter, LFO-Notenwerte (in APK `92b3eb3`)

- Kleine Korrekturen aus dem Feedback zur APK `3587d86`: (1) Envelope-Anzeige: eine Stufe mit der Zeit 0 ist jetzt senkrecht
  (`env_weight` ab 0, feste Gesamtbreite, danach flache Linie), Breite folgt der Zeit; (2) OSC-Anzeige: bei langsamem B öffnet
  sich das Fenster auf bis zu 4 Zyklen von A (`curve_a`, `MAX_A_CYCLES`), weil ein tiefer Modulator über viele Zyklen läuft
  (Ursache für „kaum Einfluss": ein Zyklus sah fast unmoduliert aus); (3) LFO-Seitenspalte: Menüs oben, AMOUNT-Knopf unten.
- **Punkt A erledigt:** `Instrument::analysis()`, `InstrumentModule::analysis`, `audio_engine/mod.rs` `analysis()` liefert für
  Instrumente; `crates/audio/src/spectrum.rs` (`SpectrumProbe`, FFT 4096, 64 Bänder, allokationsfrei); GM Synth meldet
  `LIVE_LFO`, `LIVE_PHASE`, Spektrum (`LIVE_BANDS`); Filter-Anzeige zeichnet das Spektrum hinter der Antwortkurve, LFO-Anzeige
  einen laufenden Punkt (`panels::live_analysis`, sichtbar `pub(crate)`).
- **Punkt B erledigt:** LFO-Modi (`LFO_MODE` 65100: Shape/S&H/Note, `LFO_LOW` 65200, `LFO_HIGH` 65300) im CSTM-Blob ab Byte 28
  (`grow()` füllt Lücken mit Standardwerten), Engine in `gmsynth.rs` (globaler LFO: S&H neuer Wert bei jedem Zyklus, Note neuer
  Wert bei jeder Note), LFO-Seite mit MODE-Menü und LOW/HIGH-Knöpfen (nur bei Zufallsmodi sichtbar), Anzeige mit Band und Stufen.
  *Noch nicht gebaut:* Sync-Modi über das vorhandene tempo-synchrone RATE hinaus (freie Hz-Rate), LFO pro Stimme.

## 3c. Feedback zur APK `a053c5b` und Umsetzung (erledigt, in APK `92b3eb3`)

- LFO-Seite: AMOUNT-Knopf winzig -> AMOUNT steht jetzt in der Knopfreihe unten (mit KEY, LOW, HIGH), die Seitenspalte hat 5 Menüs
  (MODE, SHAPE, DEST, RATE, SYNC) bei ~1.1 U Höhe (Abstand der Seitenspalte 0.06 U).
- Spektrum feiner und reaktiver: `spectrum.rs` FFT 2048, Hop 512, 96 Bänder, schnellere Glättung, schmale Bänder interpoliert;
  Anzeige als einzelne Balken mit hellerer Kappe (`filter_display`), Neuzeichnen alle 16 ms (`live_analysis_fast`).
- Filter bewegt sich mit der Modulation: `LIVE_CUTOFF` (mittlerer echter Cutoff der klingenden Stimmen inkl. Envelope, LFO,
  KBD), zweite, hellere Kurve und Linie in der Anzeige; die Kurve des Knopfwerts bleibt als Referenz.
- Envelope-Beschriftung überlappte bei kurzen Zeiten -> eine Zeile „A … D … S …% R …".
- LFO-Rate: neues Menü SYNC (`LFO_SYNC` 65400: Orig., 1/32, 1/16T, 1/16, 1/8T, 1/16., 1/8, 1/4T, 1/8., 1/4, 1/2, 1 Bar, 2/4/8 Bars;
  `Orig.` = das bisherige RATE-Menü, dessen Stufen in Viertelschlägen beschriftet waren: „1/4" = ein Viertelschlag = 1/16)
  und Schalter KEY (`LFO_KEYSYNC` 65500: jede Note startet den LFO-Zyklus neu, auch beim laufenden Song). CSTM-Felder ab Byte 40/44.

> Regel seit Tag 3: Pushen und Bauen ist erlaubt. Nach Feedback einmal den Plan abstimmen, dann bis zur APK durchziehen.

## 3d. Mod-Matrix (Tag 3, erledigt, in APK `9115dd9`)

- Engine (`crates/audio/src/gmsynth.rs`): 4 freie Routen (Quelle LFO oder EG, Ziel aus 17 weichen Reglern, Betrag
  bipolar, Mitte = 0). Die Routen wirken auf eine Kopie der Parameter pro 32-Sample-Block (keine Speicher-Allokation,
  kaum CPU). Der EG liefert den Wert der neuesten klingenden Stimme. Die alten Einzelziele (`LFO Dest`, `EG Dest`) bleiben.
- Datei: 12 neue CSTM-Felder ab Byte 48 (`MOD_BASE` 66000), nur geschrieben, wenn benutzt (alte Songs unverändert).
- Oberfläche: neue Seite MATRIX (nach LFO) mit 4 Zeilen FROM / TO / AMOUNT. Prototyp.
- Schritt 2 (gebaut, Tests grün): Modulationsring am Regler (Bogen in LFO-/EG-Farbe vom Reglerwert um den Betrag,
  `widgets/knob.rs`), Inspektor per Langdruck → "Modulate…" (`src/panels/modulation.rs`: Quelle Off/LFO/EG, Betrag
  bipolar, Fertig), und DRIVE-Regler auf der FILTER-Seite (CSTM `FILTER DRIVE`, Byte 96, Einstellung 16400; Verstärkung
  vor dem Filter, Ausgang gibt die Wurzel zurück). Der Ring zeigt die Reichweite, bewegt sich noch nicht live mit der
  Modulation (Live-Punkt wäre der nächste Schritt).
- Noch offen: Live-Punkt am Ring, EG-Quelle pro Stimme, mehr Quellen/Ziele, Charakter-Modi des Filters, P-Locks.

## 3e. Parameter-Locks, Stufe 1 (gebaut, Tests grün)

- Modell: `Lock { tick, key, target, value }` je Noten-Clip (`ClipFileState.locks`), Datei: Honeydew-Chunk `HDLk`
  (20-Byte-Einträge), nur geschrieben wenn benutzt; FL Studio Mobile überspringt ihn. Kollaborations-Liste kennt das Feld.
- Wiedergabe (`src/audio_engine/locks.rs`): je gelockter Note zwei geplante Parameter-Schreibungen: Wert beim Notenstart,
  gespeicherter Reglerwert beim Notenende. Nur Noten-Lanes, nur Instrument-Parameter (nicht Kanalregler, keine Drum-Hits).
  Grenzen: überlappende Noten geben den Parameter beim Ende der ersten zurück; ein automatisierter Parameter fällt am
  Notenende auf den gespeicherten Wert, nicht auf die Automation.
- Bedienung: Piano Roll, Grafikstreifen, dritter Eintrag **Lock**. Kopfzeile antippen → Parameterliste des Instruments
  (nur Regler, keine Menüs) und "Clear locks". Mit dem Finger über Noten malen setzt deren Lock-Wert; Noten ohne Lock zeigen
  eine dünne Linie auf dem Reglerwert. Ein Malzug ist ein Undo-Schritt.
- Noch offen: Locks folgen verschobenen/kopierten Noten (bisher bleibt der Lock an Zeit+Taste; Verschieben löst ihn von
  der Note), Drum-Editor/Step-Sequencer, Kanalregler, mehrere Parameter gleichzeitig sichtbar, Wert-Anzeige beim Malen.

## 3f. Feedback zur APK `45d52a7` und Umsetzung (Tag 3, gebaut, Tests grün)

- Filteranzeige: die senkrechte Hilfslinie läuft nicht mehr mit, die bewegte Kurve behält die Filterfarbe.
- DRIVE: deutlich stärker (Eingangsverstärkung bis 30x in einen weichen Clip vor dem Filter, Ausgang gibt Pegel zurück).
- MATRIX: Ziel-Menü hat "Off" als erstes Element (Dateiwerte der Test-APK verschieben sich um eins), Routen als 2x2-Raster mit
  großen AMOUNT-Reglern.
- Modulate-Panel im Dialog-Design (wie Fine tune): Quelle als drei solide Buttons, bipolarer Slider, Wert als Text; Tipp auf den
  Wert öffnet das Eingabefeld (Tastatur) für Prozent; "Done" schließt.
- Doppeltipp zum Zurücksetzen funktioniert auch mit zweitem Finger, während der erste eine Taste hält (`other_finger`).
- P-Locks: Locks werden vor den Noten geplant, damit der Wert springt statt zu gleiten; Header mit drei soliden Tabs
  (Parametername zentriert, zweiter Tipp auf den gewählten Tab öffnet die Liste), Lane im Look des Drum-Editors (Balken über
  der Note; mittig startende Balken für Pan/Pitch-artige Parameter).

## 3g. Später auf der Liste: Trance Delay aufwerten

Wunsch des Besitzers (Tag 3): Das Trance Delay ordentlich aufpimpen. Sehr wichtig: Timing in **3/16** (dotted eighth bzw.
drei Sechzehntel), außerdem eine übersichtlichere, modernere Oberfläche im eigenen Farbthema. Erst nach den P-Locks.

## 3h. Stand Ende Tag 3 (APK `9ef5e41`, Build erfolgreich, 76 Test-Gruppen grün)

Fertig und zum Testen auf dem Handy: Mod-Matrix (4 Routen, Off-Ziel), Modulationsring, Modulate-Dialog (Tipp auf Wert =
Tastatur), Filter-DRIVE, P-Locks im Piano Roll (3 Tabs, Drum-Editor-Look, Wert springt), Doppeltipp-Reset mit zweitem Finger,
**Wavetable-Oszillatoren** (`crates/audio/src/wavetable.rs`, `wavetable_factory.rs`; 12 Werks-Tabellen, POS A/B als Parameter 75/76,
3D-Vorschau `ridge` in `panels/inst/gm_synth.rs`, Matrix-Ziele Table Pos A/B).

Nächste Schritte (Reihenfolge nach Feedback des Besitzers):
1. Feedback zur Wavetable-APK abwarten (3D-Ansicht lesbar? Morphen glatt? 7 Regler auf OSC-Seite noch bedienbar?).
2. **WAV-Import für Wavetables** (Dateiauswahl wie 3x-Osc-Custom-Welle, Daten im Song speichern; vorher mit Fragen-Panel klären).
3. **P-Locks**: Locks folgen verschobenen/kopierten Noten; Drum-Editor/Step-Sequencer; Kanalregler; Wert-Anzeige beim Malen.
4. Modulationsring: Live-Punkt; EG-Quelle pro Stimme.
5. Filter-Charakter-Modi (nach DRIVE-Feedback).
6. **Trance Delay** aufwerten (3/16-Timing, moderne UI im Farbthema), siehe 3g.
7. Upstream-Check (`daijro/honeydew`) vor größeren Vorhaben, Änderungen gezielt übernehmen.

## 3i. Design im Stil moderner Wavetable-Synths (Tag 4, Schritt 1, erledigt, Feinschliff in APK `7162300`)

Auftrag des Besitzers (Referenz: Pigments-Screenshot): die ganze App soll diesem Design folgen: dunkle Tastatur, neu gestaltete
Regler. Entscheidungen: Umfang "Theme + Regler + Keyboard", Regler-Look nur im neuen Theme (Theme-Schalter), Build erst nach dem
Wavetable-Test des Besitzers; inzwischen gebaut. Regler-Stil seit Tag 4 (Nachmittag): massiver Körper, Wert nur in der Drag-Blase (siehe 3k).

- Neues Built-in-Theme **Graphite** (Nr. 9): dunkle Graphit-Flächen (`#17181B` bis `#33373D`) mit **unserer üblichen Akzentfarbe**
  (nur Farben und Zeichenstil, kein Layout), dunkle Tastatur (weiß `#8B9097`, schwarz `#15171A`, gedrückte Tasten in der Kanalfarbe)
  mit leichtem 3D-Schatten (`keyShadow`: Verlauf auf den Tasten, Schatten der schwarzen auf den weißen), `knobArc` an.
- Neuer Theme-Schalter `knobArc` (`ThemeOptions.knob_arc`, JSON `knobArc`, Standard aus): Regler als dünner Wertebogen um einen
  dunklen Körper mit hellem Zeiger statt des klassischen Rings (`ui/widgets/knob.rs`, `paint_arc_knob`). Bogen vom Ruhepunkt
  (unipolar: Anfang, bipolar: Mitte) zum Wert in der Kanal-/Akzentfarbe, Spur dunkel; der Modulationsring liegt außerhalb.
  Gilt für Regler, Strip-Regler und Graph-Regler (alle laufen durch `dial`). Eigene Themes können `"knobArc": true` setzen.
- Offen für die nächsten Design-Schritte (vom Besitzer noch nicht beauftragt): abgerundete Karten mit dünnem Rand, Titelzeilen in
  Großbuchstaben mit Akzent, Tabs mit farbiger Unterlinie, Wert unter dem Regler statt im Ring, Modulationsquellen-Leiste.

## 3j. Korrekturen nach dem Wavetable-Test (Tag 4)

- Knistern beim schnellen Durchsweepen: Die Position sprang pro Steuerblock/UI-Bild. Jetzt gleitet sie je Stimme über etwa 4 ms
  (`POSITION_SMOOTHING`, ein neuer Ton startet direkt auf der Position). Test `a_jumping_table_position_glides_instead_of_clicking`.
- "Modulation hängt nach": Die Matrix schaltet sauber ab (Test für alle 19 Ziele, CSTM-Speichern an/aus getestet). Wahrscheinlicher
  Grund: die **LFO-Seite hat ihre eigene feste Route** (DEST und AMOUNT), die mit allen Matrix-Routen aus weiterläuft. Das Modulate-
  Fenster nennt sie jetzt ("The LFO page also drives this knob (+40 %)"). Falls es weiter auftritt: genauen Ablauf erfragen.

## 3k. Regler im Bogen-Stil überarbeitet (Tag 4, Nachmittag, lokal, noch nicht gebaut)

Rückmeldung: der weiße Strich überdeckte manchmal die Zahl; der Wert muss nicht in der Mitte stehen, im Original steht er in einer
kleinen abgerundeten Blase am Finger (Honeydew #171, `widgets/bubble.rs`). Umsetzung: Der Bogen-Regler hat einen massiven Körper
(`menu_fill` mit weichem Licht von oben und dunklem Rand, Zeiger kurz und rund, Wertebogen außen) und zeigt **keinen Wert auf dem Regler**
mehr; beim Ziehen zeigt die vorhandene Blase den Wert (Einstellung "Show value while dragging" gilt). Klassische Regler unverändert.
Aufgeräumt: `PanelState.inspect` ohne ungenutzte Position, `page_lfo_on` durch `page_range` ersetzt (Hinweis für LFO- und EG-Seite).

## 3l. Paket 6, Teil 1: Design-Feinschliff nach dem Screenshot (Tag 4, Nachmittag, lokal gebaut, noch nicht als APK)

Rückmeldung zum Screenshot der APK `f9471bc` und Umsetzung:
- **Festhängende Spektrum-Bänder in den Höhen**: eigener Fehler. Die Live-Werte der Regler-Ringe liegen im selben Datenblock direkt hinter den 96
  Bändern, die Filteranzeige zeichnete sie als zusätzliche Balken. Jetzt `gmsynth::live_bands` (genau die Bänder), Test dagegen.
- **OSC-Seite**: POS A und POS B stehen unter ihrem Oszillator-Bild, darunter die fünf übrigen Regler.
- **Tastatur** (Graphite): Tasten einzeln abgerundet (untere Ecken) mit schmalem Spalt dazwischen (0,09 U), ohne den hellen Rand/Fuß der Tasten.
- **Tabs**: der gewählte Tab zeigt Text und Unterlinie in der Farbe seiner Seite (Level blau, Osc gelb, Mod orange, Filter türkis, EG grün, LFO/Matrix lila,
  Voices blau, FX pink), die anderen blass in der Textfarbe (`ItemList.accents`).
- **Menüs**: neuer Theme-Schalter `roomyMenus` (an in Graphite): abgerundete Ecken, höhere Zeilen (1,6 U), größere Schrift (12 pt, Überschriften 14 pt),
  abgerundete eingerückte Bänder für aktuellen und berührten Eintrag. Gilt für alle Popup-Menüs der App (gemeinsamer Code `ui/popup.rs`); die anderen
  Themes behalten die alten Menüs.
Offen in Paket 6: WAV-Import, Zeichenmodus im Automations-Editor.


## 3m. Paket 6, Teil 2: WAV-Import und Zeichenmodus (Tag 4, Abend)

- **WAV-Import für Wavetables**: Eintrag „Custom“ in der Wellenform-Auswahl, eigene Tabellen liegen im Song (`HDWt`), Engine-Register, Bild und Name im Panel.
- **Zeichenmodus im Automations-Editor**: Schalter oben rechts im Raster (`Points` / `Draw`). Im Zeichenmodus zeichnet auch der Finger eine Kurve statt zu verschieben; zweiter Schalter `Smooth` (glatt, Standard) / `Steps` (Treppe, Schrittweite = Snap-Raster). Ein Strich ersetzt die Punkte darunter und ist ein Undo-Schritt. Logik in `src/song/points.rs` (`drawn`, `thin`), Tests dazu.
- Nächster Schritt: Automation direkt in der Timeline bearbeiten (zunächst nur Punkte).

## 4b. Plan: Parameter-Locks (Elektron-Stil) im Piano-Roll-Grafikstreifen

Stand: nur Plan, noch nichts gebaut. Ausgangslage im Code: `src/ui/graph_lane.rs` zeigt unter dem Raster eine Liste
(`Vel`/`Pan`, `Prop`) und malt eine Eigenschaft der Noten. `Event::Note` (`src/song/lane.rs`) hat nur `velocity`, `pan`,
`slide`. Automationsziele (`AutomationTarget{instance_id,param}`) gibt es schon, aber nur als eigene Lane mit Kurve.

Idee: Ein P-Lock ist ein Wert für einen Modul-Parameter, der nur für eine Note (Schritt) gilt.
1. Bedienung: Im Streifen ein "+"-Eintrag unten in der Liste. Tippen öffnet die Parameterliste des Kanal-Instruments
   (Name aus `src/params`). Der gewählte Parameter wird ein neuer Listeneintrag (Farbe wie sein Modul-Akzent).
2. Wert setzen: wie bei Vel - Balken pro Note mit dem Finger malen oder ziehen. Noten ohne Lock zeigen den
   Basiswert des Reglers als dünne Linie; Lock = gefüllter Balken.
3. Speicherung: neue Liste `locks: Vec<(instance_id, param, value)>` je Note. Kompatibilität: `.flm` kennt das nicht -
   Variante A (empfohlen): in einem eigenen Honeydew-Chunk speichern (unbekannte Chunks bleiben erhalten), Variante B:
   unsichtbare Automation-Lane je Parameter mit Stufen. B ist file-kompatibel, aber unscharf bei überlappenden Noten.
4. Wiedergabe: Der Sequencer setzt beim Notenbeginn den Parameter über die bestehende Parameter-Queue
   (`audio_link`), bei Notenende zurück auf den Basiswert. Erst nur für Parameter, die live änderbar sind (Cutoff usw.).
5. Schritte: (a) Datenmodell + Test, (b) Wiedergabe + Test, (c) UI-Liste mit "+", (d) Malen/Ziehen, (e) Undo über
   `SongEdit::Final`. Jeder Schritt ein Commit; UI-Prototyp (c) zuerst mit dem Handy prüfen.
Erkenntnisse nach Code-Lesen (Tag 3), Entscheidung für den Bau:
- Automations-Lanes (Variante B) liegen als eigene Lanes mit eigenen Clips im Song; Noten und Lock-Werte würden beim
  Verschieben/Kopieren/Loopen von Noten auseinanderlaufen. Das wäre eine Fehlerquelle über die Zeit.
- Besser (Variante A, empfohlen): Locks hängen **an der Note im selben Clip**: `Clip.locks: Vec<Lock>` mit
  `Lock { note_pos, key, target: AutomationTarget, value }`; beim Verschieben/Löschen/Kopieren von Noten werden die Locks
  mitgeführt (ein einziger Ort: die Noten-Bearbeitungsfunktionen). Datei: eigener Honeydew-Chunk im CLIP (ungewohnte
  Chunks bleiben erhalten). Wiedergabe: beim Notenstart setzt der Sequencer den Parameter über denselben Weg wie
  Automation (`set_parameter` im Engine, `src/audio_engine/mod.rs`), nach Notenende zurück auf den Basiswert (oder wie bei
  Drambo bis zum nächsten Trigger halten, als Option).
- Reihenfolge: (1) Datenmodell + Test, (2) Datei-Chunk lesen/schreiben + Test, (3) Wiedergabe + Test, (4) Grafikstreifen-UI
  mit "+" und Malen. Jeder Schritt ein Commit; erst Schritt 4 braucht dein Feedback am Handy.

Offene Frage an den Besitzer (mit obiger Empfehlung A beantwortet, falls er nichts anderes sagt): nur Piano Roll oder auch Drum-Editor/Step-Sequencer.

> Entscheidung Tag 3: FL-Mobile-Kompatibilität nur noch beim Lesen; Schreiben darf neue Felder/Parameter nutzen.

## 4c. Plan: Wavetable-Oszillatoren (vorgezogen, Entscheidungen des Besitzers von Tag 3)

Entscheidungen: eine gemeinsame Auswahlliste (29 Shapes + Wavetables) pro Oszillator; die Position als echte Parameter
(Pos A, Pos B: Automation, Mod-Matrix, LFO/EG, P-Locks gehen darauf); erster Build mit WAV-Import; alles Bestehende (FM,
Ring, Sync, Choir, Filter) bleibt.

Ausgangslage: Ein Shape ist heute ein `Wavetable` aus 512 Tabellen (je Oberwellenzahl) zu 1024 Punkten, gelesen ohne
Interpolation mit Dither (`gm_waveshapes.rs`). Das bleibt für die 29 Shapes bit-genau erhalten.

Technik (neu, `crates/audio/src/wavetable.rs`):
- `FrameTable`: N Frames (bis 256) zu je 2048 Punkten, je Frame per FFT in Oberwellen zerlegt und in ~10 Oktav-Stufen
  bandbegrenzt gespeichert (kein Aliasing, wenige MB). Lesen: linear zwischen Punkten, Position blendet zwischen zwei
  Frames (flüssig, ohne Sprünge).
- Quelle pro Oszillator: `Shape(slot)` oder `Table(index)`; FM/Ring/Sync lesen über dieselbe Lese-Funktion.
- Werks-Tabellen (rechnerisch erzeugt, eigene Entwürfe): Morphs (Sinus-Saw-Square), PWM, Formant/Vokale, FM-Sweep,
  Harmonik-Sweep, Digital u. a.
- WAV-Import: Datei in Frames zu 2048 Punkten teilen (Serum-Konvention), auf Pegel normieren; Pfad/Daten wie bei der
  3x-Osc-Custom-Welle.
- UI: 3D-Vorschau (Frames als hintereinander gestaffelte Linien in Schrägansicht, aktuelle Position hervorgehoben, Ziehen
  setzt die Position), Position als Regler, Auswahlliste mit Tabellen unter den Shapes.
- Schritte (je ein Commit): (1) FrameTable + Lesen + Tests, (2) Werks-Tabellen, (3) Einbau in GMSynth (Quelle + Pos-Parameter,
  Datei/CSTM), (4) UI mit 3D-Vorschau, (5) WAV-Import, (6) Matrix-Ziele Pos A/B.


## 4e. Paket 5 (Tag 4, mit dem Besitzer abgestimmt): Verfeinerung + P-Lock-Folgen + WAV-Import, ein gemeinsamer Build

Entscheidungen im Fragen-Panel: zuerst planen, dann alles zusammen bauen; ins Paket kommen **P-Locks folgen Noten** und
**WAV-Import für Wavetables**; die Modulations-Kachelleiste im Pigments-Stil kommt **nicht** (die Ringe am Regler reichen). Auf die
Frage zum LFO-Nachhängen antwortete der Besitzer: AMOUNT auf der LFO-Seite steht nicht in der Mitte, also ist es die feste
Route der LFO-Seite (DEST + AMOUNT), nicht die Matrix.

**Teil A: Graphite-Feinschliff und Modulationsanzeige (klein, klar)**
- A1 Tastatur invertiert: die großen (weißen) Tasten dunkel, die kleinen (schwarzen) hell (Theme-Farben `whiteKey`/`blackKey`
  vertauschen, Beschriftungsfarben prüfen). Schatten **von oben auf dem Tastenfeld** (ein Verlauf am oberen Rand des
  Keyboard-Panels, als läge es unter dem Transport-Panel, leicht). Der Schatten der schwarzen Tasten entfällt. Die Verläufe auf den
  einzelnen Tasten beim Test bewerten (bleiben nur, wenn sie gefallen).
- A2 Fehler: Im Bogen-Stil wurde der Modulationsring nicht gezeichnet (`dial` kehrte vor `paint_modulation` zurück). Beheben und
  testen.
- A3 Live-Punkt: Die Engine meldet je Matrix-Ziel den aktuell modulierten Wert (Analyse-Slab `LIVE_*`, erweitert), die Regler
  zeichnen einen Punkt in der Quellenfarbe, der mit der Modulation läuft, zusätzlich zum Bogen für die Reichweite.
- A4 Die feste Route der LFO-Seite (und die des EG: DEST + AMOUNT) wird sichtbar: gleicher Ring am betroffenen Regler (LFO- bzw.
  EG-Farbe) mit Live-Punkt, ein Hinweis-Streifen auf der MATRIX-Seite ("LFO-Seite: AMOUNT +40 % auf FLT") mit Knopf "Aus", und im
  Modulate-Fenster ein Knopf "Clear page route". Später (offen): die feste Route ganz in die Matrix überführen.

**Teil B: P-Locks folgen den Noten**
- Locks hängen an (Tick, Taste); jede Notenänderung muss sie mitführen. Vorgehen in Stufen: (1) Operationen, die jede Note 1:1 abbilden
  (Ziehen, Länge ändern, Transponieren, Quantisieren, Humanize, Verschieben mit den Tasten): vor dem Sortieren alt/neu je Note
  zuordnen und die Lock-Schlüssel umschreiben; (2) Löschen (Locks fallen weg), Kopieren, Ausschneiden, Einfügen, Duplizieren (die
  Zwischenablage trägt die Locks); (3) Clip-Operationen in der Playlist (Teilen, Kopieren, Schleifen): Locks gehören zum Clip und
  werden mit ihm geteilt oder kopiert. Je Operation ein Test. Aufwand M bis L, weil das Piano Roll viele Pfade hat; vorher alle
  Stellen auflisten, die `events` ändern (`src/ui/piano_roll/`, `src/ui/clips.rs`).

**Teil C: WAV-Import für Wavetables und Single-Cycles**
- C1 Daten: pro Oszillator ein freier Eintrag "Custom" im Menü (Item hinter den Werks-Tabellen); die Frames liegen im Song (neuer
  Honeydew-Block im Modul, 16-Bit je Punkt, bis 256 Frames × 2048 = 1 MB), damit der Song allein genügt.
- C2 Laden: Dateiauswahl wie bei der 3x-Osc-Custom-Welle (Sample-Picker), Decodieren mit dem vorhandenen Sample-Cache auf dem App-
  Thread, Schneiden in Frames zu 2048 Punkten (Länge ein Vielfaches davon) oder als **Einzelzyklus** (eine kurze Datei = 1 Frame);
  Bandbegrenzung und Lautstärke wie bei den Werks-Tabellen (`FrameTable::from_cycles`). Bei mehrdeutiger Länge ein Menü für die
  Framegröße (Auto, 256, 512, 1024, 2048).
- C3 Engine: neue Quelle "Custom" im `Source`-Typ, geteilte Tabelle über eine Registry (Schlüssel aus dem Inhalt), Audio-Thread nimmt
  nur die gebaute Tabelle (kein Bauen oder Allokieren im Echtzeit-Thread).
- C4 Tests: WAV-Bytes (synthetische Frames) → Tabelle, Speichern/Laden im Song, altes Song ohne Block lädt unverändert, kaputte/zu
  kurze/zu lange Dateien, Echtzeit-Allokationstest.

**Reihenfolge im Paket:** A (klein, sofort), dann B (Zuverlässigkeit), dann C (größter Brocken), ein Build am Ende; nach jedem Teil
Tests, Clippy und lokaler Commit (Push erst am Ende, damit nur ein Build entsteht).

**Stand Paket 5:** Teil A (Graphite invertiert mit Schatten von oben, Ring im Bogen-Stil, Live-Punkt, Seiten-Routen sichtbar, Hinweis auf
der MATRIX-Seite) und Teil B (Locks folgen verschobenen/transponierten/quantisierten Noten und fallen beim Löschen weg, `locks::reconcile`)
sind gebaut. Kopien (Einfügen, Duplizieren, Doppeln) und Clip-Operationen in der Playlist (Teilen) tragen die Locks noch nicht mit.
**Dazu (Wunsch des Besitzers, Tag 4):** das Oszillator-Menü ist jetzt ein Menü mit Untermenüs (Gruppen: Basic, Keys & Strings, Voices, Rough & Digital und die drei Tabellen-Gruppen; `SOURCE_GROUPS` in `gm_synth.rs`, `grouped_popup` in `widgets/spinner.rs`, die Indizes im Song bleiben gleich). Die Zuordnung der 29 Shapes zu Gruppen ist meine Einschätzung nach den Namen und kann nach dem Hören umsortiert werden.
Teil C (WAV-Import) folgt als eigener Schritt: die Auswahl läuft wie bei der 3x-Osc-Custom-Welle über den Sample-Picker
(`actions.module_sample`, `picks::load_pick`); der GM-Synth-`CSTM` hat nur feste Felder, deshalb braucht der Pfad der Tabelle einen
eigenen Honeydew-Block im Modul (nicht im `CSTM`), den Sample-Cache beim Bauen der Engine und die Bündelung beim Export.

---

# Anhang: ursprüngliche Roadmap-Texte (Tag 1/2, zur Nachvollziehbarkeit)

## Roadmap (vereinbart mit dem/der Besitzer:in, Android-Hochformat im Fokus)

Jeder Schritt = eigener Build zum Testen auf dem Handy, danach Rückmeldung. UI muss zum Stil von FL Mobile/Honeydew
passen (Farben, Schriften, Abstände der bestehenden Panels; nichts Überlappendes, touchfreundliche Flächen).
**Entscheidung: alles direkt im GM Synth, das Modulator-Modul (Typ 1005) wird vorerst nicht angefasst.** Die
GM-Synth-Stimmen haben ihre eigenen Envelopes: Envelopes starten bei jedem Anschlag neu und gelten pro Stimme.

1. **GM-Synth-Layout im Hochformat.** `KIND`/`EXTRA` überlappen (Spinner-Beschriftung vs. Pfeile, EXTRA-Zeile zu eng:
   Reihe auf FILTER hat 3 Zeilen in 6.24 U) – reparieren. Neu: **zwei Tabs gleichzeitig übereinander** anzeigen
   (z. B. MOD + OSC oder zwei beliebige), welche beiden sichtbar sind, lässt sich durchschalten/wählen. Karte im
   Hochformat entsprechend höher (Vorbild: `SOUNDFONT_PORTRAIT` in `src/ui/rack.rs`; `ui_height(type_id)` ist bisher
   nur pro Typ statisch, `card_height(module)` bekommt das Modul).
2. **Wellenform-Vorschau pro Oszillator (A und B), hochwertig und reaktiv** (folgt Auswahl, später Custom-Welle, Pitch/
   Phase B/Balance), im Stil des Moduls (Display via `.draw(fn)` wie in `src/panels/inst/three_osc.rs`; Daten aus
   `crates/audio/src/gm_waveshapes.rs`). Vorbereitung für späteren Wavetable-Einbau.
3. **Grafische Vorschau für die vorhandenen Envelopes** (Level, Filter, Mod, EG) und den LFO, **mit Fingerbedienung**:
   Punkte (Attack, Decay, Sustain, Release) direkt ziehen statt Slider. Eine `Draw`-Funktion darf Params ändern und
   melden (`src/panels/mod.rs` `Draw`), das geht also ohne Formatänderung.
4. **Neuer Tab für frei mappbare Envelopes und LFOs** im GM Synth (wie 3x Osc, mit ziehbaren Punkten): mehrere
   Envelopes (starten bei jedem Anschlag) und LFOs, jeder mit Ziel-Parameter (aus den GM-Synth-Parametern) und Amount.
   LFO-Formen auch **Sample & Hold**, mit Sync-Modi (1/16 usw.) und Trigger-Modi (frei / bei jeder Note neu).
   Entschieden: zum Testen **je 1 Envelope und 1 LFO** (später per Kopie erweiterbar); Ziele: Cutoff, Resonanz, Pitch,
   Osc-B-Pitch, Balance, Noise, Mod-Amount, Level, Pan. Neue Daten brauchen Platz im Song: Params
   hinter Index 74 (Vorvorbild: Honeydew-eigene SoundFont-Player-Params 6–11 in `src/params/instruments.rs`) – vorher
   prüfen, wie FLM-Laden/Speichern mit zusätzlichen Params umgeht. Engine: `crates/audio/src/gmsynth.rs`, ein LFO ist
   bisher global.
5. **Custom-Wellenformen aus WAV-Dateien** für Osc A und B (Vorbild: `three_osc::osc::Wave::custom`; Welle auf dem
   App-Thread bauen wie `gmsynth::prepare_setting`; Pfad im Song speichern; in ZIP-Export aufnehmen).
6. **Klang des Filters** (wirkt „steril"): Drive/Sättigung vor dem Filter, Resonanzverhalten, minimale analoge
   Unregelmäßigkeiten; nach Gehör des/der Besitzer:in.

Erledigt: GM Synth `EXTRA`-Filter (Off/BP/Notch/Comb), Android-Debug-Build per GitHub Actions.
Schritt 1 (Layout) auf dem Handy getestet: UI gut; Wunsch nach zwei Tab-Leisten umgesetzt (`PartKind::Pager` +
`build::pager`, `PanelState::{tab, tab2, dual_tabs, pick_tab}`, untere Leiste `LOWER_TABS` = Control-ID 1,
`GMSYNTH_PORTRAIT` 16 U in `src/ui/rack.rs`), FILTER mit 7 Spalten (EXTRA eigene Spalte). Wartet auf Handy-Test.
Schritt 2 gebaut, wartet auf Handy-Test: Wellenform-Vorschau pro Oszillator auf der OSC-Seite (`wave_a`/`wave_b` in
`src/panels/inst/gm_synth.rs`, Daten `gmsynth::preview_cycle`; folgt Shape-Auswahl, BALANCE-Anteil, PHASE B).
Klang-Befund: Besitzer:in meldete, zwei Saw-Wellen im GM Synth (Regler ziehen) klingen „kaputt". Bit-genauer Vergleich
(Original ed8fb6c vs. Fork, über `SongAudioEngine` und direkt, alle Osc-Mod-Arten × 3 Filter, Saw/Saw bei vielen
FINE-B/BALANCE-Werten, EXTRA Off) ist identisch; die unveränderte Original-Debug-App und die Original-Honeydew-App klingen
genauso, **FL Studio Mobile klingt dort sauberer**. Also ein bestehender Unterschied zum Vorbild, kein Fehler des Forks.
Das GM-Synth-„FM" ist Phasenmodulation (A wird bei φ_A + (B+1)·m gelesen). Vergleichsbuild eines beliebigen Commits:
Actions → Android debug APK → Run workflow, Feld `ref` (gleiche App-ID und Signatur, installiert über die Debug-App).

Rückmeldung zu Schritt 2 (Screenshot): Tabs funktionieren; Wellen-Vorschau als Entwurf ok, soll hochauflösender, zentriert,
ohne Anstoßen am Rand sein und auf FM reagieren; Layout verschwenderisch. Umgesetzt: `gmsynth::FM_RANGE` (CSTM 32100,
x1/x4/x8/x16, x1 = Original), Vorschau mit Pixelauflösung und `curve_a` (Ring/FM/Sync).
Schritt A (Knobs, Wellen-Auswahl per Tippen, Ein-/Zwei-Seiten-Schalter) auf dem Handy getestet: „sieht gut aus".
Offene Wünsche daraus: Platz besser nutzen (Knobs größer, Pfeil-Menüs kompakter), Header sparen, Filter-Vorschau, Envelopes/LFOs.
Schritt A2 gebaut (wartet auf Handy-Test): kompakte Menüs (`Leaf::compact`/`.compact()`, `Control::compact`,
`paint_compact` in `src/ui/widgets/spinner.rs`: Kasten mit Label über Wert, Tippen irgendwo öffnet die Liste), niedrige
Menü-Reihe (`MENUS` = 2 U) unter größeren Knobs; FILTER-Seite mit Frequenzgang-Anzeige (`gmsynth::filter_response`,
per Zeitbereichsmessung des echten Filters geprüft; Ziehen setzt CUTOFF (x) und RES (y)); Envelope-Anzeigen auf LEVEL,
EG und MOD (`gmsynth::envelope_preview` lässt die echte `Envelope` mit 1 kHz laufen) und LFO-Anzeige (`lfo_preview`),
alle nur Anzeige (Punkte ziehen und freies Mapping noch offen, siehe Roadmap 3 und 4). Karte 18 U.
Rückmeldung zum Test: FM RANGE bringt hörbar etwas; die Auswahlmenüs (Popups) waren hell/weiß und passten nicht zur UI ->
in `src/ui/popup.rs` jetzt `menuFill`-Panel mit `text`-Labels (Honeydew-Änderung, FL Mobile ist invertiert), der aktuelle Eintrag
ein `background`-Balken unter vollem `text`; Hilfen `popup::panel_fill` und `popup::label_ink` (Tests nutzen sie).
Hinweis: Die A-Vorschau bei starker FM (x16) wirkt „gestaucht" – das ist der echte FM-Verlauf (B ist spitz), kein Zeichenfehler.
Entschieden: Modulationsanzeige am Knob = farbiger Ring, der sich mit dem Amount bewegt und von der Grundstellung abhebt
(kommt mit Schritt B, den Envelopes/LFOs und dem Mapping). Header (CARD_HEADER 1.5 U, global) noch nicht verkleinert.

Feedback Tag 2 (Screenshot FILTER/OSC): (1) Tab-Reihenfolge logisch: LEVEL, OSC, MOD, FILTER, EG, LFO, VOICES, FX
(umgesetzt, Seitenindex 0..7 in dieser Reihenfolge). (2) FILTER: Anzeige höher, Knobs größer, Menüs/KBD klein in einer
Zeile (umgesetzt: einzeilige kompakte Menüs `paint_compact`, `text_toggle` für KBD/VEL/MONO/AUTO, `MENUS` = 1.4 U);
Resonanz der Anzeige per Zeitbereichstest gegen den echten Filter geprüft (stimmt, war nur zu flach: Bereich jetzt
−30…+24 dB). WUNSCH OFFEN: Spektrum-Analyser als Hintergrund der Filter-Anzeige, der auf den Filter reagiert (der
Analyzer-Effekt existiert; Instrumente liefern bisher keine Analyse: `AudioRenderer::analysis` ist für Instrumente leer,
`device.rs` `Visual`-Slab pro Meter, Größe je Effekttyp; für den GM Synth bräuchte es `Instrument::analysis()` + Anbindung
in `audio_engine/mod.rs` und `live_analysis`). (3) OSC: Anzeige beschneidet an den Rändern, ruckelt bei kleiner Frequenz von
B, Knobs größer (umgesetzt: genau ein ganzer Zyklus pro Anzeige, seitlicher Rand; Ruckeln kommt von den Halbtonstufen
von PITCH B). (4) MOD/LEVEL/EG: Anzeige höher; Attack wurde erst ab ~20 % sichtbar (umgesetzt: `envelope_preview` rechnet die
echten Exponentialkurven stufenweise mit festen Breitenanteilen A 22 %/D 30 %/Halten 13 %/R 35 %, echte Zeiten als Label,
gegen die echte `Envelope` geprüft). WUNSCH OFFEN LFO: Sample & Hold, Sync-Modi, „bei jeder Note neuer Zufallswert" mit frei
einstellbaren Grenzen, laufender Punkt auf der Kurve synchron zur Modulation (braucht die LFO-Phase aus der Engine, siehe
Analyse-Anbindung oben). WUNSCH OFFEN Farbsystem: übersichtliche, zum Theme passende, vordefinierte Kontraste (Vorbild
Massive X von Native Instruments), damit die Module nicht monoton wirken, ohne die FL-Mobile-Optik ganz zu verlieren.

7. **Oszillator-Klangqualität im GM Synth angleichen an FL Mobile** (später): Hypothesen, noch ungeprüft: der Tabellen-
   lesezugriff `gm_waveshapes::read` nimmt den nächsten Tabellenwert plus Dither (1024 Punkte) statt zu interpolieren;
   Aliasing der bandbegrenzten Tabellen bei hohen Tönen und starker FM; Detune zweier Saw-Wellen. Vorgehen: Spektrum/
   Rauschabstand offline messen (Test rendert Saw/Saw), Verbesserungen (Interpolation, mehr Tabellenpunkte,
   Oversampling bei FM) einzeln mit Messung und Hörtest des/der Besitzer:in.



## 3n. Paket 7 und sein Feedback (Tag 4, 29.11.; aus FORK_STATUS Abschnitt 0 hierher verschoben)

Paket 7 (Commit `a396909`, Lauf 46246008498): Navigator-Leiste, Pan/Level als Regler im Track-Kopf, Rack-Scrollleiste, Channel-Farbmenü mit Paletten, Popup „New Clip" rund,
Sample-Browser-Button, Drag auf Drum-Zeilen. Feedback des Besitzers (alles in Paket 8 umgesetzt, außer D, I, J, siehe FORK_STATUS 4g):

- **Feedback zu Paket 7 (Besitzer, Tag 4, alles eingetragen, noch nichts davon gebaut):**
  - **A. ABSTURZ (kritisch):** Ist die Rack-Scrollleiste eingeblendet und man öffnet das Instrumentenpanel (Rack), stürzt die App ab. Vermutete Ursache: `thumb_h.clamp(min, max)` in
    `ui/rack.rs::scroll_bar` mit min > max bei kleiner Panelhöhe (f32::clamp paniert). Mit Test nachstellen, alle `clamp`s dort und im Navigator absichern.
  - **B. Navigator:** etwas höher; **Multi-Touch-Zoom:** ein Finger zieht die Leiste/den Bildausschnitt, ein zweiter Finger zieht horizontal und zoomt dabei die Timeline horizontal.
  - **C. Track-Köpfe:** die Knöpfe skalieren dynamisch mit der Zeilenhöhe (überlappen sonst); senkrechtes Ziehen am zugeklappten Kopf zeigt dasselbe am Finger klebende Wertefenster wie ein Knopf,
    dezent in der Trackfarbe; zugeklappter Kopf etwas breiter mit **Ein/Aus-Schalter (Mute) am unteren Rand**, Track-Symbol kleiner; Level-Ziehen nur nach **kurzem Gedrückthalten**; zugeklappte Köpfe
    leicht abgerundet.
  - **D. Haptik für die ganze App (neues großes Feature):** kurze Ticks beim Einrasten, je nach Aktion unterschieden (Knöpfe, Panel öffnen, Rack-Leiste …), in den Einstellungen abschaltbar.
  - **E. Rack-Scrollleiste:** nicht über die ganze Höhe; kleiner Griff in **Pillenform mit Rillen**; überlappt die Instrumente nicht; durchsichtiger, wenn nicht benutzt; Haptik beim Einrasten.
  - **F. Farbmenü:** Layout größer (Touch-Ziele), **Namen der Paletten weglassen**, Neon und Pastell sind fast gleich: **neue, sinnvolle dritte Palette** wählen.
  - **G. Clip-Menüs:** die Menüs, die beim Antippen eines Clips aufgehen, an die Optik von „New Clip" anpassen (Größe und Form); das More-Menü passt schon.
  - **H. Sample-Browser-Icon:** unteren Strich entfernen, Wellenform zentriert.
  - **I. Drum-Drop:** beim Ziehen unter die letzte Zeile ein **neues Pad** anlegen; am oberen/unteren Rand des Sequencers beim Ziehen **automatisch scrollen**.
  - **J. Multi-Touch beim Ziehen in der ganzen App (großes Thema):** den Rest der Oberfläche mit einem zweiten Finger bedienen können, während die Drag-Aktion gehalten wird.
  - **K. Navigator-Schalter im Transportpanel:** Button zum Ein- und Ausblenden rechts unten, gespiegelt zum Sample-Browser-Symbol, mit eigenem Symbol.
  - Navigator-Leiste sieht gut aus, Tippen/Ziehen geht; Popup „New Clip" gefällt; Regler im Kopf gut bedienbar.

## Alter Plan bis 30.11. (aus FORK_STATUS Abschnitte 4 bis 4g hierher verschoben; maßgeblich ist jetzt `ROADMAP.md`)

### 4. Offen

**C. Envelope-Punkte mit dem Finger ziehen** (Anzeigen in `gm_synth.rs`; `Draw` darf Params ändern: Beispiel `filter_display`).
 Die Zeit-Parameter-Gesetze sind exponentiell (`attack_rate`, `decay_rate`), Umkehrfunktion nötig.
**F. Gestaltung weiter:** Header sparen (`CARD_HEADER` 1.5 U ist global), Übertragung des Systems auf andere Module, Theme-Ableitung der
 Akzente (`Accent::color(&ThemeColors)`), VOICES- und FX-Seite im neuen Stil, Ein-/Zwei-Seiten-Wahl speichern, abgerundete Karten mit dünnem Rand.
**G. Klang:** (1) Oszillator-Qualität vs. FL Mobile. Hypothesen: `gm_waveshapes::read` nimmt den nächsten Tabellenwert plus Dither (1024 Punkte)
 statt zu interpolieren, Aliasing bei hohen Tönen/starker FM. Vorgehen: Rauschabstand offline messen, Verbesserungen einzeln mit Messung und
 Hörtest. (2) Filter klingt „steril": Drive/Sättigung, Resonanzverhalten. Level-Spitzen zweier Saw-Wellen liegen um 1,5.
**H. Sonstiges:** Upstream-Änderungen von `daijro/honeydew` gezielt übernehmen (cherry-pick; Repo mit `add_repo` anhängen); der Workflow
 `lemon-effects.yml` des Originals läuft wöchentlich auf `main`; Veröffentlichung später: GPL-Pflichten, Name/Branding prüfen (CLAUDE.md);
 FL-Mobile-Kompatibilität der Songs prüfen; P-Locks bei Kopieren/Einfügen/Clip-Teilen mitführen, P-Locks im Drum-/Step-Editor und für Kanalregler;
 Trance Delay aufwerten (3/16-Timing, moderne Oberfläche im Farbthema); mehr als ein EG/LFO im GM Synth; Modulations-Live-Punkt pro Stimme.

### 4d. Feature-Liste des Besitzers (Tag 4), geordnet und geplant (Planung; A2 und die Zeichenmodus-Hälfte von B3/B4 sind inzwischen gebaut)

Quelle: Liste des Besitzers vom Morgen von Tag 4. Zuerst der Abgleich mit dem, was schon im Code steht, dann die
Themen-Gruppen mit Aufwand (S klein, M mittel, L groß), Abhängigkeiten, Recherche und der empfohlene Ablauf.

### Abgleich der als erledigt markierten Punkte ([X] in der Liste)

| Punkt | Stand im Code | Offen davon |
|---|---|---|
| GM Synth Wavetable (zwei Tabellen, Pitch, Morph, FM) | Gebaut (Tag 3): 12 Werks-Tabellen, POS A/B, 3D-Vorschau, FM/Ring/Sync bleiben. Noch nicht auf dem Handy getestet. | **Warp-Modi** (siehe A1), WAV-Import (A2) |
| GM Synth Envelopes frei mappbar | Matrix mit LFO/EG als Quelle, bis 4 Routen, Ring am Regler, Inspektor. | Mehr als ein EG (pro Stimme), mehr Quellen (Velocity, Key, Zufall) |
| LFO-Upgrades (Random, S&H, Grafik, freies Mapping) | S&H, Note-Random, Tempo-Sync, Grafik, freie Ziele über die Matrix: gebaut. | Mehr LFOs (2+), freie Hz-Rate, LFO je Stimme |
| Drum-Sequencer-Automation (Zeilen, Pro-Schritt) | **Nur teilweise:** P-Locks gibt es im Piano Roll, nicht im Drum-/Step-Editor. | P-Locks im Drum-Editor und Step-Sequencer (A3/B), Rückfrage an den Besitzer: war mit [X] "geplant" oder "aus dem Original" gemeint? |

### Gruppen und Reihenfolge

**A. Klang und Synth** (Aufbau auf der frischen Wavetable-Engine)
- A1 *Warp-Modi für Wavetables* (M). Recherche: Serum bietet Sync (1/2 und voll, auch "Window"), Bend ±, Asym ±, PWM,
  Flip, Mirror, Quantize, FM, AM, RM. Plan: pro Oszillator ein Warp-Menü plus Warp-Regler (Parameter, damit mappbar), gerechnet
  beim Lesen der Phase (Phasenverzerrung ist billig und aliasarm, Quantize/Mirror brauchen Bandbegrenzung der Tabelle).
  Die Warp-Wirkung zeigt die 3D-Vorschau mit. Vorher mit dem Besitzer klären, welche 6 bis 8 Modi zuerst.
- A2 *(ERLEDIGT, Build 748ffc6)* *Single-Cycle- und Wavetable-Import per WAV*: Datei in Frames zu 2048 Punkten, Einzelzyklus = 1 Frame.
  Speicherung der Daten im Song und Dateiauswahl wie bei der 3x-Osc-Custom-Welle. Vorher Fragen-Panel.
- A3 *Modulator-Modul*: zusätzliche LFO-Formen, Grafik für LFO und MSEG (mehrstufige Hüllkurve) (L). Baut auf der Anzeige-
  Technik der GM-Synth-LFO-Seite auf; MSEG braucht einen Punkte-Editor (Vorlage: Automations-Editor `src/ui/automation`).
- A4 *Mehr Hüllkurven/LFOs im GM Synth* (S bis M): Matrix-Quellen erweitern (EG 2, LFO 2, Velocity, Key).

**B. Automation 2.0 und P-Locks** (ein zusammenhängendes Großthema, das Fundament für P-Locks "für alle Parameter")
Reihenfolge innerhalb, weil jeder Schritt auf dem vorigen aufbaut:
1. B1 *Gemeinsame Skalierung und Einrasten* (Zeit und Wert) zwischen Automations-Lane und Projekt-Zeitleiste (M). Zuerst
   die Geometrie vereinheitlichen (ein Zeitachsen-Objekt für Playlist und Editoren; `ui/automation/geom`, `ui/timeline`).
2. B2 *Lane-Oberfläche wie bei Ableton* (L): klare Parameterbeschriftung an der Lane, direktes Bearbeiten in der Zeitleiste,
   Lanes mit dem Song mitskalieren. Plan: Lane-Kopf mit Name "Parameter : Modul", Farbe des Moduls, Auswahl per Tipp.
3. B3 *Automation direkt im Piano Roll zeichnen* (L): derselbe Zeichnen-Editor als Streifen unter den Noten (Grafikstreifen
   existiert; die Lock-Lane ist die Vorstufe). Hier laufen P-Locks (pro Note) und Kurven (pro Zeit) zusammen.
4. B4 *S-Pen-Unterstützung* (M): flüssiges Zeichnen von Kurven plus Stepped-Modus. Recherche: Android liefert Stylus als
   `TOOL_TYPE_STYLUS` mit Druck, Neigung und vielen Zwischenpunkten pro Frame (`getHistorical…`), dazu gibt es Bibliotheken
   für niedrige Latenz und Bewegungsvorhersage. Risiko: Das vendorte `winit` reicht den Stift nur als `Touch` mit optionalem
   `force` durch, die Zwischenpunkte kommen nicht an. Vermutlich braucht es einen kleinen Java-Teil in `HoneydewActivity`, der
   Stylus-Punkte per JNI (Muster wie `onMic`/`onHeadphones` in `src/android.rs`) an die Automation liefert. Erst prüfen, ob
   `force` und die Touch-Rate reichen (billig), sonst die JNI-Variante.
5. P-Lock-Reste : Locks folgen Noten, Drum-/Step-Editor, Kanalregler.

**C. Sequencing, Routing, Instrumente**
- C1 *MIDI-Note steuert eigenen Synth im selben Rack* und *Effekte nur einem Synth zuweisen* (L, hängt zusammen). Heute hat
  jeder Kanal ein Rack mit Instrumenten und Effekten, die alle denselben Kanal hören; `midi_sends` verbindet Kanäle. Plan:
  Rack in "Stimmen/Zweige" gliedern (Instrument + seine Effektkette), jeder Zweig mit eigener Note-Quelle (Notenspur, Drum-Pad,
  Arp). Das ist eine Änderung am Datenmodell (`Rack`) und an `audio_engine`, also gründlich testen. Vorher Fragen-Panel mit
  Skizze, weil es die Bedienung des Racks stark verändert.
- C2 *Drum-Rack-Sequenzen an Synths per MIDI-Sends* (M): auf C1 aufbauen oder vorher als Zwischenlösung die vorhandenen
  Sends für Drum-Pads erlauben.
- C3 *Arpeggiator-Update* (L): eigene Muster pro Schritt (Pitch, Velocity, Länge, Wahrscheinlichkeit, Transposition),
  Parameter-Steuerung, Zwei-Arp-Zusammenspiel. Recherche: Ableton hat dafür das Step Arp (Sequencers-Pack, Max for Live) mit sechs
  Spuren (Velocity, Länge, Chance, Transposition …), jede mit eigener Schrittzahl und Richtung; "Snake"-artige Ideen stammen
  von LFO-Phasen-Sequenzern (z. B. LF-ARP); Dual-Arp-Geräte gibt es nach dem Vorbild von Reason. Plan: neuer Arp-Modus
  "Pattern" mit Spuren und eigener Länge je Spur (polyrhythmisch), Anzeige wie die Drum-Editor-Lane. Vorlage im Code:
  `crates/audio/src/sequencer.rs` (Arpeggiator) und `src/panels/fx/arpeggiator.rs`.
- C4 *Slicer: manuelle Regler für Länge, Start und Ende der Slices* (M): Die Slicer-Karte hat heute Sensitivity, Pitch,
  Attack, Decay. Plan: Wellenform-Ansicht mit ziehbaren Slice-Markern (Vorlage: Audio-Editor `ui/audio_editor`) und Start/Ende-Regler pro Slice.

**D. Arbeitsfluss und Oberfläche**
- D1 *Clips manuell einfärben* (S): Kanal hat `hue`; ein Clip bekommt optional eigene Farbe (neues Feld im Clip, eigener
  Honeydew-Chunk, Menü "Farbe" im Clip-Menü).
- D2 *Marker-Spur mit Text* (S bis M): Es gibt bereits `Section` (benannte Bereiche, `src/song/section.rs`). Plan: Marker als
  Punkt-Markierungen mit Text auf einer eigenen Spur über der Zeitleiste, Sections bleiben Bereiche.
- D3 *Sample-Browser Drag & Drop* auf die Zeitleiste und in Drum-Sequencer-Lanes (M). Ansatz da: der Modul-Browser kennt
  schon "Lang drücken, dann ziehen" (`ui/file_drag`, `modules_browser.rs`). Ziel-Erkennung in Playlist und Drum-Lanes ergänzen.
- D4 *EQ: mehr Bänder und Analyser direkt im EQ* (M): Der Equalizer hat 4 Bänder; mehr Bänder heißt mehr Parameter (Honeydew-
  eigene, wie beim GM Synth), die Anzeige zeigt dann das Spektrum der Wavetable-/Filter-Anzeige-Technik (`SpectrumProbe`
  im Audio-Crate) direkt hinter der Kurve.
- D5 *Rack-Scrollleiste mit Klick und Hervorhebung* (M): Die Leiste schnappt je Modul ein (wie die App-Schublade bei Android), das
  Modul skaliert kurz leicht hoch. Braucht Haptik (D6) für den "Klick".
- D6 *Haptik* (M, danach überall einsetzbar): Recherche: Android bietet `VibrationEffect` mit vordefinierten Stärken (CLICK,
  TICK, LOW_TICK, jeweils skalierbar, älter als "Composition-Primitives" mit Skalierung und Verzögerung). Die Geräte-
  Unterstützung ist unterschiedlich (`Vibrator.arePrimitivesSupported` prüfen). Hinweis aus der Doku: viele Ticks hintereinander
  addieren sich in der Wahrnehmung, also kalibrieren. Plan: ein kleines Haptik-Modul (Rust → Java über JNI wie `src/android.rs`)
  mit wenigen benannten Ereignissen (Regler-Raster, Tab-Wechsel, Menü-Auswahl, Rastpunkt der Scrollleiste, Drücken) statt
  einer langen Vibration; jedes Ereignis mit eigener Stärke/Länge und zeitlich an die Animation gekoppelt; Schalter und
  Stärke in den Einstellungen. Vorher das Gerät des Besitzers erfragen (Samsung-Haptik-Motor kann feiner sein).
- D7 *MIDI-Controller-Unterstützung* (S bis M): Im Code ist MIDI-Eingabe/-Ausgabe schon da (`src/midi`, MIDI-CC-Links pro
  Kanal). Unklar, was fehlt: **Rückfrage** (Fragen-Panel): MIDI-Learn auf jeden Regler, Controller-Presets, Pitchbend/Aftertouch,
  USB-OTG am Handy, oder Bluetooth-MIDI?


**E. Für später (vom Besitzer am Tag 4 auf die Liste gesetzt, noch nicht begonnen)**
- E1 *Desktop-Layout und DeX-Modus* (L): Wenn der Besitzer die App über Samsung DeX nutzt, soll ein Modus die Oberfläche für
  Desktop-Skalierung und Mausbedienung optimieren, mit Tastenkürzeln und Desktop-Funktionen, möglicherweise auch mit
  Anpassungen für Fenstergröße und Einrasten (Snapping) wie unter Windows. Ausgangslage im Code: Tastenbelegungen als JSON
  (`assets/content/keymaps/windows.json`, `mac.json`, `src/keymap.rs`), UI-Skalierung als Einstellung (`ui_scale`), Maus- und
  Hover-Verhalten in den Widgets (Rechtsklick öffnet schon das Parametermenü). Plan: (1) DeX/Desktop-Modus erkennen
  (`Configuration`-Änderungen, Fenstergröße und Zeigergerät über JNI, Muster `src/android.rs`), (2) eine Android-Tastenbelegung mit
  den üblichen Kürzeln, (3) Hover-Hinweise, Mausrad-Zoom und Scrollen, Rechtsklick-Menüs überall, (4) dichtere Desktop-
  Skalierung der Bedienelemente, (5) Fenster-Größenänderung und Snapping sauber durchreichen (kein Neustart der Engine).
  Vorher klären: welche Kürzel zuerst, welcher Bildschirm und welche Skalierung in DeX.
- E2 *Sampler umbauen* (L): mehr Regler wie Start- und Endpunkt, Loop-Funktion und mehr; als Basis dient der **Slicer** (er hat
  schon Wellenform-Ansicht und Slice-Marker, `src/panels/inst/slicer.rs`; der DW Sampler `dw_sampler.rs` bleibt für Zonen).
  Dazu **Drag and Drop aus dem Dateimanager direkt in den Sampler**. Ausgangslage: Datei-Ablage für Desktop gibt es
  (`src/app/file_drop.rs`, `ui/file_drag`); unter Android kommt das Ablegen aus dem Dateimanager als `DragEvent` mit URIs in der
  Activity an und braucht einen kleinen Java-Teil, der die Datei in den App-Speicher kopiert und der App den Pfad meldet (Muster
  wie die Mikrofon-Rückmeldung). Passt zusammen mit C4 (Slicer-Regler) und D3 (Browser-Drag-and-Drop); sinnvoll als ein Paket.

### Empfohlener Ablauf (zur Bestätigung durch den Besitzer)
1. *(erledigt)* APK-Tests, WAV-Import. Offen davon: Lock-Folge-Verhalten bei Kopien (B5).
2. **Automation 2.0** (B1 bis B4): größter Hebel, trägt P-Locks, Wavetable-Position, Arp-Muster und Modulator.
3. **Routing im Rack** (C1, C2) mit Skizzen-Abstimmung; danach Arp (C3) und Slicer (C4).
4. **Klang-Ausbau** (A1 Warp, A3 Modulator/MSEG, A4) und Trance Delay.
5. **Arbeitsfluss** (D1 bis D7), in kleinen Paketen zwischen den großen Themen eingestreut (D1, D2 sind schnell fertig).
6. Haptik (D6) früh anfangen, weil sie viele andere Punkte (Scrollleiste, Regler) verbessert.
7. Zum Schluss, auf Wunsch des Besitzers erst später: Sampler-Umbau mit Dateimanager-Drop (E2) zusammen mit C4/D3, danach der Desktop-/DeX-Modus (E1).

### Quellen der Recherche
- Android-Stift: [Stylus input](https://developer.android.com/develop/ui/views/touch-and-input/stylus-input/advanced-stylus-features)
  (Druck, `TOOL_TYPE_STYLUS`, Zwischenpunkte `getHistorical…`, Low-Latency- und Motion-Prediction-Bibliotheken).
- Android-Haptik: [Custom haptic effects](https://developer.android.com/develop/ui/views/haptics/custom-haptic-effects) und
  [Constants and primitives](https://source.android.com/docs/core/interaction/haptics/haptics-constants-primitives).
- Warp-Modi: [Serum-Warp-Menü (Kurs)](https://phoenix.creativelive.com/class/xfer-serum-synthesizer-sound-design-music-production-tomas-george/lessons/warp-menu),
  [Wavetable Wave & Warp Effects (Minimal Audio)](https://support.minimal.audio/articles/29407564499739-wavetable-wave-and-warp-effects).
  Vital: dazu keine verlässliche Quelle gefunden, erst beim Bauen genauer ansehen.
- Arpeggiator: [Step Arp, Sequencers-Pack](https://www.ableton.com/en/packs/sequencers/),
  [DualArpPlus (Max for Live)](https://maxforlive.com/library/device/10150/dualarpplus).
  Ein Gerät, das "Snake" und Dual-Arp zugleich bietet, wurde nicht gefunden; "MDD Snake" bleibt für den Besitzer zu erklären.


### 4f. Plan: Automation (Stand nach dem Zeichenmodus)

Wunsch des Besitzers: Automation direkt im Zeitleisten-Fenster bearbeiten, ähnlich wie bei Ableton Live.

**Erledigt (Build 748ffc6):** Zeichenmodus im geöffneten Automations-Editor (Schalter Points/Draw, Glatt/Steps; Finger zeichnet auch, keine Stift-Erkennung nötig).
Ein Strich ersetzt die Punkte darunter, ist ein Undo-Schritt. Optional später: Historienpunkte des Stifts durchreichen (vendorter `winit`
reicht Zwischenpunkte nicht durch; `android-activity` 0.6.1 prüfen).

**Als Nächstes: Teil 3, Automation direkt in der Zeitleiste, zunächst nur mit Punkten.** Entscheidung des Besitzers; Zeichnen in der Zeitleiste später.
- Ausgangslage: Automations-Lanes sind Playlist-Zeilen mit Clips (`LaneKind::Automation`), der Clip hält die Punkte, eine Miniatur der Kurve ist sichtbar.
  Voraussetzung ist die gemeinsame Zeit- und Wertgeometrie von Playlist und Editor (Punkt B1 in 4d): ein Zeitachsen-Objekt, gleiche Zoomstufen und Einrasten.
- Die Automations-Zeile lässt sich **aufklappen** (höher, etwa 4 U) und zeigt die Kurve groß; aufgeklappt arbeitet derselbe Editor **in der Zeile**
  (Punkte setzen und ziehen, mit den Gesten des Editors, auf dem Maßstab der Zeitleiste). Setzen **außerhalb eines Clips** legt einen Clip an oder verlängert ihn.
- Zeilenkopf: „Parameter : Modul" in der Modulfarbe, Tippen öffnet die Parameterwahl.
- Risiko: Der Editor ist ein eigener Bildschirm (Scroller, Auswahl, Zwischenablage); als Teil der Playlist muss er zu einer Komponente mit eigener
  Fläche und geteiltem Scroller werden. Darum in Stufen: (a) Zeile aufklappen und nur anzeigen, (b) Punkte setzen/ziehen, (c) Zeichnen, (d) Auswahl und
  Zwischenablage. Je Stufe Tests, ein Commit; **vorher Skizze/Plan mit dem Besitzer abstimmen** (Fragen-Panel).

**Danach: Latch (Aufnahme).** Während der Wiedergabe schreibt ein bewegter Regler Automation; Latch hält den letzten Wert bis zum Stopp, Touch springt zurück.
Kern in `src/app/auto_record.rs` vorhanden; offen ist ein sichtbarer Schalter (Aus, Touch, Latch) im Transport. Eigener Schritt, vorher absprechen.

### 4g. Gesamtplan, neu sortiert nach Bereich (Tag 4 Abend; maßgeblich, die Abschnitte 4, 4d, 4f bleiben als Details)

Korrektur: Der Spektrum-Analyser hinter der Filter-Anzeige ist **schon gebaut** (`live_bands`); Filter-Zusatztypen BP/Notch/Comb und DRIVE auch; farbige Tabs und Bogen-Regler auch.

**0. Nächster Build (oberste Stelle, Besitzer):** D Haptik für die ganze App; I Drum-Drop erweitern (neues Pad, Autoscroll); J Multi-Touch beim Ziehen. Dazu die Verbesserungen aus dem Feedback zu Paket 8.
**1. Import und Drag and Drop** (neu, Besitzer Tag 4 Abend; Details unten): (a) beim Ziehen aus dem Browser den Browser ausblenden, damit man die Ablage-Stelle sieht
 (er kommt zurück, wenn man abbricht); (b) Ablegen von außen (Dateimanager) auf Android mit Ablegelinie schon vor dem Drop, Import im Hintergrund;
 (c) Mehrfach- und Ordner-Import. Ausgangslage: `ui/file_drag.rs` (Vorhang, Ablegelinie, `Place`), `app/file_drop.rs` (Kopie nach `My Samples`, Decodieren auf dem
 Worker, Ladebildschirm „Importing..." nur wenn es länger als ein Bild dauert), `ui/modules_browser.rs`/`preset_picker.rs` (Lang drücken, dann ziehen). Auf Android fehlt
 das Ablegen von außen: `HoneydewActivity` hat keinen Drag-Listener; nötig ist `View.setOnDragListener` (ENTERED/LOCATION/DROP, `requestDragAndDropPermissions`, URIs in den
 App-Speicher kopieren, Position und Pfad per JNI nach Rust, Muster `src/android.rs`). Geht nur, wenn die Quell-App ein Drag anbietet (Samsung „Eigene Dateien" im Mehrfenstermodus,
 DeX); nicht in der Cloud testbar. Für Mehrfach/Ordner: `ACTION_OPEN_DOCUMENT` mit `EXTRA_ALLOW_MULTIPLE` und `ACTION_OPEN_DOCUMENT_TREE` sind in der Activity für andere Zwecke schon da.
**2. Automation:** B1 gemeinsame Geometrie; Automation in der Zeitleiste (a anzeigen, b Punkte, c Zeichnen, d Auswahl/Zwischenablage); B3 Automation im Piano Roll; B4 S-Pen; P-Lock-Reste
 (Locks folgen Kopien/Verschieben/Teilen, Drum-/Step-Editor, Kanalregler); Latch/Touch mit Schalter im Transport.
**3. Zeitleiste und Oberfläche:** Navigator-Leiste über dem Transport; Track-Köpfe mit Level/Pan als Regler und Tracklevel eingeklappt; D1 Clipfarben; D2 Marker-Spur; D5 Rack-Scrollleiste; D6 Haptik;
 D7 MIDI-Controller (Rückfrage); F Gestaltung (Header sparen, abgerundete Karten, Theme-Akzente, VOICES/FX neu, Ein-/Zwei-Seiten speichern, auf andere Module übertragen).
**4. Routing, Instrumente und Module:** **Snake** (MDD Snake als Notiz-Effekt, später, siehe Abschnitt 0); C1 Rack-Zweige, C2 Drum-Sends, C3 Arpeggiator-Muster, C4 Slicer-Regler; E2 Sampler-Umbau (mit D3 Browser-Drag, siehe 1).
**5. Klang:** A1 Warp-Modi, A3 Modulator/MSEG, A4 mehr EG/LFO (inkl. EG/LFO pro Stimme, freie Hz-Rate), Hüllkurven-Punkte ziehen, Oszillator-Klang (messen), Filter „steril", Trance Delay, EQ mehr Bänder (D4),
 Custom-WAV-FRAME-Wähler (Fallback).
**6. Später:** E1 DeX/Desktop-Modus; H Sonstiges (Upstream, FL-Kompatibilität, GPL/Branding).

## Pakete 26 bis 36 (aus FORK_STATUS Abschnitt 0 hierher verschoben, 12.12.)

Die Berichte der Builds MSEG, Modulares Rack, P-Locks (entfernt), Aufnahme-Kern und Automation. Wortlaut unverändert.

- **Paket 36 (Tag 10, 12.12., Cleanup-Build):** Aus dem Feedback zu Paket 35: (1) Themes 10–12 stark verändert (Session Gray hell/Amber, Console Blue Navy/Cyan, Rack Green Wald/Lime) und neues Theme 13 „Dark“ (fast AMOLED-schwarz); (2) Doppeltipp auf eine Pille im Rack-Navigator minimiert/maximiert das Modul (`rack_navigator::show` gibt `(Pille, doppelt)` zurück); (3) **entfernt:** Automation-Ansicht im MIDI-Clip-Editor (`views/midi_automation.rs`, Ghost-Noten, `AppCtx.automation_view/recent_control`, `Clips.a_view`) – der A-Knopf bleibt als Lane-Toggle. **Entschieden gestrichen:** Automation am MIDI-Clip befestigen, Kurve direkt in der Timeline bearbeiten. Danach: Roadmap/Fork aufräumen, Übergabe.
- **Paket 35 (Tag 9, 11.12., lokal, wird gebaut): „letzter großer Build".** Aus dem Feedback zu Paket 34: (1) **Knob-Sprung behoben**: `hide_automation` stellte im Druck-Frame den Basiswert wieder her, weil `take_touches` erst danach `recent` setzt; jetzt schaut es auf die schwebende Berührung (`pending`) und lässt den Kurvenwert stehen (Test `touching_an_automated_control_…`); (2) Haptik: Timeline (`Clips::show` Wrapper mit `Feel`, Lineal), jeder `widgets::button`-Klick, Sample-Browser (`modules_browser`, `picker_preview`); `haptics::tick` verschluckt Fine nach jedem Tick im selben Frame; (3) Neue Arc-Knobs in allen Themes (`knob_arc` für alle Built-ins) plus Setting „Legacy knobs“ (`Settings::legacy_knobs`, wirkt in `Settings::theme()`); (4) Settings-Kategorien starten zu (`opened_sections`); (5) Tabs im MIDI-Clip-Automation-Editor entfernt, es zeigt die Lane des zuletzt berührten Reglers (`AppCtx::recent_control`); (6) drei neue Themes 10–12 (Session Gray, Console Blue, Rack Green). Offen: Automation am MIDI-Clip befestigen, Kurve direkt in der Timeline, Snake-Map-Knopf, FM Mod universell. Übergabe an eine neue Sitzung folgt.
- **Paket 34 (Tag 9, 11.12., lokal, wird gebaut): Automation-Großbuild (Besitzer: „ein großer Build mit allem").** Aus dem Feedback zu Paket 33: (1) kleine Knob-Beschriftungen VOL/PAN im alten Header (`mini_mixer::strip`, Band unter dem Dial); (2) Live-Kurve: Automation-Clips zählen nicht mehr als Live-Balken (`live_takes`), sie zeichnen sich selbst; Loop-Wrap: beim Wrap geht der letzte Wert erst bis zum Loop-Ende, der neue Durchlauf startet mit demselben Wert (`HoneydewApp::auto_record`); (3) Stift in der Transportleiste verschwindet bei offenem Rack (`transport_slots(.., pen, ..)`, `rack_shown`); (4) REC-Modusliste: Haptik und 0,8 s Nachlaufzeit (`rec_close_at`); (5) **A-Knopf** (`TransportSlots::auto`, gezeichnetes A, `MainScreen::a_view`, `a_unfolded`; `HoneydewApp::toggle_automation_view`: klappt die Spuren des gewählten Kanals auf/zu); Tippen auf Notenclip öffnet im A-Modus den Editor (`Clips::a_view`); (6) **MIDI-Clip-Editor im A-Modus** (`src/ui/views/midi_automation.rs`): Tabs links je Automation-Lane, `AutomationEditor` rechts mit **Ghost-Noten** (`AutomationEditor::ghosts`), legt bei Bedarf einen Clip unter dem Notenclip an. **Nicht gebaut / offen:** Automation am MIDI-Clip befestigen (Datenmodell), Glide-Back, Bearbeiten direkt in der Timeline (Doppeltipp öffnet den Editor), Snake-Map-Knopf, FM Mod universell, Sample-Browser. **Ungeklärt:** Knob springt auf Maximum, wenn der Parameter schon eine gefüllte Lane hat (im Test nicht nachstellbar; Verdacht: `moved` zählt auch automationsgetriebene Wertänderungen).
- **Paket 33 (Tag 8, 11.12., lokal, wird mit dem Aufnahme-Kern gebaut): Aufnahme-Kern + Header zurück.** Besitzer-Entscheid nach Paket 32: der neue Track-Header kam komplett zurück (Stand wie vor `8b9daf9`; `MainScreen::active`/`overlay` bleiben für die spätere A-Ansicht), Scrubber und REC-Hold-Liste von Paket 32 entfallen. **Aufnahme neu** (`src/app/auto_record.rs`): eine Lane und ein Clip pro Parameter (`choose`: aufgenommener Clip, sonst Clip unter dem Playhead der aktuellen/ersten Lane des Ziels, sonst neuer Clip, sonst neue Lane; kein Lane-Spam beim Loop-Wrap), **Bereichs-Überschreiben** (`sweep`: pro Frame wird der vom Playhead überstrichene Bereich der Kurve ersetzt, davor und danach bleibt alles, gerade/flache Läufe werden bis auf die Enden ausgedünnt, `thin_last`), **drei Modi wie Logic Pro** (`RecMode` in `main_screen.rs`: Touch = nur solange der Regler gehalten wird (`recent_held`), Latch = ab der ersten Berührung bis Stop (`AutoRecord::held`), Write = ab Take-Start der zuletzt berührte Regler ohne Berührung); die Moduslisten-Karte ist jetzt eine eigene `egui::Area` (Tippen auf Latch/Write kam vorher nicht an). **Klang beim nächsten Durchlauf:** `HoneydewApp::auto_record` baut die Engine neu (`Handover::Edit`), wenn ein Regler losgelassen wird, beim Loop-Wrap und höchstens einmal pro Sekunde beim Schreiben (ponytail: ein Live-Automations-Command an die Engine wäre sauberer). Zeitauflösung: pro UI-Frame (~16 ms), nicht sample-genau. Tests: neue `sweep`-/`choose`-Tests, drei Modus-Tests in `tests/recording.rs`. **Noch offen aus dem Plan:** (2) A-Knopf in der Transportleiste, (3) Editor mit Lane-Tabs und Ghost-Noten, (4) Bearbeiten in Timeline/Editor, dazu Automation am MIDI-Clip, Glide-Back, Snake-Map-Knopf, FM Mod universell, Sample-Browser.
- **Paket 32 (Tag 8, 11.12., gebaut, vom Besitzer getestet, teilweise zurückgenommen):** Der neue Header und der Scrubber wurden zurückgebaut (siehe Paket 33). Geblieben: dunkle Automation-Clips mit hellerer Kurve, Wavetable Osc im "+"-Menü, Modul-Browser mit Kategorie MODULATION.
- **Paket 31 (Tag 7, 10.12., gebaut, wartet auf Test): P-Lock-System komplett zurückgebaut (Besitzerentscheid).** Raus: die Step-Pads (Knopf, Panel, Halten, CLEAR, SHIFT-Platz), die Lock-Lane im Step-Sequencer und im Piano Roll samt Lock-Menü, der Lock-Typ im Song-Modell (`Lock`, `Clip::lock/set_lock/remove_lock`, `ClipFileState::locks`), die Lock-Engine (`audio_engine/locks.rs`) und das Lesen/Schreiben des Chunks `HDLk` (alte Songs laden weiter, der Chunk bleibt als unbekannter Block erhalten und wird ignoriert; keine Umwandlung, der Besitzer hat keine Songs mit Locks). Die Liste der ansteuerbaren Parameter (Snake, MSEG-Ziele) lebt weiter in `src/ui/targets.rs` (`target_modules`, früher `lockable_modules`). Bleibt: GROOVE entfernt, SEQ-Leiste, DICE, Chance, Haarlinien der Pad-Zyklen, alles seit 4.12. Fundort des alten Systems (Ideenfriedhof, siehe `ROADMAP.md`, Abschnitt 9): Commit `54521d8`. Nächster Plan: die bestehende Automation ausbauen (Touch-Aufnahme, ein Clip pro Parameter, Anzeige im Clip-Editor), Locks gehen darin auf.
- **Paket 30 (Tag 6/7, gebaut, wartet auf Test): Step-Pads (Build 1), GROOVE raus.** Neuer Knopf in der Transportleiste (`IconId::StepPads`, `TransportSlots::pads`, zweite Reihe nach dem Clip-Editor-Knopf; einreihig nach Browser/Stift) schaltet das Setting `stepPadsBelow`: die **Step-Pads** (`src/ui/step_seq/pads.rs`, 4×4, Seiten zu je 16 Steps) ersetzen die Tastatur (`MainScreen::editor_below` wird dafür mitgesetzt, nie zusammen mit `clipEditorBelow`; nur auf Drum-Kanälen). Sie zeigen die im Step-Sequencer gewählte Zeile (`StepSeqView::selected`) desselben Clips: Tipp setzt/löscht und spielt den Step an, **langer Druck hält den Step fest** (Einrasten, weil egui nur einen Finger als Zeiger kennt; erneuter Tipp lässt los). Solange gehalten: **jeder im Rack bewegte Parameter wird auf diesen Step gelockt** (Host `drum_editor::show_step_pads`: Vergleich der Rack-Werte mit `Held::shown`, `Clip::set_lock`; ein auf den Standardwert zurückgesetzter gelockter Parameter verliert den Lock = Doppeltipp auf den Knopf; beim Loslassen kommen die gespeicherten Werte zurück). Neue Knöpfe **CLEAR** (entfernt alle Locks des gehaltenen Steps) und **SHIFT** (links neben Undo, noch ohne Funktion). Lock-Lane: Tabs entstehen automatisch je gelocktem Parameter (+ „+“-Tab, seitlich scrollbar). GROOVE (SWG/GRV, `StepAction::RowSwing`, `edit::row_swing*`) ist wieder entfernt. Bekannt/offen: Build 2 = Sample-Pads per langem Druck auf den Pads-Knopf (Popup Sequence/Pads), Vorhören mit springenden Reglern bei stehender Wiedergabe; Locks klingen laufend erst nach dem Loslassen (Engine-Neuaufbau, `song_edited(true)`); `focus::interact` für CLEAR/SHIFT störte die Editor-Tasten-Tests, deshalb plain `ui.interact`.
- **ÜBERGABE (Ende MSEG, Tag 6, 4.12., Rücksprung `f67060f`, APK-Lauf 47381203572):** Der MSEG ist fertig und vom Besitzer getestet (Builds 7–15). Zusätzlich nach Paket 29: **Free-Loop in Hz** (Trigger-Eintrag `Free`, nur bei Loop; 0,01–50 Hz; Rate-Dropdown ausgegraut), **fünfter Regler** = Threshold (Audio) / Hz (Free) / Rate-Multiplikator x 1/8–x 4 (sonst), **wartende Punkte** (Envelope/One-Shot im Leerlauf zeigen Playhead und Ring-Punkt am Start, das Ziel hält das Ende), **Envelope+MIDI startet bei jeder Note**, die bei den Instrumenten ankommt (auch Arp-Schritte, `note_hits` in `src/audio_engine/`). Technik: `Modulation` hat ein Feld `slot` (MSEG-Seite), Songformat `HDM2` (alt `HDMd` wird weiter gelesen), MSEG-Modul hat 1 + 3×63 Parameter (`crates/audio/src/mseg.rs`: `page_base`, `MsegBank`). README hat einen Abschnitt „Fork additions: MSEG modulator". **Nächste Schritte (Vorschläge, mit dem Besitzer abstimmen):** mehr als 16 Punkte, mehrere Ziele je Seite, alte Modulationssysteme (Modulator, Snake, Mod-Matrix) angleichen. **Arbeitsregel neu (Besitzer):** nach jedem Build immer den Link zur APK nennen (https://github.com/ootomekkoo/honeydew/actions/runs/<Lauf-ID>) und eine Push-Nachricht senden.
- **Paket 29 (MSEG Builds 7–12, bewährt, Rücksprung `5ad4a12`):** Kurve sauber bei dichten Punkten, Mindestabstand (0,2 % bei Raster aus), Lupe (wie Analyzer), Stift (Freihand), Reset-Wort, drei MSEG-Seiten (Tabs 1 2 3, Off-Wort, eigene Farbe/Ziel je Seite, 10 Farben), Seitenfarbe auf Reglern, Copy/Paste pro Seite, Ring-Punkt auch ohne Transport. Songformat: neuer Abschnitt `HDM2` (mit Seite). Alte MSEG-Testsongs laden nicht. Offen: README-Notiz, Angleichen der alten Modulationssysteme, evtl. mehr Punkte / mehrere Ziele je Seite.
- **Paket 28 (MSEG Builds 4–6, bewährt, Rücksprung `acd480b`):** Build 6 vom Besitzer getestet: Amount/Ring/Haptik/Modi/Trigger ohne Transport gut. Offen für Build 7: (1) Kurve bei eng liegenden Punkten (Grid 1/32) nicht sauber, Screenshot folgt vom Besitzer, (2) Trigger-Dropdown: nicht wählbare Einträge ausgrauen statt zurückspringen, (3) später Freihand-Zeichnen.

- **Paket 27 (MSEG Build 2, gepusht, APK läuft):** Skew pro Segment statt Bezier, neue Regler Smooth/Phase/Skew, Farbe wählbar (Standard Grün), Dreieck als Standardkurve, Kurvenfenster über volle Breite, Dest als Dropdown (zwei Dropdown-Reihen), Raster mit waagerechten Linien, Fläche per Mesh. Alte MSEG-Module aus Paket 26 passen nicht mehr (neu anlegen). Danach: Trigger-Build (Noten starten die Kurve, Audio/MIDI moduliert auch gestoppt).

- **Paket 26 (Tag 6, 3.12., gebaut, wartet auf Test): MSEG-Modul (Id 1010) und eingeklappte Modul-Kategorien.** Neuer Plan des Besitzers (ersetzt den Link-Plan): **ein schlankes Modul, eine Seite, keine Popups, keine Tabs, genau ein Ziel**; drei LFOs/Hüllkurven = drei MSEG-Module hintereinander im Rack, jedes mit **eigener Farbe nach Rack-Reihenfolge** (violett, grün, orange, cyan; `panels::fx::mseg::accent`, Flag `MSEG_SLOT`). Das Link-System (`ModLink`, `HDMx`, Link-Popup aus Paket 25) wurde **zurückgebaut** (Commit `fa1ca9f`, kein Force-Push; Snake Stufe 2 aus Paket 24 bleibt). Gebaut:
  - **DSP** `crates/audio/src/mseg.rs`: Kurve aus bis zu 16 Punkten mit **kubischen Bezier-Segmenten** (vier Griff-Zahlen a, b, c, d je Segment, y als Funktion von x gelöst mit festen Newton-Schritten, keine Allokation); Mode **Loop (LFO) / One-Shot (Envelope)**; Trigger **Sync** (Phase = Song-Beat) und **Audio** (Transient über dem Threshold startet den Zyklus neu); Rate 4 Bars bis 1/32 plus Triolen; **Amount −100…+100 %, Polarity Unipolar/Bipolar** (Bipolar: Amount × (2y−1)). Die Kurve liegt in den **Modul-Params** (Punkte, Griffe), daher hört man jede Änderung sofort ohne Engine-Neuaufbau. Registrierung wie der Modulator (`lib.rs`, `analysis::mseg` liefert Wert und Phase fürs Panel).
  - **Panel** `src/panels/fx/mseg.rs` im EG-Layout des GM Synth: Kurve oben über die Breite, rechts schmale Dropdown-Spalte (Mode, Trigger, Rate, Grid), unten Knobs (Amount, Polarity, Threshold nur bei Audio). Bedienung: **Tippen auf leere Fläche setzt einen Punkt** (Raster-Snap in x), **Ziehen** bewegt Punkte (Enden bleiben bei x = 0 und 1), **Doppeltipp** löscht, der gewählte Punkt zeigt seine **Bezier-Griffe**; Leiste unter der Kurve: Shapes **Duck, Down, Up, Gate** und **DEST** (öffnet das Zielmenü des Racks wie beim Snake, **jedes Modul des Kanals**, zeigt den Zielnamen). Playhead und Punkt laufen mit dem Audio.
  - **Ring am Ziel-Regler** in der Farbe des MSEG, Länge = Amount (negativ nach unten), Punkt = Stand des Reglers (`ui::rack::rings`, `PanelState::rings`, `Control::modulation`). Single Source of Truth: Ziel in `file.modulations` (`HDMd`), Amount/Polarity nur im Modul; der Ring liest beides von dort.
  - **Modul-Auswahlfenster:** Kategorien starten **zugeklappt** mit kleinem Pfeil, ein Tipp klappt auf (`ModulesBrowser::fold_all`, `RowKind::Group`, `Entry::Section`); die Suche zeigt weiter alle Treffer.
  - **Feedback zu Paket 26 (Besitzer, 3.12.), noch nicht umgesetzt, Screenshot und weitere Anpassungen im Freitext folgen:** (a) Layout passt nicht: die **Kurve soll oben die ganze Breite der Karte füllen**, mit einem **Expand-Knopf wie im Slicer**; (b) **Bezier-Griffe kleiner als die Segmentpunkte, Segmentpunkte einen Hauch kleiner** als jetzt; (c) die **Shape-Knöpfe (Duck/Down/Up/Gate) sind überflüssig**, sie nehmen nur Platz; (d) **DEST-Knopf darf außerhalb des Fensters (der Kurve) liegen**; (e) **One-Shot und MIDI-Trigger sollen auch bei gedrückter Note laufen** (heute bekommt das Modul keine Noten: Engine-Verdrahtung wie beim Snake-Trace nötig); (f) **Fehler: beim Audio-Trigger läuft der MSEG (Anzeige), moduliert aber den Zielparameter nicht**. Vermutung zu (f), noch ungeprüft: die Engine moduliert Ziele **nur bei laufendem Transport** (`audio_engine/modulation.rs`, `modulate(on, ..)`), der Audio-Trigger läuft dagegen auch gestoppt. Zu klären: Test mit Transport an; falls es dann geht, ist es ein Verhaltenspunkt, kein Fehler (Entscheidung des Besitzers, ob der Audio-Trigger auch gestoppt modulieren soll).
  - **Plan für Build 2 des MSEG (mit dem Besitzer abgestimmt, 3.12.; wartet auf sein Go und auf weitere Freitext-Anmerkungen, vor allem zu DEST):**
    - **Layout (Screenshot des Besitzers):** Kurvenfenster über die ganze Kartenbreite mit kleinem Rand, **Expand-Knopf wie im Slicer**; darunter **eine Reihe mit allen Dropdowns** (Mode, Trigger, Rate, Grid, Polarity, DEST noch offen) im bekannten kompakten Dropdown-Design, nur so breit wie nötig; ganz unten **eine Reihe Knobs in GM-Synth-Größe**. Shape-Knöpfe weg (Ziel steht im Kartenkopf).
    - **Kein Bezier mehr** („zu fummelig“): die Griffe fallen weg, die Segmentparameter werden zu **Skew pro Segment**. Knobs: **Amount, Skew, Smooth, Phase/Offset** (+ Threshold bei Audio). **Skew wirkt auf das angetippte Segment** (ohne Auswahl auf alle); Punkte bleiben ziehbar, Punkte einen Hauch kleiner.
    - **Raster:** auch **horizontale Linien**, Punkte rasten in x und y ein; ein Grid-Dropdown für beide Richtungen.
    - **Farbe:** Grün wie der EG des GM Synth als Standard (`Accent::Envelope`), **Farbe je MSEG wählbar** (Dropdown); der Ring am Ziel nutzt dieselbe Farbe.
    - **Darstellung:** Fläche unter der Kurve immer sauber gefüllt (Fehler: `convex_polygon` bei gekrümmter Kurve; stattdessen senkrechte Streifen); der laufende Punkt so klein wie im EG des GM Synth.
    - **Trigger (Build 3 danach):** Noten des Kanals an den MSEG (wie Snake-Trace): **jede Note startet die Kurve neu**; One-Shot läuft durch und hält das Ende, Loop läuft bis die letzte Note los ist. **Audio-Trigger (und MIDI) wirken auch bei gestopptem Transport** (Engine moduliert sonst nur bei laufendem Transport, `modulate(on, ..)`; das war die Ursache des „moduliert nicht“-Fehlers).
    - **Danach:** Fullscreen-Editor über den Expand-Knopf (Hochformat nur auf die Breite skaliert), Freehand-Zeichnen zuletzt; Ring genauer (bipolar beidseitig, am Basiswert verankert); Altsysteme angleichen; README/RELEASE_NOTES.
  - **Noch offen (nächste Builds):** (1) **MIDI-Trigger** (Neustart bei Note-On; Audio-Module bekommen heute keine Noten, braucht Engine-Verdrahtung wie beim Snake-Trace; bis dahin läuft „MIDI“ wie Sync), (2) **Fullscreen-Editor** (Erweitern-Knopf, im Hochformat nur auf die Breite skaliert), (3) **Freehand-Zeichnen** (wie im Automation-Panel, zuletzt), (4) Ring genauer (Bipolar zeigt nur eine Seite, Bogen hängt am angezeigten statt am Basiswert), (5) Altsysteme angleichen. Der alte Modulator bleibt daneben.
  - **Umgebung:** Für `cargo` in der Cloud `apt-get update` und `libasound2-dev libxkbcommon-dev libwayland-dev libclang-dev` installieren, `rustup target add wasm32-unknown-unknown`.
- **AKTUELLER PLAN (Besitzer, 4.12.) – bitte zuerst `ROADMAP.md` Abschnitt A lesen:** Modulares Rack (Wavetable Osc, Mod, später Stimmen-Module, Signalfluss von oben nach unten, Spuren-Bus). **Der komplette frühere Plan und die Snake-/GM-Synth-Wünsche weiter unten sind zurückgestellt.** Reihenfolge: (1) Besitzer sucht UI-Bausteine per Screenshot aus und nennt die Größen (Einheiten offen, kein U); danach `UI_BAUSTEINE.md`; (2) Claude macht den kleinen Bus-Test in `crates/audio` (FM Stimme für Stimme, ohne Allokation, CPU-Vergleich); (3) Modul „Wavetable Osc" in Fragerunden abstimmen; (4) Modul „Mod". Immer mit Fragen-Panel, so viele Runden wie nötig. Arbeitsbranch: `claude/rack-architektur-…`.
- **ÜBERGABE für die nächste Sitzung (Besitzer, 2.12.): ein Punkt offen (Nr. 2), Nr. 1 ist erledigt.**
  1. **Erledigt (Besitzer, 2.12.): Die Modulationsanzeige an den Zielreglern funktioniert**, der Punkt ist abgehakt. Er ließ sich im Code nicht nachstellen; die Tests `a_snakes_target_on_the_gm_synth_card_follows_the_engine` und `every_effect_knob_in_view_follows_a_snakes_modulation` bleiben als Absicherung. Merke: Ein Regler am Anschlag kann nur in eine Richtung ausschlagen (die Modulation wird auf 0 bis 1 begrenzt).
  2. **Der zweite Punkt kommt vom Besitzer im Freitext zu Beginn der Sitzung** (er hat ihn noch nicht genannt).
  **Update (4.12.):** Der zweite Punkt war die Idee **Track-Stacks (Ordnerspuren)**. Sie steht in `ROADMAP.md` (Kategorie 1, UI), noch nicht abgestimmt oder gebaut. Der Besitzer überlegt sich den nächsten Build noch.
  **Update (4.12., später): Neue Richtung „Modulares Rack"** (Entwurf in `ROADMAP.md`, Kategorie 5, abgestimmt, noch nichts gebaut): Wavetable Osc + Mod + später Stimmen-Module, Signalfluss von oben nach unten, Spuren-Bus pro Kanal, Zwischenregel „nur Mod und Stimmen-Module zwischen Modulator und Carrier, Effekte dort ausgegraut", Arp-Schalter am Mod-Modul, Altes bleibt unverändert. **Paket A (Balance, FM/Ring im GM Synth) wurde verworfen**: zwei lokale Commits (`2227cd6`, `41ec320`) liegen nur auf dem lokalen Branch `claude/gmsynth-modulation-1796410004`, nicht gepusht; die Erkenntnisse (Equal-Power-Balance mit `cos`/`sin`, FM/Ring ohne direkt hörbaren Modulator, weicher Übergang statt harter Schwelle) fließen in den neuen Osc. Die früheren Wünsche zum GM Synth (MAP/Routing, Tabs, Wavetable-Import, Filter-Ausbau) bleiben als Ideen, bis klar ist, ob sie im Rack-Modul statt im GM Synth landen. Arbeitsbranch: `claude/rack-architektur-…` (von `claude/honeydew-fork-fortsetzung-izoi1j`).
  Danach offen bei Snake: Ziele 2 und 3 mit Tabs, Glättung zwischen Schritten, live gespielte Tasten durch Snake (laufen heute unverändert durch).
- **Paket 24 (Tag 5, getestet, Rücksprung-Punkt `90f9c5b`): Snake Stufe 2, Modulation durch die Custom-Seite (ein Ziel).** Feedback: Aufleuchten, Button-Zeile, Speed, ausgeblendete Schritte, Scale-Einrasten und Haptik passen; Ziel-Popup und Name funktionieren, nur die Anzeige an den Zielreglern (siehe Übergabe). Die 16 Custom-Werte steuern pro Schritt einen Parameter eines Moduls **hinter** Snake im Rack: Offset `(2v − 1) · M.Amount` (neuer Parameter `snake::MOD_AMOUNT`, ersetzt auf der Custom-Seite den Swing-Regler, heißt dort „M.Amount"). Technik: `SnakeStep::offset` im Trace → Slab (4 Werte) → `audio_engine/modulation.rs` (Snake ist eine Quelle wie der Modulator; `Modulation` im Kanal, `wired`/`runs` nehmen SNAKE). Ziel wählen: **langer Druck auf „Custom"** → Flag `SNAKE_TARGET` → `RackPanel::snake_menu` (erst Module hinter Snake, dann Parameter, wie das Lock-Menü; `Clear target`). Die Seite zeigt den Parameternamen statt „Custom", wenn er in den Container passt (`SNAKE_TARGET_TEXT`); der Kartenkopf nennt das Ziel wie beim Modulator; der Regler am Ziel bewegt sich mit. Dazu: Aufleuchten nur solange der Ton klingt (`SnakeFlash`), Button-Zeile über die ganze Breite (Random All links über den Seiten), Speed ohne „n", Schritte hinter Steps ausgeblendet (`snake::active_cells`), Notes-Regler rasten auf die Tonleiter (`snake::snap_value`), Haptik (Tippen, Buttons, Seitenwechsel, Notenwechsel). **Offen für später:** Ziele 2 und 3 mit Tabs, Glättung zwischen Schritten, Live-Tasten durch Snake.
- **Paket 23 (Tag 5, in Arbeit): Snake-Oberfläche nach dem Feedback.** Raster-Knöpfe sind jetzt die App-Bogen-Regler (`widgets::paint_arc_dial`, aus `paint_arc_knob` herausgelöst); der **spielende Schritt** wird im Raster markiert (`NoteEffectTrace::Snake`, `analysis::snake`, `snake::SnakeStep`: die Engine meldet wie beim Arpeggiator die Position nach dem Transport-Beat); Seiten-Liste als **dunkler Container** links, bündig mit dem Raster; flache Buttons ohne Rahmen in der obersten Zeile (Random, Reset, Random All, Reset All) plus Erweitern-Knopf; Dropdowns im kompakten App-Stil; Steps, Shift, Octave, Range, Gate, Swing in **einer** Reihe kleiner Regler; **zwei Größen**: kompakt (Standard, 20 U) und erweitert (26,5 U) über den neuen Parameter `LAYOUT` (`snake::LAYOUT`, `fx::snake::height`, `rack::card_height`). Snake-Songs ohne `LAYOUT` laden (fehlende Parameter bekommen Standardwerte). Nachbesserung nach dem ersten Test: Der spielende Schritt blieb unsichtbar, weil Snake im Engine-Meter-Verzeichnis fehlte (`audio_engine/mod.rs`, `traced`); ausgeschaltete Schritte sind ganz dunkel; Button-Schrift 10 pt; Dropdown-Reihen niedriger (kompakt 19,2 U, erweitert 25,6 U).
- **Paket 23 (Tag 6, in Arbeit, noch nicht bestätigt): Step Sequencer – SEQ-Streifen, Polyrhythmus, Chance; Bounce-Ordner.** (1) Pad-Längen neu und einfacher: `ClipFileState::pad_cycles` (`PadCycle {pad, len_ticks, offset_ticks}`, Chunk `HDLn`), die Pads laufen **freilaufend** ab Clip-Start (`Clip::drum_plays`, Engine `drums::played`; ein 7er-Pad in einem 16er-Pattern zählt über die Durchläufe weiter). Raster zeigt Wiederholungen blass (`edit::display_cells`), Taps auf Wiederholungen bearbeiten das Muster (`fold_cells`). (2) SEQ-Streifen `src/ui/step_seq/strip.rs` (LANE LEN/OFS, EUCLID HIT/ROT/SET, RANDOM DEN/VAR/ROLL/MUT, SHIFT </>/CLR), Reiter „SEQ“ neben dem Graph-Reiter, Platz über `GraphLane::reserve`. (3) `Event::Drum.chance` (0–100 %, EVN2 @19 = 100−chance), Graph-Lane-Eintrag „Chance“, Entscheidung beim Aufbau (`Event::chance_plays`, Hash, nichts im Audio-Thread). (4) Bounce landet in `My Recordings/<Songname>/`. **Runde 2 (Feedback):** Streifen höher/größer (`STRIP_H` 2.9), seitlich scrollbar, Haptik, Reiter mit eigenem Versatz (`SeqStrip::tab_shift`, nicht gespeichert), Live-Vorschau HIT/ROT/DEN (`final_edit`), Würfel `StepAction::RandomProp` (folgt dem Graph-Lane-Reiter), Raster/Timeline zeigen Wiederholungen (`display_cells`, `plays_to_draw` über `drum_plays`), `unlink_loop` schreibt Zyklen aus. Bekannt: Clip-Teilen (`slice`) kennt die Zyklen noch nicht. **Noch offen:** P-Locks (Rack-Parameter) für Drum-Treffer im Velocity-Panel (Engine `locks.rs` nur für Notizen-Lanes; Lock-Lane wie im Piano Roll samt `reconcile`), Rahmen um den klingenden Schritt (nach dem Test), Lane-FX.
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

## Archiv: früherer Abschnitt 0 (Tag 10, 12.12.)

### Aktueller Stand (Tag 10, 12.12., Rücksprung-Punkt `5df93f9`) und ÜBERGABE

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

