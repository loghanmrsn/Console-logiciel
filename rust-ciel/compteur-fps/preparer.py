"""Build inputs for the removable Pi meter. Never edit the original game."""
from pathlib import Path
import argparse
import shutil

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("destination", type=Path, help="Nouveau dossier de compilation")
out = parser.parse_args().destination.resolve()
here = Path(__file__).resolve().parent
game = here.parent
if out.is_relative_to(game):
    parser.error("Choisir un nouveau dossier en dehors du jeu.")
out.mkdir(parents=True, exist_ok=False)
for folder in ("assets", "src"):
    shutil.copytree(game / folder, out / folder)
for name in ("Cargo.lock", "Cargo.toml"):
    shutil.copyfile(game / name, out / name)
shutil.copyfile(here / "compteur.rs", out / "src/menu/compteur.rs")


def insert(file, marker, replacement):
    path = out / "src" / file
    text = path.read_text(encoding="utf-8")
    if text.count(marker) != 1:
        raise SystemExit(f"{file} a changé. Vérifier le point d’insertion {marker!r}")
    path.write_text(text.replace(marker, replacement), encoding="utf-8")


insert("menu.rs", "mod city;", "mod city;\npub(crate) mod compteur;")
insert("app.rs", "pub enum Action {", "pub enum Action {\n    Meter,")
insert("platform.rs", "1073741882 => dispatch(Action::Help),",
       "1073741884 => dispatch(Action::Meter),\n"
       "                            1073741882 => dispatch(Action::Help),")
insert("main.rs", "    let mut deadline = last;", """    let mut deadline = last;
    let mut meter = menu::compteur::Meter::new(last);""")
insert("main.rs", "        let (dir, fast, changed) = s.input(|event| app.action(event));",
       """        let (dir, fast, changed) = s.input(|event| {
            if !meter.handle(event, &app) {
                app.action(event);
            }
        });""")
insert("main.rs", "        if first || changed || before != layers(&app) {",
       """        let game_frame = first || changed || before != layers(&app);
        let refresh = meter.refresh(start);
        if game_frame || refresh {""")
insert("main.rs", "            s.draw_pointer();", """            meter.draw(&menu, &app);
            s.draw_pointer();""")
insert("main.rs", "            first = false;\n        }",
       """            first = false;
        }
        meter.record(start, Instant::now(), game_frame);""")
