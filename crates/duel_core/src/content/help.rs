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

/// The first-fight tutorial: a scenario the player plays, told step by step. Its words are in
/// `lang/<code>/tutorial.ron`, by step id.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TutorialDef {
    /// The scenario played, as `folder/name`.
    pub scenario: String,
    /// In order; those that move take the scenario's moves (`Do`) one each.
    pub steps: Vec<TutorialStep>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TutorialStep {
    pub id: String,
    /// The player makes a move here. A step that doesn't is only read, then "Got it".
    #[serde(default)]
    pub moves: bool,
    /// The part of the board the step is about, outlined.
    #[serde(default)]
    pub focus: Option<Focus>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Focus {
    EnemyLife,
    Hand,
    Monsters,
    Vestiges,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelpSectionDef {
    pub id: String,
    /// One line each: the scenario that proves it, as `folder/name`.
    pub rules: Vec<String>,
}
