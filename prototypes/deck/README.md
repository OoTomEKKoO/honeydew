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
