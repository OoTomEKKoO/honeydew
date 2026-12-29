# FORK_STATUS.md – Stand und Auftrag (29.12.)

Kurz halten: nur, was jetzt gilt. Ist ein Auftrag erledigt und vom Besitzer bestätigt, wandert er ins `FORK_ARCHIV.md` (dort gilt: nur im Notfall lesen).

## 1. Stand

- **Zweig:** `claude/exciting-johnson-fcsrtx` (nicht `main`, siehe `CLAUDE.md`).
- **Aufräum-Build (29.12.):** fertig und geprüft, Commit `cc704a4`, APK im Actions-Lauf 52539823745, Umfrage https://claude.ai/artifact/CmE2hd41Pe5XXhs8f7hbpz (Antworten in `answers`). **Wartet auf den Test des Besitzers** und die Umfrage.
- **Letzte APK, getestet:** Sampler-Build, Commit `32fc07b`, Actions-Lauf 52433017027.
- **Geprüft:** alle Unit-, Integrations- und Audio-Tests, fmt, clippy und wasm auf dem Cloud-Rechner. Klang, Wärme, Akku und Bediengefühl kann nur der Besitzer prüfen.

## 2. Aufräum-Build: gebaut, Rückmeldung steht aus

Alle 22 Punkte unten, dazu 23 neuer Filter („Filter One“, Typ 1019), 24 CAPTURE mit 2 Minuten, Akku und Haptik in den Einstellungen. Ursachen, Messwerte und die Entscheidungen dazu stehen im Archiv
unter „Aufräum-Build“. **Nächster Schritt:** Antworten der Umfrage lesen, sichern, Nachbesserungen abstimmen.

**Von Claude selbst entschieden (dem Besitzer gemeldet):**
- Mixer und Editor liegen nie nebeneinander sichtbar: der Editor wartet unter dem Mixer, seine Taste leuchtet. SONG schließt alles.
- Der alte Dual Filter steht nur noch in alten Songs, nicht mehr im Browser.
- FM rechnet neu mit 4x Anti-Alias, alte Songs mit 2x bekommen auch 4x. Bei MONO, GLIDE und Arpeggiator teilen sich die Tasten einen Modulator.
- Sampler: das alte PUNCH unter VOLUME heißt HIT. SLICE öffnet mit den deutlichen Treffern. SPRAY ist am Anfang feiner. SCAN steht in der Mitte.
- ODD/EVEN: bis zur Mitte gehen die geraden Obertöne weg, danach die ungeraden (eine Oktave höher).

**Offen, bewusst nicht gemacht:** Das allererste Öffnen des Racks kann noch kurz haken (Cloud-Testbuild 182 ms, danach 13 ms). Vorher am Handy mit der FPS-Anzeige messen lassen.

**Neue Rückmeldung (29.12., nach dem Go, erst im nächsten Build):** Fades im Audio-Editor: SLOW und FAST wirken beim Fade-out vertauscht. „Slow hat den steilsten Abfall und fast den schwächsten, vermutlich
weil es gleich benannt ist wie beim Fade-in.“ Stelle: `src/song/fades.rs`.

**Fragen an den Besitzer:** Was kommt danach (`ROADMAP.md`)? Alter Slicer aus dem Menü?

### Die 22 Punkte (Kürzel in Klammern = Karte der Umfrage)

#### A. Bedienung der ganzen App (wichtigster Block)

1. **Panels stapeln (r1 „Kaputt“, m3; dritte Meldung, bisherige Lösung reicht nicht):** Der Noten-Editor schließt immer noch das Rack bzw. öffnet nicht darüber, auch nicht mit offenem MOD. Verlangt: alles stapelt sich; Editor öffnet **vor** dem offenen Rack; sichtbare Teile des hinteren Panels bleiben bedienbar; nichts schließt sich ungefragt (auch ein offener Modulator nicht, wenn man den Browser öffnet). Tippt man die Taste eines Panels, das **hinten** offen ist, schließt es sich **im Hintergrund** und rückt nicht nach vorn; die Taste unten zeigt „an“, solange es offen ist.
2. **Berührungen gehen durch:** Rack ganz hoch, trotzdem reagiert manchmal die Section-Leiste (PARTS) dahinter.
3. **Alle Animationen ruckeln** beim Öffnen von Panels und Hinzufügen von Modulatoren (m4, r1).
4. **S26 Ultra wird warm**, CPU-Anzeige meldet 1 %. Klären, was sie misst; unnötiges Neuzeichnen finden. Hängt vermutlich mit 3 zusammen (nicht geprüft).
5. **Mehrere Finger überall:** Während eine Taste auf der Klaviatur gehalten wird: Knobs geben teils kein Haptik-Feedback (s10), Zoom im Sampler-Fenster geht nicht (s11), Würfel im Osc nicht bedienbar (w3). Soll überall funktionieren.
6. **Playhead** endet in der Timeline am unteren Ende der letzten Spur, nicht unendlich tief (m2).

