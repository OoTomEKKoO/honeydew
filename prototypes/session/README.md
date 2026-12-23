# SESSION: Sofort loslegen, aus der App heraus (Entwurf, nichts gebaut)

Zweiter Anlauf nach `prototypes/groove` (abgelehnt: zu generisch, „App in der App", Spielzeug). Gezeichnet auf echten
Bildschirmen der App (`app/*.png`, Demo-Song, Theme 9). Neu zeichnen: `node prototypes/session/draw.js`.

| Bild | Idee |
|---|---|
| `session_1_szenen.png` | **1 Szenen statt Zeit:** dieselbe Playlist, ein Knopf in der Leiste macht aus Takten Szenen-Spalten. Clip/Szene tippen startet am Taktende, Szenen haben Länge, Wiederholung, Folgeszene. REC schreibt den Durchlauf als normale Clips in die Zeit-Ansicht. |
| `session_2_rack.png` | **2 Rack im unteren Panel:** neben Tasten und Clip-Editor. Modulkette als Leiste, die vorhandene Karte, sechs Macros pro Spur. |
| `session_3_aufklappen.png` | **3 Spuren aufklappen:** Clip direkt in seiner Spur bearbeiten, ein Lineal für alles. |
| `session_4_zusammen.png` | **1 + 2 zusammen**, hoch und quer. |

Empfehlung: 2 zuerst (kleiner, wirkt bei jedem Handgriff), dann 1, 3 später.

Noch nicht geprüft: ob die Audio-Engine sauber am Taktende in eine andere Szene springen kann, und wie Szenen in `.flm`
gespeichert werden. Die Modulkette und die Macro-Namen in den Bildern sind Beispiele.
