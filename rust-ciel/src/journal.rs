//! A small, versioned companion to each profile. Never rewrite a damaged journal.
use crate::storage::Store;
use std::io;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Journal {
    pub theme: usize,
    pub medals: u8,
    pub expert: u8,
    pub notes: [u8; 4],
}
impl Journal {
    fn encode(self) -> String {
        let [a, b, c, d] = self.notes;
        format!(
            "CIEL JOURNAL 1\n{} {} {} {a} {b} {c} {d}\n",
            self.theme, self.medals, self.expert
        )
    }
    fn file(id: u64) -> String {
        format!("journal-{id:016x}.ciel")
    }
    pub fn load(store: &Store, id: u64) -> io::Result<Self> {
        let Some(text) = crate::storage::read(&store.0.join(Self::file(id)))? else {
            return Ok(Self::default());
        };
        let invalid = || io::Error::other("Journal illisible");
        let fields = text
            .lines()
            .nth(1)
            .ok_or_else(invalid)?
            .split_whitespace()
            .map(str::parse::<u8>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| invalid())?;
        let [theme, medals, expert, a, b, c, d] = fields[..] else {
            return Err(invalid());
        };
        let v = Self {
            theme: theme.into(),
            medals,
            expert,
            notes: [a, b, c, d],
        };
        if v.theme > 2
            || medals > 15
            || expert > 15
            || v.notes.iter().any(|&s| s > 31)
            || text != v.encode()
        {
            return Err(invalid());
        }
        Ok(v)
    }
    pub fn save(self, store: &Store, id: u64, new: Self) -> io::Result<()> {
        if self == new {
            return Ok(());
        }
        let old = (self != Self::default()).then(|| self.encode());
        let name = Self::file(id);
        // Returning to the default theme can also leave a real default record.
        let old = if old.is_none() && store.0.join(&name).try_exists()? {
            Some(self.encode())
        } else {
            old
        };
        store.commit(&name, old.as_deref(), &new.encode())
    }
}