#### B. Sampler

7. **Knackt/rauscht:** FORM von CYCLES, SPECTRAL (bei Akkorden, „viel“), SPECTRAL FORM, GRAINS FORM (s6, s7, s8, s10).
8. **GRAINS klingt „meistens nicht gut, egal was man einstellt“** (s9): komplett nachbessern. Bekannte gute Granular-Synths und -Effekte ansehen; einfach, eindeutig, viel Klangvielfalt, nicht nur für Pads. FORM besser füllen als mit Echo und Ähnlichem. Kornformen ändern bisher zu wenig.
9. **CYCLES** (s5): Fenster wie im Wavetable Osc (hintere Wellen werden sonst verdeckt); Charakter des Samples besser einfangen; POSITION begrenzt manchmal den Bereich, ohne dass man versteht, warum.
10. **SPECTRAL FORM** (s8): Knobs unklar, Effekte zu schwach; bei vollem ROBOT wirken die anderen kaum. Jeder Knob braucht deutliche Wirkung.
11. **SCAN/POSITION immer ganz links**, wo sinnvoll (GRAINS, CYCLES). SPEED bei GRAINS und CYCLES ist kompliziert gelöst, geht einfacher (s15).
12. **AMP** (s13): Name unklar, Kurve „richtig schlecht“, TOUCH unklar. Hüllkurve wie im Drum-Editor und im Wavetable Osc übernehmen, optisch sauber einpassen.
13. **SLICE** (s11, s12): Änderungen an einem Slice wirken erst beim nächsten Anschlag, sollen **bei gehaltener Note sofort** wirken. CUT AT HITS: Empfindlichkeit einstellbar, zu kleine Hits werden mitgenommen, Anzahl springt von 10 auf 16; CUT AT und Anzahl gleichzeitig sichtbar. START/END neben Endmarker und DECAY ist unübersichtlich: vereinfachen.
14. **GATE auf FORM (SAMPLE)** ist nicht sinnvoll: ersetzen (s4).
15. **Schiene der Griffe** (s3) so plastisch und vertieft wie im Audio-Editor. **Leeres Fenster** (s2): keine Metalltaste mitten im Fenster.

#### C. Modulatoren und FM

16. **LFO:** DEPTH ändert das Bild nicht (m3). **MSEG:** Der Besitzer findet den Loop gar nicht (m4): Loop sichtbar und auffindbar machen.
17. **FM** (m6, ausführlich): rechtes Bild springt, verwirrt, sieht aus wie ein Scope, ist aber keins: ruhig und ehrlich machen, Aufteilung klarer. **Klang unsauber, knackst**, etwas „blutet durch“, vor allem bei Wellen außer SINE; SAW klingt nicht wie eine saubere SAW (Phasen-Zufall? Anti-Alias auch mit Oszillator und Filter dahinter?). RATIO in **beide** Richtungen gleich weit (heute 16:1, aber nur 1:4). Etwas mehr „gritty“, trotzdem sauber, nicht alles glätten.

#### D. Wavetable Osc

18. **Reihenfolge** (w1): WT POS ganz rechts unten, LEVEL darüber, PAN links neben LEVEL, der Rest in logischer Reihenfolge. Lange Namen der WARP-Modi ragen aus dem Listenfeld.
19. **WARP-Modi** (w2): STEPS gefällt. Doppelte und ähnliche raus (PM mehrfach, PM ×5 nur stärker), dafür verschiedenere Effekte mit großem Bereich.
20. **Würfel** (w3): besser. **Frage:** fertige Liste oder wird bei jedem Tipp neu erzeugt? (Antwort geben.)

