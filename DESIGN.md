# Gestaltungsregeln („Gehäuse-Theme“)

Vor jedem neuen Bild und jeder UI-Änderung lesen. Stand 29.12., zusammengeführt aus allen Entscheidungen des Besitzers; bei Widerspruch zu älteren
Texten gilt diese Datei. Maßstab ist der **Drum-Editor** („so gut gelungen“). Sagt der Besitzer „Gehäuse-Theme“ zu einem Bildschirm, wirkt der wie
ein Fremdkörper und muss angepasst werden.

## Leitbild

Die App sieht aus wie **ein echtes, massives Gerät**: ein Stück mattes Metall, in das Fenster und Mulden eingelassen sind.

- Materialien wirken echt und schwer. **Nichts schwebt**, nichts ist aufgesetzt, nichts überlappt.
- **Minimalistisch und eindeutig.** Kein Spielzeug, kein Comic, kein Neon, kein Pastell, kein tiefes Schwarz, keine harten Kanten, keine Serifen.
- **Licht nur, wie es echte Hardware hat.** Kein Schein drumherum; lieber kein Effekt als ein unechter.
- **Kein Funktionsverlust, keine kleineren Knobs.** Mehr Inhalt = Reiter, nicht kleiner und nicht höher.
- **Bilder unterstützen, sie sind nie Selbstzweck** (siehe „Bilder im Modul“).
- Lob als Richtung: die Balken-Wellenform, „Session Gray“, der Soundbrowser, die alten Osc-Overlays (DETUNE usw.).

## Bauteile (alles über `src/ui/widgets/gear.rs`, nie selbst zeichnen)

| Teil | Regel | Code |
|---|---|---|
| **Platte** | Graues mattes Metall mit feiner Körnung, Licht von oben, von Rand zu Rand. Zwei Platten trennt nur eine dünne dunkle Fuge mit heller Unterkante. | `metal`, `joint`, `shelf` (Kante, unter die etwas fährt) |
| **Fenster** | Dunkles Glas für alles, was man sieht statt drückt. In die Platte **eingelassen, nie aufgesetzt**: oben Schatten, unten ein Hauch Licht. **Mitten im Fenster steht kein Gehäuseteil und keine Metalltaste.** | `glass`, `sunk_hole` + `sunk_rim`, `well` |
| **Mulde** | Dunkle flache Vertiefung. Jede Taste sitzt in einer, zusammengehörige teilen sich eine. | `trough`, `milled_row` (Rinnen für PARTS, LOOP, CUT, FADE …) |
| **Taste** | **Aus = Metallkappe. An = dunkle Mulde mit Schrift oder Symbol in Spur- oder Zustandsfarbe.** Kein Strich, kein Schein. Im Theme-Editor gibt es andere Arten; darum immer die gemeinsamen Funktionen nehmen. Ausnahme PLAY im Transport: Dreieck immer grün. | `key_cap` + `key_ink`, `raised`, `seated` |
| **Auslöser** (SAVE, EDIT …) | Immer Metallkappe in einer Mulde, nie nur Umriss oder nur ein Wort. **Löschtasten haben rote Schrift.** | `settings_tab::text_key`, `key_row`, `sheet::deletes` |
| **Listenfeld** | Jedes Feld, das eine Liste öffnet: **Mulde** mit kleinem Namen, Wahl und Listenzeichen rechts, nie eine Metallkappe. Texte müssen hineinpassen. | `widgets/pick.rs` (`pick::pick`), `list_sign` |
| **Knob** | Metall, Striche außen leuchten bis zum Wert, Name oben, Wert unten. Modulationspunkt und Ring in der Farbe des Modulators. | `knob_face` |
| **Slider, Fader** | Überall dieselbe eingelassene Bahn und die Metallkappe des Mixers. | `slider`, `level`, `mix_fader` |
| **Pegel** | Kleine Lampen. | `lamps` |
| **Griff** | Schmal, aus Metall, Teil der Schiene oder des Rahmens; Fingerfläche viel größer als das Bild. Der Playhead ist ein Metallstab mit schmalem Griff (rot bei scharfer Aufnahme) und endet an der letzten Spur. | `timeline::slim_grip`, `grip` |
| **Wellenform** | Feine Balken in **einer** Farbe und **einer** Helligkeit, echter Ausschlag. Beim Zoomen ruhig. | `wave_bar` |
| **Rundung** | Immer glatt, nie stufig. | `slab` |

Schrift auf Metall mit `engraved`, im Glas mit `ink`. Auf hellem Metall dreht `src/ui/contrast.rs` Schrift ins Dunkle.

## Farbe und Schrift

- **Eine Palette mit 16 Farben für die ganze App** (`theme::Tint`), nie zwei gemischt. Keine festen Farben im Code: `gear::tint`, `gear::hue`; Auswahl
  immer `gear::swatches`. Normal ist MATT.
- Farbe nur für Werte, Zustand und Spur. **Loop ist immer gelb.** Jeder Sample-Typ hat überall dieselbe eigene Farbe (`modules_browser::tag_color`),
  jede Modulatorart auch (`mod_bar::color`).
- Trackfarbe am Spurkopf: eine kurze Linie im Metall. Gruppen: die ganze Gruppe liegt eine Stufe tiefer, mit feiner Linie in Gruppenfarbe.
- Tasten in Großbuchstaben, nie überlappend. Vier moderne, technische Schriften (`src/fonts.rs`).
- Neue Bildschirme immer in einem dunklen **und** einem hellen Theme ansehen (Graphite 9, Silver Deck). Themes bestehen aus `theme/look.rs` (`Look`).
- Der Theme-Editor zeigt in seiner Vorschau alles, was man dort ändern kann (`theme_picture.rs`), und darf nichts Unrealistisches zulassen.

