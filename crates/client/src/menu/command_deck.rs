use winit::keyboard::KeyCode;
use super::nostromo_button::KeypadDigit;

/// Polymorphic focus cursor inside a vertically stacked numbered Nostromo command deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeckCursor {
    Unfocused,
    Row(usize),
}

/// Reusable keyboard (`W`/`S`, arrows, `Enter`, digits `1`–`9`) and pointer focus cursor for numbered menus (`1` field).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CommandDeck {
    cursor: DeckCursor,
}

impl CommandDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(cursor: DeckCursor) -> Self {
        Self { cursor }
    }

    pub(crate) const fn first() -> Self {
        Self::new(DeckCursor::Row(0))
    }

    pub(crate) const fn at_row(row: usize) -> Self {
        Self::new(DeckCursor::Row(row))
    }

    pub(crate) fn reset_first(&mut self) {
        self.cursor = DeckCursor::Row(0);
    }

    pub(crate) fn reset_row(&mut self, row: usize) {
        self.cursor = DeckCursor::Row(row);
    }

    pub(crate) fn ensure_focused(&mut self) {
        if matches!(self.cursor, DeckCursor::Unfocused) {
            self.cursor = DeckCursor::Row(0);
        }
    }

    pub(crate) fn track_choice<T: PartialEq>(&mut self, choice: T, rows: &[T]) {
        self.cursor = rows
            .iter()
            .position(|entry| *entry == choice)
            .map_or(DeckCursor::Unfocused, DeckCursor::Row);
    }

    pub(crate) fn focus_match<T: PartialEq>(&mut self, choice: Option<T>, rows: &[T]) {
        if let Some(target) = choice {
            if let Some(pos) = rows.iter().position(|entry| *entry == target) {
                self.cursor = DeckCursor::Row(pos);
            }
        }
    }

    pub(crate) fn focused_in<T: Copy>(&self, rows: &[T]) -> Option<T> {
        let DeckCursor::Row(idx) = self.cursor else {
            return None;
        };
        if rows.is_empty() {
            None
        } else {
            Some(rows[idx.min(rows.len() - 1)])
        }
    }

    pub(crate) fn step_key<T: Copy>(&mut self, code: KeyCode, rows: &[T]) -> Option<T> {
        if rows.is_empty() {
            return None;
        }
        let len = rows.len();
        match code {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                let next = match self.cursor {
                    DeckCursor::Unfocused | DeckCursor::Row(0) => len - 1,
                    DeckCursor::Row(idx) => idx.min(len - 1) - 1,
                };
                self.cursor = DeckCursor::Row(next);
                None
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                let next = match self.cursor {
                    DeckCursor::Unfocused => 0,
                    DeckCursor::Row(idx) if idx + 1 >= len => 0,
                    DeckCursor::Row(idx) => idx + 1,
                };
                self.cursor = DeckCursor::Row(next);
                None
            }
            KeyCode::Enter | KeyCode::NumpadEnter => self.focused_in(rows),
            other => {
                let slot = KeypadDigit::from_key(other)?.ordinal() as usize;
                if slot >= 1 && slot <= len {
                    let idx = slot - 1;
                    self.cursor = DeckCursor::Row(idx);
                    Some(rows[idx])
                } else {
                    None
                }
            }
        }
    }
}
