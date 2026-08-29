# Rust code review

## Overall assessment

The program is a solid early Rust application. It already uses several Rust ideas well: `Screen` models mutually exclusive screens, messages describe UI events, `parse_duration` uses `Option` and `?` cleanly, views borrow application state, and the audio `Decoder` is created when needed instead of being forced into a clonable data model.

The largest opportunity is the identity and ownership model. `AppState` owns every song in `songs`, but it also owns a cloned `Music` in `selected_song`. `Message` then carries more cloned `Music` and `Verse` values. This works around Iced's requirement that messages own their data, but it duplicates domain objects instead of giving them stable identities. That is the main JavaScript-like pattern in the code: passing whole object-shaped values around where Rust code would commonly pass a small ID.

The review below is ordered by importance. Line numbers refer to the current `src/main.rs`.

## 1. Represent selection with IDs, not cloned domain objects

Current design:

```rust
struct AppState {
    songs: Vec<Music>,
    selected_song: Option<Music>,
    // ...
}

enum Message {
    MusicSelected(Music),
    VerseSelected(Verse),
    // ...
}
```

The listing consequently clones every song (`self.songs.clone()` around line 112), the toolbar clones the selected song again (lines 179–184), and verse buttons clone complete verses (line 224).

### What I would change

Use indices as IDs for now:

```rust
struct AppState {
    songs: Vec<Music>,
    selected_song: Option<usize>,
    selected_verses: Vec<usize>,
    // ...
}

#[derive(Debug, Clone)]
enum Message {
    Play,
    SongSelected(usize),
    VerseToggled(usize),
    BackToSetup,
    // ...
}

impl AppState {
    fn selected_song(&self) -> Option<&Music> {
        self.selected_song.and_then(|index| self.songs.get(index))
    }
}
```

The listing becomes:

```rust
for (song_index, song) in self.songs.iter().enumerate() {
    let thumbnail = image(&song.cover_path).width(100).border_radius(10);
    let music_button = button(thumbnail)
        .on_press(Message::SongSelected(song_index));

    thumbnails.push(music_button.into());
}
```

And a verse button can send only its position:

```rust
for (verse_index, verse) in song.verses.iter().enumerate() {
    let verse_element = to_element(/* ... */, verse);
    elements.push(
        mouse_area(verse_element)
            .on_press(Message::VerseToggled(verse_index))
            .into(),
    );
}
```

### Why the current version is less idiomatic

There are two independently owned `Music` values representing one logical song. If a song in `songs` changes, `selected_song` becomes stale. The clones are therefore not just a performance cost; they weaken the model's correctness.

### Reusable Rust principle

Give long-lived entities one owner and refer to them using stable, cheap identity. Clone data when two truly independent values are wanted; do not clone merely to make borrowing convenient. For this app, vector indices are sufficient. If songs can later be inserted or removed while selected, introduce a `SongId` newtype or an arena with stable keys.

## 2. Make screen transitions explicit messages

The “go back” button sends `Message::MusicSelected` with the already selected song (lines 179–184). That message name and behavior do not match the user's action.

### What I would change

```rust
enum Message {
    SongSelected(usize),
    BackToSetup,
    // ...
}

// View
button("go back").on_press(Message::BackToSetup)

// Update
Message::BackToSetup => {
    self.player.pause();
    self.is_playing = false;
    self.current_screen = Screen::Setup;
    Task::none()
}
```

Also shorten the variants because their enum already supplies context:

```rust
enum Screen {
    Listing,
    Setup,
    Player,
}
```

### Why

Reusing a vaguely related message hides state transitions and causes unrelated side effects such as replacing the selected song and resetting `repeat`.

### Reusable principle

Enums are most useful when each variant states exactly what happened or what transition is requested. Prefer semantic events over generic setters or passing object snapshots.

## 3. Encode screen invariants instead of repeatedly calling `expect`

The setup and player screens assume a selected song exists, so the code repeatedly calls `expect("no song selected")`. This means `current_screen` and `selected_song` can represent invalid combinations such as `Screen::Player` plus `None`.

### A simple first improvement

Centralize access:

```rust
fn selected_song(&self) -> &Music {
    let index = self
        .selected_song
        .expect("setup/player screen requires a selected song");

    &self.songs[index]
}
```

That does not remove the invalid state, but it removes scattered checks and documents the invariant.

### A stronger design, if the state keeps growing

