use winit::keyboard::KeyCode;
use super::nostromo_button::KeypadDigit;

/// Outcome of stepping a `CommandDeck` with a keyboard input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DeckStep<T> {
    Ignored,
    Moved(CommandDeck),
    Activated(CommandDeck, T),
}

/// Immutable keyboard (`W`/`S`, arrows, `Enter`, digits `1`–`9`) and hover focus cursor for numbered menus (`1` field).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CommandDeck {
    row: usize,
}

impl CommandDeck {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(crate) const fn at_row(row: usize) -> Self {
        Self { row }
    }

    pub(crate) const fn first() -> Self {
        Self::at_row(0)
    }

    /// Returns a deck focused on `choice` when present in `rows`, preserving current focus otherwise.
    pub(crate) fn hovered_on<T: PartialEq>(self, choice: T, rows: &[T]) -> Self {
        match rows.iter().position(|entry| *entry == choice) {
            Some(pos) => Self::at_row(pos),
            None => self,
        }
    }

    /// Returns a deck focused on `choice` when present in `rows`, preserving current focus otherwise.
    pub(crate) fn hovered_option<T: PartialEq>(self, choice: Option<T>, rows: &[T]) -> Self {
        match choice {
            Some(target) => self.hovered_on(target, rows),
            None => self,
        }
    }

    /// Resolves the active row in `rows`; fails fast when a menu supplies zero rows.
    pub(crate) fn focused_in<T: Copy>(self, rows: &[T]) -> T {
        assert!(!rows.is_empty(), "CommandDeck requires at least one selectable row");
        rows[self.row.min(rows.len() - 1)]
    }

    /// Steps focus or activates the targeted row for `code`; fails fast on an empty row slice.
    pub(crate) fn step_key<T: Copy>(self, code: KeyCode, rows: &[T]) -> DeckStep<T> {
        assert!(!rows.is_empty(), "CommandDeck requires at least one selectable row");
        let len = rows.len();
        let current = self.row.min(len - 1);
        match code {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                let next = if current == 0 { len - 1 } else { current - 1 };
                DeckStep::Moved(Self::at_row(next))
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                let next = if current + 1 >= len { 0 } else { current + 1 };
                DeckStep::Moved(Self::at_row(next))
            }
            KeyCode::Enter | KeyCode::NumpadEnter => DeckStep::Activated(Self::at_row(current), rows[current]),
            other => match KeypadDigit::from_key(other) {
                Some(digit) => {
                    let slot = digit.ordinal() as usize;
                    if slot >= 1 && slot <= len {
                        let idx = slot - 1;
                        DeckStep::Activated(Self::at_row(idx), rows[idx])
                    } else {
                        DeckStep::Ignored
                    }
                }
                None => DeckStep::Ignored,
            },
        }
    }
}
