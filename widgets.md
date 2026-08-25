# Widgets for the listening practice interface

This guide targets Iced 0.14 and maps the interface design to Iced widgets.
Many visually different components—cards, result banners, word chips, and
keyboard labels—are styled `Container` widgets rather than unique widget types.

## Core widgets

| Widget | Use in the interface | Documentation |
| --- | --- | --- |
| `Row` | Main sidebar/content split, audio controls, navigation items, word chips, and footer buttons | [Row](https://docs.rs/iced/0.14.0/iced/widget/struct.Row.html) |
| `Column` | Sidebar, page content, practice card, and vertically stacked controls | [Column](https://docs.rs/iced/0.14.0/iced/widget/struct.Column.html) |
| `Container` | Main card, sidebar background, result banner, word chips, and keyboard-key boxes | [Container](https://docs.rs/iced/0.14.0/iced/widget/struct.Container.html) |
| `Text` | Labels, timer, phrase number, feedback, lyrics, and translations | [Text](https://docs.rs/iced/0.14.0/iced/widget/type.Text.html) |
| `Button` | Play, back, sidebar navigation, translation toggle, retry, and next phrase | [Button](https://docs.rs/iced/0.14.0/iced/widget/struct.Button.html) |
| `TextInput` | A single-line answer field | [TextInput](https://docs.rs/iced/0.14.0/iced/widget/struct.TextInput.html) |
| `TextEditor` | A multiline answer field matching the taller box in the design | [TextEditor](https://docs.rs/iced/0.14.0/iced/widget/struct.TextEditor.html) |
| `Rule` | Sidebar divider and horizontal separators inside the card | [Rule](https://docs.rs/iced/0.14.0/iced/widget/struct.Rule.html) |
| `Space` | Flexible gaps that push controls to opposite sides | [Space](https://docs.rs/iced/0.14.0/iced/widget/struct.Space.html) |

Choose one input widget:

- Use `TextInput` if answers always occupy one line. Its value can be stored in
  a regular `String`.
- Use `TextEditor` for genuine multiline input. It stores
  `text_editor::Content` and produces `text_editor::Action` values. See the
  [official TextEditor example](https://docs.rs/iced/0.14.0/iced/widget/struct.TextEditor.html#example).

## Specialized elements

### Phrase progress

For a continuous bar, use
[`ProgressBar`](https://docs.rs/iced/0.14.0/iced/widget/struct.ProgressBar.html).

The design uses separate segments. To reproduce it precisely, create a `Row`
of short, styled `Container` widgets:

```rust
row![
    progress_segment(true),
    progress_segment(true),
    progress_segment(true),
    progress_segment(false),
]
.spacing(4)
```

Each segment can use the completed or pending color according to its state.

### Audio waveform

Iced has no built-in audio waveform widget. The available approaches are:

- [`Canvas`](https://docs.rs/iced/0.14.0/iced/widget/struct.Canvas.html) for a
  waveform drawn dynamically or synchronized with playback.
- [`Svg`](https://docs.rs/iced/0.14.0/iced/widget/struct.Svg.html) for a
  pre-generated vector waveform.
- [`Image`](https://docs.rs/iced/0.14.0/iced/widget/struct.Image.html) for a
  pre-generated PNG waveform.

Enable any optional features you use:

```toml
iced = { version = "0.14.0", features = ["canvas", "svg"] }
```

Audio playback itself is not a widget. Continue using Rodio and return the
playback operation to Iced as a `Task`.

### Playback speed

The `1x` control can use either:

- [`PickList`](https://docs.rs/iced/0.14.0/iced/widget/struct.PickList.html) with
  options such as `0.5x`, `0.75x`, and `1x`.
- A normal `Button` that cycles through the supported speeds.

### Icons

Use [`Svg`](https://docs.rs/iced/0.14.0/iced/widget/struct.Svg.html) for the ear,
headphones, book, chart, clock, arrows, and checkmark. Unicode symbols inside
`Text` or a custom icon font are simpler alternatives.

### Word chips and corrections

Each green or red word can be a styled container:

```rust
container(text(word))
```

The incorrect word, arrow, and correction can be arranged in a small column:

```rust
column![
    incorrect_word_chip,
    text("↑"),
    corrected_word_chip,
]
```

Use [`Row`](https://docs.rs/iced/0.14.0/iced/widget/struct.Row.html) with wrapping
or [`Grid`](https://docs.rs/iced/0.14.0/iced/widget/struct.Grid.html) if word
chips need to flow onto multiple lines.

### Translation disclosure

A special accordion widget is not required. Use a `Button` to toggle a boolean
in the application state and conditionally include the translation:

```rust
if state.show_translation {
    column![toggle_button, text(&phrase.english_text)]
} else {
    column![toggle_button]
}
```

### Scrolling and responsive layout

- Wrap the practice area in
  [`Scrollable`](https://docs.rs/iced/0.14.0/iced/widget/struct.Scrollable.html)
  when it may be taller than the window.
- Use
  [`Responsive`](https://docs.rs/iced/0.14.0/iced/widget/struct.Responsive.html)
  if the layout should reorganize based on the available dimensions.

## Non-widget APIs

Some visible behavior is handled outside the widget tree:

- Audio playback: Rodio executed through an Iced `Task`.
- Enter, Space, and R shortcuts: an Iced
  [`Subscription`](https://docs.rs/iced/0.14.0/iced/struct.Subscription.html)
  using
  [`event::listen_with`](https://docs.rs/iced/0.14.0/iced/event/fn.listen_with.html).
- Countdown timer:
  [`time::every`](https://docs.rs/iced/0.14.0/iced/time/fn.every.html) through a
  subscription.
- Window title and dimensions:
  [`window::Settings`](https://docs.rs/iced/0.14.0/iced/window/struct.Settings.html).
- Colors, borders, rounded corners, and shadows: `.style(...)` on `Container`,
  `Button`, the input widget, and other widgets.

The native title bar is normally supplied by the operating system rather than
constructed as an Iced widget.

## Suggested hierarchy

```text
Row
├── Container: sidebar
│   └── Column
│       ├── logo/title Row
│       ├── navigation Buttons
│       ├── Space
│       ├── Rule
│       └── streak Row
│
└── Container: main area
    └── Column
        ├── header Row
        │   ├── back Button
        │   ├── phrase/progress Column
        │   └── timer Row
        │
        ├── Container: practice card
        │   └── Column
        │       ├── audio controls Row
        │       ├── Rule
        │       ├── Text
        │       ├── TextInput or TextEditor
        │       ├── word-feedback Row or Grid
        │       ├── result Container
        │       ├── translation Button and conditional Column
        │       ├── shortcut hint Row
        │       └── retry/next Row
        │
        └── keyboard shortcuts Row
```

## Approximate imports

```rust
use iced::widget::{
    button, canvas, column, container, pick_list, progress_bar,
    row, rule, scrollable, space, svg, text, text_editor,
};
```

You will not necessarily use both `progress_bar` and segmented containers, or
both `text_input` and `text_editor`; those are alternative implementations.

The complete Iced widget index is available in the
[Iced 0.14 widget documentation](https://docs.rs/iced/0.14.0/iced/widget/index.html).