```rust
enum Screen {
    Listing,
    Setup { song: usize },
    Player { song: usize },
}
```

Then the song ID exists exactly in screens that require it. Do not make this refactor solely to eliminate two `expect` calls; it becomes worthwhile as screen-specific state grows.

### Reusable principle

“Make invalid states unrepresentable” means putting related data in the enum variant that requires it. Use this when several fields must stay synchronized.

## 4. Use the right type for verse indices

`Verse::index`, `current_verse_index`, and `selected_verses` use `String`. This leads to conversions such as `index.to_string()` during comparisons and collection (lines 218, 263, 281, and 291). It also makes `sort()` lexicographic: `"10"` sorts before `"2"`.

### What I would change

If the SRT index is genuinely numeric:

```rust
struct Verse {
    index: usize,
    // ...
}

struct AppState {
    current_verse_index: Option<usize>,
    selected_verses: Vec<usize>,
    // ...
}
```

Parse it once at the boundary:

```rust
let index = lines[0].parse::<usize>()?;
```

`Option<usize>` is better than the sentinel string `"0"`: `None` directly expresses that no verse is current.

### Why

Strings are presentation/storage formats, not automatically the correct domain type. Repeated conversions indicate that parsing happened too late.

### Reusable principle

Parse at system boundaries and keep strongly typed values internally. Types should encode meaning, and `Option<T>` should represent absence instead of magic sentinel values.

## 5. Parse files with `Result`; do not index untrusted text

`parse_music` can fail for many normal reasons, but it returns `Music` and uses `expect` plus unchecked indexing (`lines[1]` through `lines[4]`). A malformed or incomplete subtitle block panics with little context.

### What I would change

Make parsing fallible and validate each field:

```rust
#[derive(Debug)]
enum MusicLoadError {
    Io(std::io::Error),
    InvalidSubtitle { block: usize, reason: String },
}

fn parse_music(base_path: &Path) -> Result<Music, MusicLoadError> {
    let subtitle_path = base_path.with_extension("srt");
    let raw = fs::read_to_string(&subtitle_path)
        .map_err(MusicLoadError::Io)?;

    let verses = raw
        .split("\n\n")
        .enumerate()
        .map(|(block, group)| parse_verse(block, group))
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Music {
        verses,
        audio_filename: base_path.with_extension("mp3"),
        cover_path: base_path.with_extension("jpg"),
    })
}
```

A parser should use `lines.next().ok_or(...)` or slice pattern matching rather than assuming positions exist:

```rust
let mut lines = group.lines();
let index = lines.next().ok_or_else(/* ... */)?;
let timing = lines.next().ok_or_else(/* ... */)?;
let text = lines.next().ok_or_else(/* ... */)?;
let spoken_text = lines.next().ok_or_else(/* ... */)?;
let english_text = lines.next().ok_or_else(/* ... */)?;
```

Iced's initializer currently needs an `AppState`, so keep the fallible boundary separate:

```rust
fn try_load_state() -> Result<AppState, AppError> {
    // Use `?` here.
}

fn load_state() -> AppState {
    try_load_state().expect("failed to initialize application")
}
```

Later, the UI can display the initialization error instead of panicking.

### Why

`expect` is suitable for violated programmer invariants. Filesystem errors and malformed user files are expected runtime conditions, so they should be values in `Result`.

Also normalize line endings before splitting blocks, or parse blank lines explicitly. `.split("\n\n")` does not reliably recognize Windows-style `\r\n\r\n` separators.

### Reusable principle

Use `Option` when absence is the only failure information needed. Use `Result<T, E>` when callers need to understand or handle failure. Convert errors at boundaries, adding context rather than panicking deep inside parsing code.

## 6. Keep paths as `PathBuf`, not formatted UTF-8 strings

`load_state` converts `PathBuf` and `OsString` to `&str`, assumes Unicode, and then reconstructs a path with `format!("{path}/{filename}")` (lines 447–456). This is string-based path manipulation familiar from JavaScript, but Rust has platform-aware path types.

### What I would change

```rust
use std::path::{Path, PathBuf};

struct Music {
    verses: Vec<Verse>,
    audio_filename: PathBuf,
    cover_path: PathBuf,
}

for entry in fs::read_dir("public")? {
    let directory = entry?.path();

    if !directory.is_dir() {
        continue;
    }

    let Some(name) = directory.file_name() else {
        continue;
    };

    let base_path = directory.join(name);
    songs.push(parse_music(&base_path)?);
}
```

