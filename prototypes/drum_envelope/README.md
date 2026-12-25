# Drum-Hüllkurve, zweite Fassung (Entwurf, noch nicht freigegeben)

Bild: `huelle_1.png`, gezeichnet mit `env.py`.

- Aufbau der SAMPLE-Seite bleibt, nur das Fenster wird neu gezeichnet.
- Punkte behalten immer ihren eigenen Platz, auch bei 0 (Release auf 0 verschwand unter dem Sustain-Punkt).
- PITCH, STRETCH und SHIFT ändern nur die Welle, nicht mehr die Kurve. HOLD verschiebt nur den Punkt, an dem Release beginnt.
- Punkt angefasst: Name und Wert oben rechts, ein Regler wird kurz zu CURVE für diesen Abschnitt. Dafür braucht die Engine je eine Krümmung für Attack, Decay und Release (neue Felder im Slot; alte Songs klingen unverändert).
