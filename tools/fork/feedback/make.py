"""The owner's survey about a build: one card per change, with a picture, answers to tap and room for a note.

    python3 tools/fork/feedback/make.py cards.json out/

`cards.json` (write it anew for every build, in German; not kept in the repository):

    {"title": "Feedback zum ...", "key": "build13-v1", "cards": [
      {"id": "s1", "group": "Sampler", "title": "Neuer Aufbau", "text": "Was sich aendert, in ein, zwei Saetzen.",
       "options": ["Zu voll", "Zu eng", "Knob fehlt", "Knackt"], "picture": "sampler_sample", "crop": [0, 1]},
      {"id": "p1", "group": "Naechster Build", "title": "...", "text": "", "question": "Was soll passieren?",
       "options": ["...", "..."], "plan": true, "one": true}]}

- `key` must be new for every survey: it names what the phone keeps of the answers.
- `picture` is a file of `target/preview` (made by `cargo test --lib snapshot` and the picture tests), `crop` the upper
  and lower edge of the part the card shows (0 ... 1); a tap shows the whole picture.
- `plan`: a question without the four answers Passt / Aendern / Kaputt / Nicht getestet. `one`: only one option.

Then create an artifact of `out/` (publish_files), declare its database (declare_capabilities, `db` with the rule
`{"path": "", "read": "owner", "write": "owner"}`), look at it at 412 x 860 and give the owner its link. The answers are in
the collection `answers`: the document's id is the card's, `pick` is yes / other / no / later, `extra` the options, `note`
the note, and `_free` the text at the end.
"""

import json
import sys
from pathlib import Path

from PIL import Image

HERE = Path(__file__).parent
PICTURES = HERE.parents[2] / "target" / "preview"


def card(c, out):
    ask = {"q": c.get("question", "Was genau?"), "o": c["options"], "many": not c.get("one", False)}
    made = {"id": c["id"], "group": c["group"], "title": c["title"], "text": c["text"], "ask": ask}
    if c.get("plan"):
        made["plan"] = True
    if name := c.get("picture"):
        whole = Image.open(PICTURES / f"{name}.png").convert("RGB")
        top, bottom = c.get("crop", [0, 1])
        part = whole.crop((0, int(whole.height * top), whole.width, int(whole.height * bottom)))
        whole.save(out / "img" / f"{c['id']}-f.png", optimize=True)
        part.save(out / "img" / f"{c['id']}.png", optimize=True)
        made |= {"w": part.width, "h": part.height, "fw": whole.width}
    return made


def main():
    survey, out = json.loads(Path(sys.argv[1]).read_text()), Path(sys.argv[2])
    if out.exists() and any(out.iterdir()):
        sys.exit(f"{out} is not empty")
    (out / "img").mkdir(parents=True)
    cards = json.dumps([card(c, out) for c in survey["cards"]], ensure_ascii=False, indent=1)
    page = (HERE / "page.html").read_text()
    page = page.replace("@TITLE@", survey["title"]).replace("@KEY@", survey["key"]).replace("/*CARDS*/[]", cards)
    (out / "index.html").write_text(page)
    print(len(survey["cards"]), "cards in", out)


main()
