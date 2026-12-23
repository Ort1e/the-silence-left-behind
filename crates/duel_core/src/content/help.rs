//! `data/help.ron`: the sections of the help screen and the scenario behind each of their lines. Their words are in
//! `lang/<code>/help.ron` (`crate::lang`).

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelpDef {
    /// The scenario folders the help answers for: each of their scenarios has a line or is not for players.
    pub topics: Vec<String>,
    /// In the order the screen shows them.
    pub sections: Vec<HelpSectionDef>,
    /// Scenarios of the topics the help says nothing about.
    pub not_for_players: Vec<String>,
    /// The first-fight tutorial.
    pub tutorial: TutorialDef,
}

/// The first-fight tutorial: a scenario the player plays move by move, each step saying an
/// existing help line.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TutorialDef {
    /// The scenario played, as `folder/name`.
    pub scenario: String,
    /// The line said before the first move.
    pub intro: String,
    /// The line said at each move (`Do`) of the scenario, in order.
    pub moves: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelpSectionDef {
    pub id: String,
    /// One line each: the scenario that proves it, as `folder/name`.
    pub rules: Vec<String>,
}
