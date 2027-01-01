//! What is open over a screen: one stack, shared by the front ends. The screens themselves are the
//! session's (`Screen`). When each entry can be opened and shows is the front end's to say.

use crate::intent::{OptionPick, Pile};

mod report;
#[cfg(test)]
mod tests;
pub use report::{Export, Exported, MESSAGE_MAX, ReportPanel};

/// One thing open. Declared from the bottom of the stack to its top: the higher one wins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Overlay {
    /// Not drawn: what is over the screen was opened from the run menu, which comes back once it
    /// is closed.
    BackToMenu,
    /// A pile of the board.
    Drawer(Pile),
    /// The finished fight's board, looked at from a result screen.
    Board,
    RunMenu,
    /// The options, over whatever screen they were opened from.
    Options,
    /// Controls and pointer help, over the options.
    Help,
    /// How the game works, by sections: over the menu, the options or a fight.
    Guide,
    /// Options: the choice list of one setting, over the options.
    OptionsPick(OptionPick),
    /// The run's deck, the relics, the traveler and the journal: only read, one at a time.
    Deck,
    Relics,
    /// The traveler's stats, gear and branches.
    Traveler,
    /// The journal at this page (`None`: the newest).
    Log(Option<usize>),
    Report(ReportPanel),
    /// Abandon asks first.
    Abandon,
}

/// Which entry, whatever it holds. In the stack's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sheet {
    BackToMenu,
    Drawer,
    Board,
    RunMenu,
    Options,
    Help,
    Guide,
    OptionsPick,
    Deck,
    Relics,
    Traveler,
    Log,
    Report,
    Abandon,
}

impl Overlay {
    pub fn sheet(&self) -> Sheet {
        match self {
            Overlay::BackToMenu => Sheet::BackToMenu,
            Overlay::Drawer(_) => Sheet::Drawer,
            Overlay::Board => Sheet::Board,
            Overlay::RunMenu => Sheet::RunMenu,
            Overlay::Options => Sheet::Options,
            Overlay::Help => Sheet::Help,
            Overlay::Guide => Sheet::Guide,
            Overlay::OptionsPick(_) => Sheet::OptionsPick,
            Overlay::Deck => Sheet::Deck,
            Overlay::Relics => Sheet::Relics,
            Overlay::Traveler => Sheet::Traveler,
            Overlay::Log(_) => Sheet::Log,
            Overlay::Report(_) => Sheet::Report,
            Overlay::Abandon => Sheet::Abandon,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Navigation {
    /// Bottom first, one entry per sheet at most.
    stack: Vec<Overlay>,
}

impl Navigation {
    /// Opens it at its sheet's place, over what is there of that sheet.
    pub fn open(&mut self, o: Overlay) {
        match self.find(o.sheet()) {
            Ok(i) => self.stack[i] = o,
            Err(i) => self.stack.insert(i, o),
        }
    }

    /// Was it open?
    pub fn close(&mut self, sheet: Sheet) -> bool {
        let found = self.find(sheet);
        if let Ok(i) = found {
            self.stack.remove(i);
        }
        found.is_ok()
    }

    /// Closes it if its sheet is open, else opens it.
    pub fn toggle(&mut self, o: Overlay) {
        if !self.close(o.sheet()) {
            self.open(o);
        }
    }

    /// The deck, the relics, the traveler and the journal: they stay with the screen they were opened on.
    pub fn close_reading(&mut self) {
        self.stack.retain(|o| {
            !matches!(
                o.sheet(),
                Sheet::Deck | Sheet::Relics | Sheet::Traveler | Sheet::Log
            )
        });
    }

    /// Opens or closes one of those; the others close.
    pub fn toggle_reading(&mut self, o: Overlay) {
        let was = self.has(o.sheet());
        self.close_reading();
        if !was {
            self.open(o);
        }
    }

    pub fn clear(&mut self) {
        self.stack.clear();
    }

    pub fn has(&self, sheet: Sheet) -> bool {
        self.find(sheet).is_ok()
    }

    /// What is open, the winner first.
    pub fn top_down(&self) -> impl Iterator<Item = &Overlay> {
        self.stack.iter().rev()
    }

    pub fn drawer(&self) -> Option<Pile> {
        self.stack.iter().find_map(|o| match o {
            Overlay::Drawer(p) => Some(*p),
            _ => None,
        })
    }

    /// The journal's page asked for; `None`: the newest, or the journal is closed.
    pub fn log_page(&self) -> Option<usize> {
        self.stack.iter().find_map(|o| match o {
            Overlay::Log(page) => *page,
            _ => None,
        })
    }

    pub fn report(&self) -> Option<&ReportPanel> {
        self.stack.iter().find_map(|o| match o {
            Overlay::Report(panel) => Some(panel),
            _ => None,
        })
    }

    pub fn report_mut(&mut self) -> Option<&mut ReportPanel> {
        self.stack.iter_mut().find_map(|o| match o {
            Overlay::Report(panel) => Some(panel),
            _ => None,
        })
    }

    /// Where the sheet is, or where it goes.
    fn find(&self, sheet: Sheet) -> Result<usize, usize> {
        self.stack.binary_search_by_key(&sheet, Overlay::sheet)
    }
}
