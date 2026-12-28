# Licenses

The Silence Left Behind has three parts, each under its own license.

| Part | Where | License |
| --- | --- | --- |
| **Code** | `crates/`, the build files | MIT or Apache 2.0, at your choice ([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)) |
| **Game content**: cards, enemies, events, every text and translation, the story, the world and its names | `data/` | Creative Commons Attribution-NonCommercial 4.0 ([`LICENSE-CONTENT.md`](LICENSE-CONTENT.md)) |
| **Card illustrations** | the picture files, with their artist named next to them | **All rights reserved by each artist.** Not covered by either license above |

## Card illustrations

Every illustration belongs to the artist who drew it, listed in [`crates/presenter/assets/CREDITS.md`](crates/presenter/assets/CREDITS.md).
The pictures are **not** in this repository (plain stand-ins take their place) and are shipped only inside the game's
downloads: you may not extract, copy, change, sell, train a model on, or reuse them, without the artist's written
permission.

## Third-party assets

Kept under their own licenses:

- Icons from [game-icons.net](https://game-icons.net) by the authors of the list per
  file, CC BY 3.0: that list is in `crates/presenter/assets/CREDITS.md`.
- Font: Alegreya Sans by Juan Pablo del Peral (Huerta Tipográfica), SIL Open Font License 1.1
  (`crates/client/assets/fonts/OFL.txt`).
- Sound effects (`crates/client/assets/sound/`): from Kenney's *Interface Sounds* pack, [kenney.nl/assets/interface-sounds](https://kenney.nl/assets/interface-sounds),
  CC0 1.0 (public domain; no credit needed, given anyway), trimmed and converted to mono WAV.
- Music (`crates/client/assets/sound/music.ogg` and its web copy): *Unsolved Investigation* by isaiah658,
  [opengameart.org](https://opengameart.org/content/unsolved-investigation), CC0 1.0 (`crates/client/assets/sound/LICENSE-music.txt`).

## Contributions

By sending a contribution you agree that code is licensed as MIT or Apache 2.0, and content as CC BY-NC 4.0, like the
part it goes into. Illustrations are only accepted with the artist's own terms written down.
