# ROADMAP.md – Plan des Forks (29.12.)

Was als Nächstes dran ist und was geparkt ist. Der laufende Auftrag steht in `FORK_STATUS.md`. Vor jedem Punkt gilt: erst absprechen, dann Bilder, dann „so bauen“.

## 1. Reihenfolge

1. **Room One, Freeze Track und das Feedback zum großen Build**: gebaut am 30.12., wartet auf den Test (`FORK_STATUS.md`, 1b).
2. **Fork aufräumen und Unit-Tests schneller machen** (`FORK_STATUS.md`, Abschnitt 3).
3. Danach, Reihenfolge noch mit dem Besitzer festlegen:
   - **Slices:** Effekte je Slice im Audio-Editor, mehr FLIP-Effekte.
   - **FM auf weitere Ziele.**
   - **MOTION, LENGTH als Auswahl:** AUTO, 1/2 Beats, 1/2/4/8 Takte, auch nach der Aufnahme.
   - **Preset-Menü im Stil des Sound-Browsers**, für alle Module.
4. **EQ und Comp im Mixer:** unten ein Kanalzug mit EQ, Analyser nur aktiv, wenn sichtbar, Sends mit +. Man muss sehen, wo ein versteckter Wert den Klang ändert.
5. **Sting als MIDI-Effekt.**
6. **FLUX / Continua** (Synth, siehe unten).
7. **Weitere Paletten** (z. B. Neon, Comic): immer nur eine für die ganze App. **Vibration** insgesamt neu bewerten.
8. **Eigene Identität** (Abschnitt 4). Vertagt am 2.1., Arbeitstitel „Knurl“; Stand in `FORK_STATUS.md` 0b.
9. **GENERATE im Piano Roll**: ganz zuletzt, wenn alle Grundlagen stimmen. Code liegt bereit.

## 2. Gewünscht, noch ohne Termin (Besitzer, 29.12. bestätigt)

- **Drum Synth** (Besitzer, 1.1.): gut zu bedienen, Vorbild nur in der Art „Tekno“ von Baby Audio, aber deutlich besser.
- **Convolution Reverb:** ein eigenes Modul neben Room One (Besitzer, 30.12.).
- **Zwei Modulatoren am selben Knob** sichtbar trennen (`FORK_STATUS.md`, 1c).
- **Wavetable-Filter:** Effekt, der aus einer Wavetable einen Filter berechnet; Tabellen laden und durchmorphen.
- **Arpeggiator mit Mustern:** Tonhöhe, Anschlag, Länge und Chance je Schritt, polyrhythmische Spuren.
- **MP3 beim Mehrfachimport:** alter Fehler, zuerst prüfen, ob es ihn noch gibt.
- **MIDI-Controller:** erst klären, was fehlt (MIDI-Learn überall, Presets, Pitchbend, USB, Bluetooth).
- **DeX, Tastatur und Maus:** Tastenkürzel, Hover, Mausrad, Rechtsklick-Menüs, dichtere Skalierung.
- **FLUX / Continua:** Synth mit Klang-Landkarte und Zieh-Modulation. Entwurf: `prototypes/flux/README.md`.
- **SHARD:** Effekt-Modul mit bis zu 30 Effekten je Slice. Entwurf: `prototypes/shard/README.md`. Überschneidet sich heute mit FLIP und den geplanten Effekten je Slice: vor dem Bau klären. Beide Entwürfe sind älter
  als `DESIGN.md` und brauchen neue Bilder im Gehäuse-Theme.

## 3. Noch nicht beantwortet (gelegentlich fragen, nicht einfach bauen oder streichen)

- **Rack-Zweige:** mehrere Instrumente mit eigener Effektkette in einer Spur.
- **Melodie-Pads** mit Oktavtasten statt Klaviatur.
- **Projekt-Kiste:** Samples pro Song merken und mit kleinem Browser schnell einsetzen.
- **Drum-Spuren steuern Synths:** Zeilen im Drum-Editor lösen Noten in anderen Spuren aus.

## 4. Eigene Identität und Veröffentlichung

Dran, wenn die Modernisierung durch ist (Besitzer, 27.12.). **Bis dahin bleibt `main` das unveränderte Original** (29.12.).

- Eigener Name, Symbol, Texte und Farben; Vorschläge als Bilder, Namen auf Verwechslung prüfen, keine FL-Studio-Bezüge in der Werbung.
- Eigene Android-App-ID: wird eine **neue App neben der alten**, vorher Songs und Einstellungen mitnehmen.
- Eigener Update-Weg statt des Upstream-Links. Die Sound-Bibliothek kommt heute noch aus den Releases von `daijro/honeydew`.
- Bleiben muss: GPL-3.0-or-later, alle Copyright-Hinweise, `THIRD_PARTY_NOTICES.md`, Sound-Credits, gut sichtbar „basiert auf Honeydew von daijro“, Hinweis auf eigene Änderungen, Link zum vollständigen Quellcode.
- Upstream-Änderungen von `daijro/honeydew` gezielt übernehmen (cherry-pick).

Alles andere aus den alten Plänen steht nur noch im Archiv und gilt nicht mehr.
