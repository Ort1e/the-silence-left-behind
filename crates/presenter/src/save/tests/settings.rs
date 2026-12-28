use super::*;

#[test]
fn the_language_is_kept_and_survives_a_reset() {
    use duel_core::Lang;
    let dir = Folder::new("language");
    let mut k = Keeper::open(dir.store());
    assert_eq!(k.save.language, Lang::En, "an older save has none");
    k.save.language = Lang::Fr;
    k.write();
    let mut back = Keeper::open(dir.store());
    assert_eq!(back.save.language, Lang::Fr);
    back.reset();
    assert_eq!(back.save.language, Lang::Fr);
    assert_eq!(Keeper::open(dir.store()).save.language, Lang::Fr);
}

#[test]
fn the_unlocks_are_kept_and_a_reset_erases_them() {
    let dir = Folder::new("unlocks");
    dir.put("(version: 1, progress: (revealed: [\"a\"]))");
    let mut k = Keeper::open(dir.store());
    assert!(
        k.notice.is_none() && k.save.progress.unlocked.is_empty(),
        "a version 1 save has none"
    );
    let unlocked = vec![
        Unlock::Power("requiem".into()),
        Unlock::Doctrine("other".into()),
    ];
    k.save.progress.unlocked = unlocked.clone();
    k.write();
    assert!(dir.text().is_some_and(|t| t.contains("version: 2")));
    let mut back = Keeper::open(dir.store());
    assert_eq!(back.save.progress.unlocked, unlocked);
    assert!(back.holds_something());
    back.reset();
    assert!(Keeper::open(dir.store()).save.progress.unlocked.is_empty());
}

#[test]
fn the_settings_survive_a_reset_but_analytics_is_asked_again() {
    use crate::session::{Answers, Speed};
    let dir = Folder::new("settings");
    let mut k = Keeper::open(dir.store());
    assert_eq!(k.save.settings, Settings::default());
    let mine = Settings {
        show_mirror: true,
        volume: 40,
        music: 20,
        muted: true,
        speed: Speed::Fast,
        answers: Answers::WorthIt,
        fullscreen: true,
        touch_hint: true,
        text_size: TextSize::Larger,
        reduced_motion: true,
        colorblind: true,
        analytics: AnalyticsConsent::Accepted,
    };
    k.save.settings = mine;
    k.save.analytics_secret = Some([1; 32]);
    k.save.progress.revealed.insert("a".into());
    k.write();
    let mut back = Keeper::open(dir.store());
    assert_eq!(back.save.settings, mine);
    back.reset();
    assert!(back.save.analytics_secret.is_none(), "a new one later");
    assert!(back.save.progress.revealed.is_empty());
    let expected = Settings {
        analytics: AnalyticsConsent::Unasked,
        ..mine
    };
    assert_eq!(back.save.settings, expected);
    assert_eq!(Keeper::open(dir.store()).save.settings, expected);
}

#[test]
fn a_save_without_settings_reads_with_the_defaults() {
    let dir = Folder::new("no-settings");
    dir.put("(version: 2, progress: (revealed: [\"a\"]), language: Fr)");
    let k = Keeper::open(dir.store());
    assert!(k.notice.is_none() && k.can_write(), "{:?}", k.notice);
    assert_eq!(k.save.settings, Settings::default());
    assert!(k.save.progress.revealed.contains("a"));
    // Some of them only: the others are the defaults.
    dir.put("(version: 2, settings: (volume: 30))");
    let k = Keeper::open(dir.store());
    let expected = Settings {
        volume: 30,
        ..Settings::default()
    };
    assert_eq!(k.save.settings, expected);
    // A run that can't be read doesn't take them with it.
    dir.put("(version: 2, progress: (), settings: (muted: true), run: Some((seed: 3)))");
    let k = Keeper::open(dir.store());
    assert!(k.save.run.is_none() && k.save.settings.muted);
}

#[test]
fn the_text_size_scales_by_steps_and_an_older_save_has_the_normal_one() {
    assert_eq!(Settings::default().text_size, TextSize::Normal);
    let factors: Vec<f32> = TextSize::ALL.iter().map(|t| t.factor()).collect();
    assert_eq!(factors, [1.0, 1.25, 1.5]);
    let dir = Folder::new("text-size");
    dir.put("(version: 2, settings: (volume: 30))");
    assert_eq!(
        Keeper::open(dir.store()).save.settings.text_size,
        TextSize::Normal
    );
    dir.put("(version: 2, settings: (text_size: Large))");
    assert_eq!(
        Keeper::open(dir.store()).save.settings.text_size,
        TextSize::Large
    );
}

#[test]
fn the_volume_goes_by_steps() {
    let s = Settings::default();
    assert_eq!(s.with_volume(44).volume, 40);
    assert_eq!(s.with_volume(45).volume, 50);
    assert_eq!(s.with_volume(250).volume, 100);
    assert!(s.with_volume(0).silent() && s.with_volume(0).loudness() == 0.0);
    assert!((s.with_volume(50).loudness() - 0.5).abs() < 1e-6);
    let muted = Settings { muted: true, ..s };
    assert!(muted.silent() && muted.loudness() == 0.0);
}

/// The music has its own level, apart from the sounds, and the mute silences both.
#[test]
fn the_music_has_its_own_level() {
    let s = Settings::default();
    assert!((s.music_loudness() - 0.5).abs() < 1e-6, "half by default");
    let quiet = s.with_volume(10).with_music(100);
    assert!((quiet.loudness() - 0.1).abs() < 1e-6 && (quiet.music_loudness() - 1.0).abs() < 1e-6);
    assert_eq!(s.with_music(44).music, 40);
    assert_eq!(s.with_music(0).music_loudness(), 0.0);
    assert_eq!(Settings { muted: true, ..s }.music_loudness(), 0.0);
    // An older save has no music: it gets the default.
    let old: Settings = ron::from_str("(volume: 30)").expect("an old save");
    assert_eq!((old.volume, old.music), (30, 50));
}
