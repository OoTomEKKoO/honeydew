# Snake, neuer Aufbau (Entwurf, noch nicht freigegeben)

Bilder: `snake_1.png` (NOTE), `snake_2.png` (MOD und Anzeige am Zielregler), `snake_3.png` (DRAW, TWIN, FOOD). Gezeichnet mit `draw.py`.

- Kern bleibt: 4×4 Schritte, Seiten NOTE, GATE, VEL, CHANCE, RATCHET, MOD, Richtungen, Formen, Tonart. Kein Param fällt weg.
- Eine feste Höhe (eine Einheit), kein Expand mehr.
- Das Feld ersetzt die 16 kleinen Knöpfe: Zelle hoch/runter ziehen stellt den Wert, antippen schaltet den Schritt aus. Die Schlange läuft sichtbar über das Feld.
- MOD: MAP drücken, Regler antippen. Bis zu drei Ziele mit eigener Tiefe, GLIDE für weiche Übergänge. Am Zielregler zeigen ein Bogen den Bereich und ein Punkt den Wert.
- DRAW: eigenen Weg mit dem Finger malen. FOOD: Futter auf dem Feld, das die Schlange frisst und dabei etwas verändert. TWIN: zweite Schlange mit eigener Länge.
