//! The command line: `[seed] [archetype] [enemy] [--add id,id] [--powers a,b,c] [--relics a,b] [--mute]`.

use crate::state::Start;
use presenter::Setup;

/// The fight to start (`None`: the start menu), and whether the sound is off.
pub fn parse(mut raw: Vec<String>) -> Result<(Option<Start>, bool), String> {
    let muted = raw.iter().any(|a| a == "--mute");
    raw.retain(|a| a != "--mute");
    if raw.is_empty() {
        return Ok((None, muted));
    }
    let (args, setup) = setup_flags(&raw)?;
    let seed = match args.first() {
        None => presenter::session::clock_seed(),
        Some(s) => s
            .parse()
            .map_err(|_| format!("The seed must be a number, got {s:?}."))?,
    };
    let start = Start {
        seed,
        archetype: args.get(1).cloned(),
        enemy: args.get(2).cloned(),
        setup,
    };
    Ok((Some(start), muted))
}

/// Splits the arguments into positional ones and the setup flags `--add id,id,...` (reward cards),
/// `--powers a,b,c` (loadout) and `--relics a,b`.
fn setup_flags(args: &[String]) -> Result<(Vec<String>, Setup), String> {
    let mut rest = Vec::new();
    let mut setup = Setup::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let list = |v: Option<&String>| -> Result<Vec<String>, String> {
            let v = v.ok_or(format!("{a} needs a comma-separated list"))?;
            Ok(v.split(',')
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect())
        };
        match a.as_str() {
            "--add" => setup.add.extend(list(it.next())?),
            "--powers" => setup.powers = list(it.next())?,
            "--relics" => setup.relics = list(it.next())?,
            _ => rest.push(a.clone()),
        }
    }
    Ok((rest, setup))
}