## Aufbau des Bildschirms (Hochformat zuerst)

Kopfplatte → PARTS → LOOP → Lineal → Raster → Panel (Editor, Rack, Mixer, Browser) → MOD-Leiste (wenn an) → Transportplatte → Klaviatur oder Pads.

- **Die Transportleiste ist fest.** Nur Klaviatur und Pads liegen darunter und schieben sie hoch. Alles andere setzt oben auf ihr auf, im gleichen dünnen
  Metallrahmen mit runden oberen Ecken; der obere Rand ist der Griff.
- **Panels stapeln sich** in der Reihenfolge, in der man sie antippt (noch nicht erfüllt, siehe `FORK_STATUS.md`, Aufgabe 1): das zuletzt getippte liegt
  vorn, sichtbare Teile dahinter bleiben bedienbar, nichts schließt sich ungefragt. Die Taste eines offenen Panels ist an; ein Tipp darauf schließt es,
  auch wenn es hinten liegt, ohne es nach vorn zu holen. **Berührungen gehen nie durch ein Panel hindurch.**
- **Eine Öffnungshöhe:** alles öffnet genau ein Modul hoch (`split::ONE_U`), nur der Drum-Editor so hoch wie seine Spuren. Zwei Module und ganz sind
  leichte Einrastpunkte beim Höherziehen. Beim Kleinerziehen wird nur Raster oder Liste kürzer.
- **Drei Modulhöhen** (`panels/mod.rs`): `HALF_BLOCK`, `BLOCK`, `DOUBLE_BLOCK` (nur Sting, alter Slicer, Snake groß). Neue Module und alle Modulatorfenster:
  **ein Block**.
- **Schließen:** jedes Fenster sinkt als ein Stück hinter die Transportleiste (`leaving.rs`). Im Querformat ebenso von unten nach unten.
- **Bewegungen** sind flüssig und ohne Nachspringen; Pads und Tasten gleiten starr wie Hardware.
- **Menüs von unten** sind Metallplatten mit Griffschlitz (`sheet.rs`), kleine Menüs am Clip oder an Noten dieselbe Bauart im Kleinen (`pod`). Das Clip-Menü
  liegt auf der Ebene der Timeline, unter allen Panels.
- **Feste Plätze** (Muskelgedächtnis): gleiche Aufgabe, gleiche Stelle. Nichts klappt von selbst auf.
- **Mehrere Finger** gehen überall: eine Taste halten und gleichzeitig Knobs, Zoom oder Tasten bedienen.
- **Genau arbeiten:** Griff 0,6 s still halten zoomt weich heran. Keine Lupe, kein schwebendes Fenster.
- Was scrollt, fährt sauber unter eine Kante, ohne Schatten. Listen ruhen auf ganzen Zeilen, das Rack auf ganzen Modulen.

| Wo | Was |
|---|---|
| Kopfplatte | links Magnet (Tipp an/aus, Halten Wert), + TRACK · Mitte BPM und Songname · rechts AUTO (Halten: TOUCH/LATCH/WRITE), MAP, KEYS, Menü |
| Transportplatte | MIXER SAMPLES SONG EDITOR RACK · REWIND PLAY REC (Halten: CAPTURE) · UNDO REDO |
| Kopffeld links über den Spuren | Position (Tipp springt), PARTS, LOOP |
| Rack-Kopf | Modulnamen und + in einer Mulde · MOD, Menü, Schließen in einer Mulde |
| Editor | Magnet mit Raster links neben Loop und Lineal · Reiterzeile: 1 Klang, 2 Timing, 3 Einzelheiten, rechts Name, **S**, Schließen |
| Block im Editor | Reiterzeile, eine Knob-Reihe (Lautstärke, Pan, Pitch, Länge/Tempo, Shift, Hold/Human), eine Tastenreihe |

## Bilder im Modul

- Die Wirkung eines Knobs zeigt sich **im Klang oder direkt an der Wellenform**. Kein Vorschaufenster, kein erfundenes Bild, kein Scope, das keins ist.
  Ausnahme, wo es wirklich nützt (Hüllkurve): dann **exakt maßstäblich**.
- Bilder sind **ruhig**: sie ändern sich, wenn sich etwas ändert, und springen nicht.
- Samples als Balken. GRAINS als leuchtende Balken in der Welle. Wavetables als Linien-Landschaft wie im Wavetable Osc, klingende Welle vorn und nie
  verdeckt (Balken für Wavetables verworfen). SPECTRAL als echtes Live-Spektrum.
- Hüllkurven: Vorbild sind Drum-Editor und Wavetable Osc.
- Jeder Knob hat eine **deutlich hörbare** Wirkung über den ganzen Weg. Der wichtigste (SCAN/POSITION) steht links, im Wavetable Osc rechts unten.

## Verworfen (nicht wieder vorschlagen)

Farbbalken oder 3D-Label am Spurkopf · Glow um Schalter oder gewählte Spur · Lichtpunkte und Lichtfenster an Knobs · Balken für Wavetables · Körner als
Berge · Schatten unter gehaltenen Modulen · Clip-Griffe als Beulen · Mini-Tastatur im Preset-Menü · eigener Wavetable-Browser · Rack-Navigator ·
Groovebox-Startbildschirm · Serifenschriften · Distortion als Landschaft oder mit Linien, Kurven aus Samples oder frei gezeichnet · Leisten aus
Gehäusemetall im Fenster (dort ist alles schwarz). **Ruht nur noch im Archiv** (Besitzer, 29.12.): DECK, SESSION/Szenen, PLAY.