#### E. Aussehen

21. **Play-Taste im Browser** ans Gehäuse-Theme anpassen, Zustände wie andere Tasten (r3).
22. **Klaviatur/Pads** (r7): untere Ecken super; oben zu wenig Rand, kein schöner Gehäuserahmen. Unter den Drum-Pads ist der Rahmen grau/schwarz mit leichten Stufen, soll zum aktuellen Theme passen.

## 3. Danach: Fork aufräumen

Erledigt am 29.12.: alte Doku ins Archiv, überholte Entwurfsbilder (230 MB) gelöscht, tote Verweise in Kommentaren entfernt.

Noch zu tun, **jeweils erst mit dem Besitzer absprechen**, was weg kann:
- **Alte Ansichten**, die nur noch Tests benutzen (Layout ohne `sheet::styled`, z. B. der alte Mixer). Vorher prüfen, ob wirklich kein Weg in der App dorthin führt.
- **Java-Teil der alten App-Updates** (`installApk`, `HoneydewUpdate`, Installationsrecht).
- **Workflows** `ios.yml`, `release.yml`, `lemon-effects.yml`: gebraucht oder nicht?
- **GitHub:** Der offene Pull Request Nr. 1 (22.12., „Park the Flux synth draft…“) lässt jede CI doppelt laufen; schließen nur mit Zustimmung. Die Zweige `claude/rack-architektur-1796416907` und
  `claude/elegant-hopper-7ava93` sind vollständig in unserem enthalten; löschen kann sie nur der Besitzer am Handy.

**Bleibt absichtlich, auch wenn es ungenutzt aussieht:** GENERATE (`src/ui/piano_roll/ideas.rs`, `generate_page.rs`, kommt ganz zuletzt) · alter Slicer und FM Mod (alte Songs) · ZONES im Sampler (`zones.rs`, alte Songs) ·
`prototypes/flux` und `shard` (Ideen des Besitzers) · Reader für FL-Dateien.

## 4. Wichtige Stellen unserer Erweiterungen

| Was | Wo |
|---|---|
| Aussehen, Bauteile, Themes | `src/ui/widgets/gear.rs`, `pick.rs`, `src/theme/look.rs`, `src/ui/contrast.rs`, `src/ui/housing.rs` |
| Öffnungshöhen, Einrasten, Schließen | `src/ui/split.rs`, `src/ui/panel_resize.rs`, `src/ui/leaving.rs`, `src/panels/mod.rs` |
| Kopf- und Transportplatte | `src/ui/main_screen.rs`, `src/ui/main_screen/deck.rs` |
| Modulatoren | Daten `src/song/mods.rs`, Engine `src/audio_engine/mod_sources.rs`, Leiste `src/ui/mod_bar.rs`, Fenster `src/ui/mod_window.rs` |
| CAPTURE, ROUNDS, Menüs von unten | `src/ui/capture.rs`, `src/ui/rounds.rs`, `src/ui/sheet.rs` |
| Editoren (untere Blöcke) | `src/ui/piano_roll/deck.rs`, `src/ui/audio_editor/deck.rs`, `src/ui/step_seq/deck.rs` |
| Browser, Mixer | `src/ui/modules_browser/`, `src/ui/preset_picker.rs`, `src/ui/mixer/housed.rs` |

## 5. Fallen, in die wir schon getappt sind

- **Höhen auf ganze Pixel runden** (`panel_resize::collapsed`), und zwar überall mit derselben Funktion; sonst springt etwas um 1 px, oder der erste Tipp auf KEYS tut nichts.
- **Knob-Wert beim Drehen:** Klang und Bild müssen denselben Weg nehmen; eine neue Hüllkurvenstufe beginnt bei 0, sonst wird die Spitze nie erreicht.
- **Eingebaute Sounds sind keine Dateien:** Pfade über `project_files::built_in` auflösen.
- **Tests im alten Layout beweisen nichts** für die App: `roomy_menus = true` setzen.
- **Was im Testbild stimmt, kann am Handy fehlen**, wenn ein Zustand jeden Frame neu gebaut wird. Den Weg über `src/app/tests/` nachstellen, nicht nur das Bauteil.
- Clippy der CI (1.91.0) ist strenger als das lokale: genau diese Version nehmen.
