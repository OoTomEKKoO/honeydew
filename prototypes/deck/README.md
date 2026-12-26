# DECK: die ganze App als ein Gerät (Entwurf, nicht gebaut)

Auslöser (Besitzer, 23.12.): kein Scene-View, nicht zwölf Wege für dasselbe, wenig Platz in der Leiste, Module zu groß, modulares Arbeiten
auf dem Handy zu mühsam, Noten auswählen hakelig, Klaviatur zu schmal, Look steril. Gewünscht: Kanalzug auf jeder Spur, Pads mit Sequencer,
P-Locks durch Halten und Drehen, Hardwaregefühl. Bilder: `SCALE=1 node prototypes/deck/draw.js [filter]`; `heute/` sind echte Bilder der App.

## Die drei Regeln
1. **Oben sehen, unten anfassen.** Display oben (SONG, NOTES, SOUND, MIX), darunter acht Regler, eine Knopfreihe, 16 Pads. Es ersetzt das
   heutige untere Panel (Klaviatur, Rack, Clip-Editor), es kommt nicht dazu.
2. **Halten + Drehen.** Was gehalten wird, bestimmt, wem die Regler gehören: Schritt = P-Lock, MOD-Quelle = Modulation, Spur = ihr Kanalzug,
   REC = Motion, Noten = Auswahl, Capture = Schnappschuss.
3. **Eine Form.** Jedes Modul ist ein Display-Bild plus Seiten zu acht Reglern.

## Bilder
1 Gerät · 2 Pads · 3 Halten + Drehen · 4 Noten · 5 Kanalzug und Mix · 6 Modulfamilie · 7 Modulkette · 8 Shape und Capture · 9 Platz und
Querformat · 10 Licht, Weg, Klick

## Was im Code schon da ist
- Regler drehen mit einem zweiten Finger: `src/ui/widgets/mod.rs`, `other_finger` (#68). Die Pads müssen Finger selbst lesen, wie die Klaviatur.
- Tonleiter, Akkorde, Drum-Pads (Klaviatur-Modi); Chance und Repeat je Drum-Hit; Slicer; MSEG, Random, Snake; Haptik; Automation; Loop-Bereich.

## Was neu ist und Risiko hat
- **P-Locks:** Der alte Versuch (Commit `54521d8`) scheiterte an drei Dingen: Der Schritt rastete beim Halten ein, weil nur ein Finger zählte;
  Locks klangen erst nach dem Loslassen; Bedienung über Menüs und eine eigene Lane. Die neue Fassung ist erst gut, wenn man den Lock schon
  beim Drehen hört. Das ist zuerst als kleiner Prototyp zu beweisen.
- **Kanalzug:** neue Klangbausteine am Ende jeder Spur (Drive, Filter, EQ, Kompressor), Format-Feld mit neutralen Standardwerten.
- **Modulkarten:** Jede Karte muss auf Seiten zu acht umgeordnet werden, eine nach der anderen; alte Karten bleiben so lange benutzbar.
- **Capture als Klang:** dauernd laufender Puffer, nicht geprüft. Modul-Vorhören im Loop und Stummschalten am Taktende: nicht geprüft.
- **Material:** Verläufe und Schatten als vorberechnete Texturen, Bildrate auf dem Handy messen.

## Reihenfolge (Vorschlag)
A Regler, Pads und Knopfreihe im neuen Look mit den vorhandenen Funktionen (abschaltbar) · B Noten-Werkzeug und Auswahl · C Kanalzug ·
D P-Locks (Prototyp zuerst) · E MOD-Geste · F Module, je zwei pro Build · G Shape und Capture

## Rückmeldung des Besitzers und zweite Runde (`look.js`, Bilder `look_1` bis `look_5`)
„Extrem durchdacht", gefällt sehr. Wünsche: Haptik extrem genau auf die Bedienung abgestimmt und vielseitig, alle Panels gut erreichbar,
andere Farben, schönere Knobs und Pads, vorhandene Errungenschaften wie die Wavetable-Ansicht nicht verlieren, nicht alles neu zeichnen.
- `look_1_themes`: GRAPHIT, NACHTBLAU, BERNSTEIN, PORZELLAN, SALBEI, HONEYDEW. Die Wavetable-Ansicht ist das echte Bild der App
  (`heute/tint.py` färbt es je Thema). In der App hieße das: ihre festen Farben kommen aus dem Theme (`src/panels/fx/wavetable_osc.rs`).
- `look_2_regler`: RIFFEL, ALU, CREME, LED. `look_3_pads`: KANTE, SILIKON, PEGEL, GLAS (Empfehlung: KANTE beim Spielen, PEGEL bei Schritten).
- `look_4_haptik`: Stärke folgt Wert, Lautstärke, Klang. Vorhanden: 15 Muster in `src/haptics.rs`. Neu: `play` braucht eine Stärke je Aufruf.
- `look_5_wege`: **ersetzt die Anordnung aus Bild 1:** Ansichten (dazu BROWSE) als Tastenreihe über den Reglerseiten statt oben im Display.
  Tippen = wechseln, halten = kurz hineinschauen, wischen = nächste, aktive Taste nochmal = letzte Ansicht.
Zeichnen: `SCALE=1.5 node prototypes/deck/look.js [filter]`.

## Dritte Runde: neue Oberfläche (`skin.js`, Bild `skin_1`)
Besitzer zu `look_1` bis `look_3`: Skin, Pads und blasse Farben „sehen nach Spielzeug aus". **Diese sechs Themes und vier Pad-Arten sind damit
abgelehnt**; Anordnung, Haptik (`look_4`) und Wege (`look_5`) bleiben. Neu: fast schwarz, enge Fugen, kleine Radien, kleine Schrift oben links,
Farbe nur als kleines sattes Licht, keine gefüllten Tasten. Pads zur Wahl: LEISTE, FUGE, SCHIRM. Wartet auf Rückmeldung.

## Vierte Runde: weicher (`skin_2`)
Besitzer zu `skin_1`: „Richtung deutlich besser, Pads und Knobs sind besser", aber **kein tiefes Schwarz, keine harten Kanten**; weitere Skins
können später kommen. `skin_2` = Anthrazit, runde Kanten, weiche Schatten statt Linien (`SOFT` in `skin.js`). Das ist die Grundlage.
Alle Farben kommen aus einer Liste, damit spätere Skins nur neue Werte sind. Pad-Art (LEISTE empfohlen) noch nicht entschieden.

## EIN BILDSCHIRM (nach der Enttäuschung über Build 1) – VORSCHLAG, nicht gebaut
`one.js`, Bilder `one_1` bis `one_4` (`SCALE=1 node one.js`). Regel des Besitzers: „Wenn wir andauernd die Ansicht wechseln müssen, ist es im
Vergleich zu vorher nicht besser.“ Darum: keine Ansichtstasten, keine Tab-Zeilen, kein PLAY / STEPS / EDIT. 16 Schritte und 12 Pads stehen gleichzeitig da;
acht feste Regler (PITCH, COLOR, CUTOFF, RESO, ATTACK, DECAY, SPACE, LEVEL) in jeder Spur; das Display zeigt immer den Loop und darunter, was zuletzt
gedreht wurde. TRACK, SOUND, COPY, CLEAR wirken gehalten; Display nach unten ziehen zeigt den Song. Zu klären: Spurwahl A (Zeile im Display) oder B (TRACK);
wohin CUTOFF, SPACE usw. greifen, wenn die Spur kein Filter oder keinen Hall hat; Ort für lange Noten und feines Bearbeiten.
