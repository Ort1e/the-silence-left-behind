# The Silence Left Behind

A card-duel deck-building roguelike: card-duel chains inside a run that climbs a map, fight after fight.
Two playable classes, in English and French, on Linux, Windows and the web.

## Play

- In the browser: <https://lahoche.com/the_silence_left_behind/>
- Downloads for Windows and Linux: this repository's **Releases**.

Bugs and ideas: the game's own **Make a report** button. Issues and pull requests are not taken here.

## This repository

A copy of the source at each release, one commit per version. What changed for players: [`CHANGELOG.md`](CHANGELOG.md).

The card illustrations are not included: plain pictures stand in for them, so a build from this source looks
different from the downloads.

Spoilers: `data/` holds every card, enemy and text of the game.

## Build

With a recent stable Rust (or `nix develop` first):

```sh
cargo run -p client --release
```

On Linux the game window needs the usual Bevy system packages (Vulkan, X11 or Wayland, ALSA, libudev).

## Licenses

See [`LICENSE.md`](LICENSE.md): code under MIT or Apache 2.0, game content under CC BY-NC 4.0, illustrations all
rights reserved by their artist.
