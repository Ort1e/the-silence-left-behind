//! The `matchup` path rule: the bot's win rate against the enemy of each next node (`matchups`) orders the choices. A fight
//! it loses to more often than `SKIP_BELOW` goes last, when another choice has a better one. Among the rest, the
//! easiest comes first, so the hard fights wait for a stronger deck. Rests keep their place first when low, as Sensible.

/// A fight won less often than this is left for last, if another choice isn't.
pub(crate) const SKIP_BELOW: f64 = 0.40;
/// The win rate of a node with no fight in the table (a chest, an event, the boss): a neutral middle.
const NEUTRAL: f64 = 0.5;

/// One next node: its Sensible rank (lower first) and its enemy's win rate, `None` for a node with no fight in the table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    pub rank: usize,
    pub win: Option<f64>,
}

/// The index of the choice to take. On a tie, the first one.
pub fn pick(choices: &[Choice]) -> usize {
    let win = |c: &Choice| c.win.unwrap_or(NEUTRAL);
    let all_skipped = choices.iter().all(|c| win(c) < SKIP_BELOW);
    let key = |c: &Choice| {
        let skipped = win(c) < SKIP_BELOW && !all_skipped;
        // Easiest first: the highest win rate has the lowest key (in millionths, so it stays an integer).
        let easiest = ((1.0 - win(c)) * 1e6).round() as i64;
        (skipped, c.rank, easiest)
    };
    (0..choices.len())
        .min_by_key(|&i| key(&choices[i]))
        .expect("a choice")
}

/// The win rate at `stage`; a stage past the table's last uses that last one.
pub fn at(stages: &[f64], stage: usize) -> Option<f64> {
    stages.get(stage).or(stages.last()).copied()
}