Then derive associated files with `base_path.with_extension("mp3")`, `with_extension("jpg")`, and `with_extension("srt")`.

### Why

Paths are not guaranteed to be valid UTF-8, and manually inserting `/` is platform-specific. The existing temporary bindings are also artifacts of borrowing strings from temporary path values.

### Reusable principle

Keep data in its domain type for as long as possible. Convert a `Path` to display text only at the UI/logging boundary.

## 7. Avoid iterator pipelines that only emulate a loop

The setup screen uses `.map(...).for_each(|el| elements.push(el))` (lines 211–227), while the player first collects matching verses and then collects elements (lines 142–162).

### What I would change

Use `extend` when transforming a collection:

```rust
elements.extend(song.verses.iter().enumerate().map(|(index, verse)| {
    let element = to_element(
        self.selected_verses.contains(&index),
        self.translate,
        self.phonetic,
        verse,
    );

    mouse_area(element)
        .on_press(Message::VerseToggled(index))
        .into()
}));
```

Remove intermediate vectors in the player:

```rust
elements.extend(
    song.verses
        .iter()
        .enumerate()
        .filter(|(index, _)| self.selected_verses.contains(index))
        .map(|(index, verse)| {
            to_element(
                self.current_verse_index == Some(index),
                self.translate,
                self.phonetic,
                verse,
            )
        }),
);
```

A plain `for` loop is also completely idiomatic when mutation or multiple steps make it clearer.

### Why

`map` communicates “transform values”; `for_each` plus `push` communicates mutation indirectly. Collecting only to iterate immediately allocates unnecessary vectors.

### Reusable principle

Choose iterator methods for their semantics, not merely to avoid `for`. Use `map`/`collect` or `extend` for transformations, and use loops for straightforward imperative work.

## 8. Match `Option` instead of checking and unwrapping

The verse toggle finds a position, checks `is_none()`, and then calls `unwrap()` in the other branch (lines 260–269).

### What I would change

```rust
match self
    .selected_verses
    .iter()
    .position(|index| *index == verse_index)
{
    Some(position) => {
        self.selected_verses.remove(position);
    }
    None => self.selected_verses.push(verse_index),
}
```

If selection order is irrelevant, a `HashSet<usize>` expresses membership and toggling better. If playback depends on ordering, keeping a `Vec<usize>` and sorting it is reasonable; do not introduce a set automatically.

### Why

Checking a variant and then unwrapping separates the proof from the value. Pattern matching performs both operations together.

### Reusable principle

Use `match`, `if let`, and `let else` to destructure enums. They make control flow exhaustive and carry the contained value into the correct branch.

## 9. Reduce the tick frequency and make playback state consistent

The subscription emits a message every millisecond (line 370), potentially causing roughly 1,000 UI update attempts per second. Human-visible lyric highlighting does not need that resolution. Also, when a non-selected verse is encountered and repeat is false, playback pauses and seeks to zero but `is_playing` remains true, so the subscription continues indefinitely.

### What I would change

```rust
fn subscription(&self) -> Subscription<Message> {
    if self.is_playing {
        time::every(Duration::from_millis(25)).map(|_| Message::Tick)
    } else {
        Subscription::none()
    }
}
```

When playback stops:

```rust
self.player.pause();
self.is_playing = false;
self.current_verse_index = None;
```

Then seek or enqueue `Message::Play` depending on repeat behavior. Also fix or remove `println!("not finished")` in the `player.empty()` branch—the condition means there is no queued audio.

### Why

The current frequency wastes CPU and battery, especially in a GUI. The boolean and actual player state can also disagree.

### Reusable principle

State flags should describe reality, and periodic work should run at the lowest frequency that satisfies the user-visible requirement. Performance work often begins by avoiding unnecessary work, not by optimizing individual expressions.

## 10. Prefer expression-oriented Rust for local values and returns

Several sections use mutable initialization followed by reassignment or explicit `return`, which resembles JavaScript/TypeScript control flow:

```rust
let mut color = DEFAULT_COLOR;
let mut font = font::Font::DEFAULT;
if is_selected {
    color = COLOR_SELECTED;
    font = /* ... */;
}
```

### What I would change

```rust
let (color, font) = if is_selected {
    (
        COLOR_SELECTED,
        font::Font {
            weight: font::Weight::Bold,
            ..font::Font::DEFAULT
        },
    )
} else {
    (Color::from_rgba8(173, 173, 173, 1.0), font::Font::DEFAULT)
};
```

