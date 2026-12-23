# PLAY: Spielflächen und Groovebox-Gefühl (dritter Entwurf, nichts gebaut)

Baut auf `prototypes/session` auf (dieselben echten Bildschirme, Bausteine in `session/parts.js`). Neu zeichnen:
`node prototypes/play/draw.js [Filter]`.

| Bild | Ideen |
|---|---|
| `play_1_trommeln_harmonie.png` | **ROLL:** quer = Wiederholung (Schlag bis 1/32), hoch = Lautstärke. **HARMONY:** Akkorde der Tonart, hell = passt als Nächstes, oben = reicher, unten Bass-Reihe. |
| `play_2_gleiten_spannung.png` | **GLIDE:** Saiten der Tonart, hoch = Macro. **BUILD:** runterziehen baut Spannung auf, loslassen = Drop am Taktanfang. |
| `play_3_fangen_formen.png` | **CAPTURE:** die App hört immer mit, letzte 1/2/4/8 Takte als Clip. **SHAPE:** Dichte, Swing, Akzent, Verschieben, Zufall, Evolve, ohne das Original zu ändern. |
| `play_4_kreis_bewegung.png` | **ORBIT:** Loop als Ringe, eigene Länge je Spur. **MOTION:** Reglerbewegung wiederholt sich als Automations-Clip. |
| `play_5_quer_dex.png` | Querformat für zwei Daumen, DeX mit allem gleichzeitig. |
| `play_6_optik.png` | Drei Looks: RUHE, GERÄT, GLUT. |

Nicht geprüft: ob die Engine am Taktende sauber umschaltet, Latenz der Wiederholung bei ROLL, Mehrfinger-Bedienung über zwei
Flächen gleichzeitig (egui kann das nicht allgemein, siehe Ideen-Parkplatz in `ROADMAP.md`).
