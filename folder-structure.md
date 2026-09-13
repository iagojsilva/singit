# Suggested folder structure

The project should be organized by responsibility first and by screen when an individual screen becomes large. This keeps the Iced state/update/view relationship visible without leaving parsing, filesystem access, audio playback, and every view in `main.rs`.

## Target structure

```text
src/
├── main.rs
├── app/
│   ├── mod.rs
│   ├── update.rs
│   └── view/
│       ├── mod.rs
│       ├── components.rs
│       ├── listing.rs
│       ├── setup.rs
│       └── player.rs
├── music/
│   ├── mod.rs
│   └── loader.rs
└── playback.rs
```

The intended dependency direction is:

```text
main
  └── app
       ├── music
       ├── playback
       └── app::view
             └── music types
```

`music` should not depend on Iced or Rodio. `playback` should not depend on Iced. `main` should only configure and launch the application.

## `main.rs`

Keep the executable entry point small:

```rust
mod app;
mod music;
mod playback;

fn main() -> iced::Result {
    app::run()
}
```

The window icon and `iced::application` builder can instead remain here if keeping executable configuration at the crate root feels clearer. Either way, `main.rs` should contain startup configuration rather than domain models, parsing, views, or update logic.

## `music/mod.rs`

This module owns the music domain model:

```rust
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug)]
pub struct Timing {
    pub start: Duration,
    pub end: Duration,
}

#[derive(Debug)]
pub struct Verse {
    pub id: usize,
    pub text: String,
    pub spoken_text: String,
    pub english_text: String,
    pub timing: Timing,
}

#[derive(Debug)]
pub struct Song {
    pub id: usize,
    pub verses: Vec<Verse>,
    pub audio_filename: PathBuf,
    pub cover_path: PathBuf,
}

mod loader;

pub use loader::{MusicLoadError, load_songs};
```

Only expose fields and functions that other modules genuinely need. The example starts with public fields to make the extraction straightforward; accessors can be introduced later if invariants need protection.

## `music/loader.rs`

Move all music discovery and subtitle parsing here:

- `MusicLoadError`
- `parse_duration`
- `parse_verse`
- `parse_music`
- traversal of the `public` directory

Expose one high-level operation:

```rust
pub fn load_songs(path: impl AsRef<Path>) -> Result<Vec<Song>, MusicLoadError>;
```

Keep `parse_duration`, `parse_verse`, and `parse_music` private. Unit tests in this module can still access them:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_verse() {
        // ...
    }
}
```

This gives the application a clean boundary: it requests songs without knowing the directory layout or subtitle representation.

## `playback.rs`

Wrap the Rodio implementation so application logic does not directly manage `Decoder`, `File`, `Player`, and `MixerDeviceSink`:

```rust
pub struct Playback {
    player: Player,
    _sink: MixerDeviceSink,
}

impl Playback {
    pub fn new() -> Result<Self, PlaybackError>;
    pub fn load(&self, path: &Path) -> Result<(), PlaybackError>;
    pub fn play(&self);
    pub fn pause(&self);
    pub fn clear(&self);
    pub fn seek(&self, position: Duration) -> Result<(), PlaybackError>;
    pub fn position(&self) -> Duration;
    pub fn is_empty(&self) -> bool;
}
```

`App` then owns a `Playback` instead of individual Rodio types. The precise methods can follow the operations the update logic actually needs; do not add abstractions merely in anticipation of possible future requirements.

## `app/mod.rs`

Keep the central application vocabulary together:

- `AppState`
- `Screen`
- `SongSession`
- `Message`
- initialization
- song and verse lookup helpers
- `subscription`
- delegation to update and view modules

```rust
mod update;
mod view;

impl AppState {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        update::update(self, message)
    }

    pub fn view(&self) -> Element<'_, Message> {
        view::view(self)
    }
}
```

Keep one application-level `Message` enum for now. The screens currently share navigation, playback, translation, phonetic, and repeat behavior. Separate screen message enums become worthwhile only when screens acquire substantial independent state and update logic.

## `app/update.rs`

Move the existing `AppState::update` message match here. State transitions should remain centralized instead of being distributed among view modules.

```rust
use super::{AppState, Message, Screen};

pub(super) fn update(app: &mut AppState, message: Message) -> Task<Message> {
    match message {
        // Existing update branches.
    }
}
```

Because `update` is a child module of `app`, it can work with application internals without exposing them outside the application module.

## `app/view/mod.rs`

Dispatch to the view for the active screen:

```rust
mod components;
mod listing;
mod player;
mod setup;

pub(super) fn view(app: &AppState) -> Element<'_, Message> {
    match &app.current_screen {
        Screen::Listing => listing::view(app),
        Screen::Setup(session) => setup::view(app, session),
        Screen::Player {
            session,
            current_verse_id,
            ..
        } => player::view(app, session, *current_verse_id),
    }
}
```

## Screen view files

Move the existing view functions as follows:

- `build_music_listing_screen` to `view/listing.rs`
- `build_music_setup_screen` to `view/setup.rs`
- `build_music_player_screen` to `view/player.rs`
- `toolbar` and `to_element` to `view/components.rs`

Prefer a module-level `view` function in each screen module:

```rust
pub(super) fn view<'a>(
    app: &'a AppState,
    session: &'a SongSession,
) -> Element<'a, Message> {
    // Build the screen.
}
```

This makes dispatch read naturally as `listing::view(...)`, `setup::view(...)`, and `player::view(...)`.

## Extraction order

1. Extract `music/mod.rs` and `music/loader.rs`.
2. Extract the view functions without changing their behavior.
3. Move application state and update logic into `app/`.
4. Introduce the `Playback` wrapper.
5. Reduce `main.rs` to startup configuration.
6. Run formatting, compilation, tests, and Clippy after each step.

Start with the music module because it has the fewest dependencies. Leave the borrow-heavy Iced and Rodio boundaries until the existing domain and parsing code compile in their new locations.

## What to avoid

Avoid dividing the project only into syntactic categories such as:

```text
state.rs
message.rs
types.rs
utils.rs
```

Those names do not communicate which feature owns the code. A change to music loading would be spread across generic buckets instead of remaining within the `music` module.

Also avoid introducing a Cargo workspace or multiple crates at this size. Rust modules provide enough separation for the current application.

## References

- [Rust Book: Managing Growing Projects](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [Rust Book: Separating Modules into Different Files](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html)
- [Iced architecture](https://book.iced.rs/architecture.html)
- [Iced documentation: Scaling Applications](https://docs.iced.rs/)
- [Iced Todos example](https://github.com/iced-rs/iced/blob/master/examples/todos/src/main.rs)
- [Halloy source tree](https://github.com/squidowl/halloy/tree/main/src)
- [Sniffnet source tree](https://github.com/GyulyVGC/sniffnet/tree/main/src)
- [COSMIC Edit source tree](https://github.com/pop-os/cosmic-edit/tree/master/src)
