//! An editor for a single heading or fragment link. No browser or script evaluation.
use crate::{app::Action, platform::Rect};
pub const COLS: usize = 28;
const LIMIT: usize = COLS * 2 - 1;
pub const SOURCE: Rect = Rect::new(12, 114, 470, 107);
pub const TEST: Rect = Rect::new(616, 431, 172, 43);
pub const KEYS: [&str; 4] = [
    "1234567890<>/",
    "azertyuiop=#\"",
    "qsdfghjklm-.:",
    "wxcvbn!?_,+()",
];
pub fn key_rect(row: usize, col: usize) -> Rect {
    Rect::new(12 + 60 * col as i32, 231 + 50 * row as i32, 56, 45)
}
pub const COMMANDS: [(&str, Rect); 5] = [
    ("←", Rect::new(12, 431, 76, 43)),
    ("→", Rect::new(93, 431, 76, 43)),
    ("Maj", Rect::new(174, 431, 86, 43)),
    ("Espace", Rect::new(265, 431, 173, 43)),
    ("Effacer", Rect::new(443, 431, 168, 43)),
];
#[derive(Clone, Copy, PartialEq)]
pub enum Preview {
    Title,
    Small,
    Missing,
    Projects,
    Invalid,
}
pub struct Editor {
    pub code: Vec<char>,
    pub caret: usize,
    pub caps: bool,
    pub link: bool,
    pub preview: Preview,
    pub label: String,
}
use Preview::*;
impl Editor {
    pub fn new(link: bool) -> Self {
        let text = if link {
            r##"<a href="#projet">Projets</a>"##
        } else {
            "<h3>Bienvenue</h3>"
        };
        Self {
            link,
            code: text.chars().collect(),
            caret: if link { 16 } else { 3 },
            caps: false,
            preview: if link { Missing } else { Small },
            label: if link { "Projets" } else { "Bienvenue" }.into(),
        }
    }
    fn test(&mut self) -> Result<bool, &'static str> {
        self.preview = Invalid;
        let html: String = self.code.iter().collect();
        let syntax = "Vérifie les chevrons < > et la balise de fermeture </...>.";
        let (open, rest) = html
            .trim()
            .strip_prefix('<')
            .and_then(|s| s.split_once('>'))
            .ok_or(syntax)?;
        let (text, close) = rest
            .strip_suffix('>')
            .and_then(|s| s.rsplit_once("</"))
            .ok_or(syntax)?;
        if text.contains(['<', '>']) || open.contains('<') || close.contains(['<', '>']) {
            return Err("Garde un seul élément HTML, sans code supplémentaire.");
        }
        let close = close.trim_end();
        let open = open.trim_end();
        self.label = text.trim().to_owned();
        if self.link {
            let (tag, attr) = open
                .split_once(char::is_whitespace)
                .ok_or("Il manque le href du lien.")?;
            if !tag.eq_ignore_ascii_case("a") || !close.eq_ignore_ascii_case("a") {
                return Err("Entoure Projets avec <a ...> et </a>.");
            }
            let (key, value) = attr
                .split_once('=')
                .ok_or("Renseigne href avec une adresse entre guillemets.")?;
            let value = value.trim();
            if !key.trim().eq_ignore_ascii_case("href")
                || value.len() < 2
                || !value.starts_with(['"', '\''])
                || !value.ends_with(value.chars().next().unwrap())
            {
                return Err("Écris href et entoure la destination de guillemets.");
            }
            if self.label != "Projets" {
                return Err("Garde le texte du lien Projets.");
            }
            if &value[1..value.len() - 1] != "#projets" {
                self.preview = Missing;
                return Err(
                    "Cible introuvable. L’identifiant de la section est projets, au pluriel.",
                );
            }
            self.preview = Projects;
        } else {
            if !open.eq_ignore_ascii_case(close) {
                return Err(if open.eq_ignore_ascii_case("h1") {
                    "Tu as ouvert <h1>. Remplace la fermeture par </h1>."
                } else {
                    "Les deux balises doivent avoir le même niveau. Vérifie l’ouverture."
                });
            }
            self.preview = match open.to_ascii_lowercase().as_str() {
                "h1" => Title,
                "h2" | "h3" | "h4" | "h5" | "h6" => Small,
                _ => return Err("Utilise un titre HTML, de h1 à h6."),
            };
            if self.label != "Bienvenue" {
                return Err("Rétablis le texte Bienvenue, sans changer les lettres.");
            }
            if self.preview != Title {
                return Err("Le titre principal utilise h1. Change les deux balises.");
            }
        }
        Ok(true)
    }
    fn click(&mut self, x: i32, y: i32) -> Option<Action> {
        let hit = |r: Rect| r.overlaps(Rect::new(x, y, 1, 1));
        if hit(TEST) {
            return Some(Action::Confirm);
        }
        if hit(SOURCE) {
            let row = usize::from(y >= 175);
            self.caret = (row * COLS + ((x - 16).max(0) / 16) as usize).min(self.code.len());
            return None;
        }
        for (row, keys) in KEYS.iter().enumerate() {
            for (col, c) in keys.chars().enumerate() {
                if hit(key_rect(row, col)) {
                    return Some(Action::Text(if self.caps {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    }));
                }
            }
        }
        match COMMANDS.iter().position(|(_, r)| hit(*r))? {
            i @ 0..=1 => Some(Action::Cursor(i == 1)),
            2 => {
                self.caps = !self.caps;
                None
            }
            3 => Some(Action::Text(' ')),
            _ => Some(Action::Erase),
        }
    }
    pub fn handle(&mut self, action: Action) -> Result<bool, &'static str> {
        let command = match action {
            Action::Click(x, y) => self.click(x, y),
            a => Some(a),
        };
        match command {
            Some(Action::Confirm) => return self.test(),
            Some(Action::Cursor(true)) => self.caret = (self.caret + 1).min(self.code.len()),
            Some(Action::Cursor(false)) => self.caret = self.caret.saturating_sub(1),
            Some(Action::Erase) if self.caret > 0 => {
                self.caret -= 1;
                self.code.remove(self.caret);
            }
            Some(Action::Text(c)) if (c as u32) < 256 && !c.is_control() => {
                if self.code.len() >= LIMIT {
                    return Err("Deux lignes maximum. Efface un caractère avant de continuer.");
                }
                self.code.insert(self.caret, c);
                self.caret += 1;
            }
            _ => (),
        }
        // Refresh the inert local projection as the user types. Only Tester awards success.
        let _ = self.test();
        Ok(false)
    }
}

#[test]
fn heading_structure_text_and_inert_input() {
    let mut e = Editor::new(false);
    for (code, ok) in [
        ("  <H1   >  Bienvenue  </h1 > ", true),
        ("<h1>Bienvenue</h3>", false),
        ("<h1>Bonjour</h1>", false),
        ("<h1>Bienvenue<script></script></h1>", false),
        ("<h1>Bienvenue</h1><h1></h1>", false),
    ] {
        e.code = code.chars().collect();
        let result = e.test();
        assert_eq!(result == Ok(true), ok);
        if code.contains("Bonjour") {
            assert!(result.unwrap_err().contains("texte"));
        }
    }
}