Use the final expression instead of `return`:

```rust
verse_element.into()
```

And simplify the subscription as shown above. Likewise, `format!` already returns a `String`, so this allocates twice unnecessarily:

```rust
let cover_path = format!("{music_name}.jpg");
```

not:

```rust
let cover_path = format!("{}.jpg", music_name).to_string();
```

### Why

These are small issues, not architectural problems. Expression-oriented code reduces mutable states a reader must track and is conventional Rust style.

### Reusable principle

Blocks, `if`, and `match` produce values in Rust. Prefer constructing the desired value once over initializing and mutating it, but keep mutation when it is genuinely the clearest approach.

## 11. Remove unused or misleading derivations and declarations

`Music` derives `Default`, but the code constructs every field explicitly. `impl Screen {}` is empty. Both add noise without behavior.

### What I would change

```rust
#[derive(Clone)] // Clone may also become unnecessary after using IDs.
struct Music {
    // ...
}
```

Delete the empty `impl Screen {}`.

### Why

`Default` promises that a meaningful default value exists. An empty audio filename and cover path may not be a valid song. Traits should express useful capabilities, not be derived preemptively.

### Reusable principle

Derive traits because callers need their semantics. In particular, ask whether a type has a meaningful default rather than treating `Default` as boilerplate convenience.

## 12. Small naming and organization improvements

These changes are lower priority:

- Rename `to_element` to `verse_element` or make it a `Verse` method only if it remains presentation-specific. `to_element` does not say what is being converted.
- Rename `fr_lyrics` to `verses`; each `Verse` already contains French, phonetic, and English text.
- Rename `translate` to `show_translation` and `phonetic` to `show_phonetics`; booleans read more clearly as predicates.
- Replace `Option::None` with the conventional `None`.
- Fix messages such as `"should had selected song"` to describe the invariant precisely.
- Consider extracting `handle_play` and `handle_tick` once `update` becomes difficult to scan. Do not split every match arm merely to satisfy a line-count lint.
- `Timing` as a tuple is acceptable while it remains tiny. If `.0` and `.1` become hard to read, use `struct Timing { start: Duration, end: Duration }`.

## Code that is already idiomatic

These parts should not be changed merely for novelty:

- `parse_duration` uses `split_once`, iterator parsing, `.ok()?`, validation, and `Option` appropriately. It is a good example of concise parsing when detailed error reporting is unnecessary.
- `Screen` as an enum is the right starting point for mutually exclusive UI modes.
- `Message` as an enum and `update` as a match fit Iced's architecture naturally.
- Toggle messages carry the new boolean value, and update uses that value directly.
- Conditional `.push(...)` calls in `to_element` are straightforward and ensure hidden widgets do not occupy layout space.
- Keeping `MixerDeviceSink` in `AppState` with an underscore-prefixed name correctly communicates that it must remain alive even though it is not otherwise read.
- Creating a fresh `Decoder` from the selected song's filename is better than trying to make `Decoder` implement `Clone` or storing it in every `Music`.
- Embedding the logo with `include_bytes!` avoids a runtime icon-path dependency.

## Suggested refactoring order

Avoid rewriting everything simultaneously. A useful sequence is:

1. Change `selected_song` and the selection messages to use indices.
2. Change verse indices and selection to `usize`/`Option<usize>`.
3. Introduce fallible `parse_music` and path-native `PathBuf` fields.
4. Fix playback state and lower the tick frequency.
5. Apply the smaller expression/style cleanups.

After each step, run:

```sh
cargo fmt
cargo clippy --all-targets --all-features
cargo test
```

Do not feel compelled to enable every `clippy::pedantic` lint in normal development. I used it to find review candidates, but warnings such as “too many lines” or “too many booleans” are prompts for judgment, not automatic defects.

## The three most important Rust concepts to learn here

1. **Ownership should follow identity.** Store each song once and pass small IDs through messages. A clone creates an independent value; it should not be the default solution to a borrowing problem.
2. **Model state with types.** Use numeric verse IDs, `Option` for absence, and enum variants containing the data required by each state. Good types remove conversions, sentinel values, and impossible combinations.
3. **Treat failure as data at boundaries.** Files and subtitle contents are fallible inputs. Parse them into typed internal data with `Result` and `?`, adding context as errors move upward; reserve `expect` for genuine invariants.
