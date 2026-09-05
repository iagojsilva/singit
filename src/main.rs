use iced::{
    Color, Element, Length, Subscription, Task, alignment, font, time,
    widget::{
        Container, button, column, container, image, mouse_area, row, scrollable, text, toggler,
    },
};
use rodio::{Decoder, MixerDeviceSink, Player};
use std::fs::{self, File, read_dir};
use std::time::Duration;

type Timing = (Duration, Duration);
#[derive(Debug)]
struct Verse {
    id: usize,
    text: String,
    spoken_text: String,
    timing: Timing,
    english_text: String,
}

#[derive(Default, Debug)]
struct Song {
    id: usize,
    verses: Vec<Verse>,
    audio_filename: String,
    cover_path: String,
}
struct AppState {
    current_screen: Screen,

    songs: Vec<Song>,
    current_verse_id: Option<usize>,
    selected_verses_id: Vec<usize>,

    translate: bool,
    phonetic: bool,
    repeat: bool,

    is_playing: bool,
    player: Player,

    _audio_sink: MixerDeviceSink,
}
#[derive(Clone)]
enum Screen {
    Listing,
    Setup { song_id: usize },
    Player { song_id: usize },
}

#[derive(Clone)]
enum Message {
    Play,
    VerseSelected(usize),
    SongSelected(usize),
    AudioFinished,
    Tick,
    TranslationToggled(bool),
    PhoneticToggled(bool),
    RepeatToggled(bool),
    BackToListing,
    BackToSetup { song_id: usize },
}

impl AppState {
    fn song(&self, song_id: usize) -> Option<&Song> {
        self.songs.iter().find(|song| song.id == song_id)
    }
    fn verse(&self, song_id: usize, verse_id: usize) -> Option<&Verse> {
        self.song(song_id)
            .and_then(|song| song.verses.iter().find(|verse| verse.id == verse_id))
    }
    fn verses(&self, song_id: usize) -> impl Iterator<Item = &Verse> {
        self.song(song_id)
            .into_iter()
            .flat_map(|song| song.verses.iter())
    }
    fn verses_id(&self, song_id: usize) -> Vec<usize> {
        let Some(song) = self.song(song_id) else {
            return vec![];
        };
        song.verses.iter().map(|verse| verse.id).collect()
    }
    fn selected_verses(&self, song_id: usize) -> impl Iterator<Item = &Verse> {
        self.verses(song_id)
            .filter(|verse| self.selected_verses_id.contains(&verse.id))
    }

    fn toggle_verse(&mut self, verse_id: usize) {
        let Some(_) = self.selected_verses_id.iter().find(|id| *id == &verse_id) else {
            self.selected_verses_id.push(verse_id);
            return;
        };
        self.selected_verses_id.retain(|id| id != &verse_id);
    }
    fn is_verse_current(&self, id: usize) -> bool {
        self.current_verse_id
            .map_or_else(|| false, |current| current == id)
    }
    fn is_verse_selected(&self, id: usize) -> bool {
        self.selected_verses_id.contains(&id)
    }
}

const TEXT_SIZE: u32 = 20;
const COLOR_SELECTED: Color = Color::from_rgba8(246, 200, 95, 1.0);

fn to_element<'a>(
    is_selected: bool,
    translate: bool,
    phonetic: bool,
    verse: &'a Verse,
) -> Element<'a, Message> {
    let mut color = Color::from_rgba8(173, 173, 173, 1.0);
    let mut font = font::Font::DEFAULT;
    if is_selected {
        color = COLOR_SELECTED;
        font = font::Font {
            weight: font::Weight::Bold,
            ..font::Font::DEFAULT
        }
    };

    let mut verse_el = column![
        // text(verse.index.as_str()).size(TEXT_SIZE).into(),
        text(verse.text.as_str())
            .size(TEXT_SIZE)
            .font(font)
            .color(color)
    ]
    .align_x(alignment::Horizontal::Center)
    .padding(4);

    if translate {
        verse_el = verse_el.push(
            text(verse.english_text.as_str())
                .font(font)
                .size(TEXT_SIZE)
                .color(color),
        )
    }

    if phonetic {
        verse_el = verse_el.push(
            text(verse.spoken_text.as_str())
                .font(font)
                .size(TEXT_SIZE)
                .color(color),
        );
    }
    return verse_el.into();
}

impl AppState {
    fn build_music_listing_screen(&self) -> Container<'_, Message> {
        let mut thumbnails: Vec<Element<'_, Message>> = vec![];
        for song in self.songs.iter() {
            let thumbnail: Element<'_, Message> =
                image(&song.cover_path).width(100).border_radius(10).into();

            let music_button: Element<'_, Message> = button(thumbnail)
                .on_press(Message::SongSelected(song.id))
                .style(|_, _| button::Style {
                    background: Some(Color::TRANSPARENT.into()),
                    ..button::Style::default()
                })
                .into();
            thumbnails.push(music_button);
        }

        container(
            scrollable(
                column(thumbnails)
                    .align_x(alignment::Horizontal::Center)
                    .spacing(5)
                    .padding(24)
                    .width(Length::Fill),
            )
            .spacing(20),
        )
        .center(Length::Fill)
    }

    fn build_music_player_screen(&self, song_id: usize) -> Container<'_, Message> {
        let back: Element<'_, Message> = button("go back")
            .on_press(Message::BackToSetup { song_id })
            .into();
        let mut elements = vec![self.toolbar(Some(back))];
        if self.is_playing {
            let verse_el: Vec<Element<'_, Message>> = self
                .selected_verses(song_id)
                .map(|verse| {
                    to_element(
                        self.is_verse_current(verse.id),
                        self.translate,
                        self.phonetic,
                        verse,
                    )
                })
                .collect();
            elements.extend(verse_el);
        }

        container(
            scrollable(
                column(elements)
                    .align_x(alignment::Horizontal::Center)
                    .spacing(5)
                    .padding(24)
                    .width(Length::Fill),
            )
            .spacing(20),
        )
        .center(Length::Fill)
    }

    fn toolbar<'a>(&self, back: Option<Element<'a, Message>>) -> Element<'a, Message> {
        let play: Element<'_, Message> = button("play").on_press(Message::Play).into();
        let translate: Element<'_, Message> = toggler(self.translate)
            .label("translate")
            .on_toggle(Message::TranslationToggled)
            .into();
        let phonetic: Element<'_, Message> = toggler(self.phonetic)
            .label("phonetic")
            .on_toggle(Message::PhoneticToggled)
            .into();
        let repeat: Element<'_, Message> = toggler(self.repeat)
            .label("repeat")
            .on_toggle(Message::RepeatToggled)
            .into();

        let mut toolbar = row![play, translate, phonetic, repeat];
        match back {
            Some(el) => toolbar = toolbar.push(el),
            None => {}
        }
        return toolbar.into();
    }

    fn build_music_setup_screen(&self, song_id: usize) -> Container<'_, Message> {
        let title = text("Select verses you want to repeat.").size(TEXT_SIZE + 10);
        let back: Element<'_, Message> = button("go back").on_press(Message::BackToListing).into();
        let mut elements: Vec<Element<'_, Message>> = vec![];
        elements.push(row![title].into());
        elements.push(self.toolbar(Some(back)));
        self.verses(song_id)
            .map(|verse| {
                let el = to_element(
                    self.is_verse_selected(verse.id),
                    self.translate,
                    self.phonetic,
                    verse,
                );
                return mouse_area(el)
                    .on_press(Message::VerseSelected(verse.id))
                    .into();
            })
            .for_each(|el| elements.push(el));

        container(
            scrollable(
                column(elements)
                    .align_x(alignment::Horizontal::Center)
                    .spacing(5)
                    .padding(24)
                    .width(Length::Fill),
            )
            .spacing(20),
        )
        .center(Length::Fill)
    }

    pub fn view(&self) -> Container<'_, Message> {
        match self.current_screen {
            Screen::Listing => self.build_music_listing_screen(),
            Screen::Setup { song_id } => self.build_music_setup_screen(song_id),
            Screen::Player { song_id } => self.build_music_player_screen(song_id),
        }
    }
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::BackToListing => {
                self.selected_verses_id = vec![];
                self.current_verse_id = None;
                self.is_playing = false;

                self.player.clear();
                self.current_screen = Screen::Listing;
                return Task::none();
            }
            Message::BackToSetup { song_id } => {
                self.player.pause();
                self.is_playing = false;
                // TODO: Shouldn't need, a bug makes the song play while selecting veerses
                self.repeat = false;
                self.current_verse_id = None;
                self.current_screen = Screen::Setup { song_id };
                return Task::none();
            }
            Message::SongSelected(song) => {
                self.current_screen = Screen::Setup { song_id: song };

                return Task::none();
            }
            Message::VerseSelected(verse_id) => {
                self.toggle_verse(verse_id);
                return Task::none();
            }
            Message::Play => {
                let song_id = match self.current_screen {
                    Screen::Player { song_id } | Screen::Setup { song_id } => song_id,
                    Screen::Listing => return Task::none(),
                };
                if self.selected_verses_id.is_empty() {
                    self.selected_verses_id = self.verses_id(song_id)
                }

                self.selected_verses_id.sort();

                if self.player.empty() {
                    let Some(song) = self.song(song_id) else {
                        return Task::none();
                    };
                    let file = File::open(&song.audio_filename).expect("failed to open audio");

                    let decoder = Decoder::try_from(file).expect("failed to decode audio");
                    self.player.append(decoder);
                }
                let start_index = self.selected_verses_id[0];
                let verse = self.verse(song_id, start_index).unwrap();
                let _ = self.player.try_seek(verse.timing.0);
                self.player.play();
                self.current_verse_id = Some(start_index);
                self.current_screen = Screen::Player { song_id };
                self.is_playing = true;
                return Task::none();
            }
            Message::Tick => {
                let song_id = match self.current_screen {
                    Screen::Player { song_id } => song_id,
                    Screen::Listing | Screen::Setup { .. } => return Task::none(),
                };

                if self.player.empty() {
                    return Task::done(Message::AudioFinished);
                }

                let current_pos = self.player.get_pos();
                let current_verse_id = self
                    .verses(song_id)
                    .find(|verse| current_pos >= verse.timing.0 && current_pos < verse.timing.1)
                    .map(|verse| verse.id);

                if let Some(id) = current_verse_id {
                    if self.is_verse_selected(id) {
                        self.current_verse_id = Some(id);
                    } else {
                        self.player.pause();
                        match self.player.try_seek(Duration::ZERO) {
                            Ok(()) => {
                                self.current_verse_id = None;
                                if self.repeat {
                                    // self.player.play();
                                    return Task::done(Message::Play);
                                }
                            }
                            Err(error) => eprintln!("Could not restart audio: {error}"),
                        }
                        //return Task::done(Message::AudioFinished);
                        return Task::none();
                    }
                }
                return Task::none();
            }
            Message::AudioFinished => {
                self.is_playing = false;
                Task::none()
            }
            Message::TranslationToggled(translate) => {
                self.translate = translate;
                Task::none()
            }
            Message::PhoneticToggled(phonetic) => {
                self.phonetic = phonetic;
                Task::none()
            }
            Message::RepeatToggled(repeat) => {
                self.repeat = repeat;
                Task::none()
            }
        }
    }
    pub fn subscription(&self) -> Subscription<Message> {
        match self.current_screen {
            Screen::Player { .. } if self.is_playing => {
                return time::every(Duration::from_millis(1)).map(|_| Message::Tick);
            }
            _ => Subscription::none(),
        }
    }
}

fn parse_duration(value: &str) -> Option<Duration> {
    let (time, milliseconds) = value.split_once(',')?;

    let mut parts = time.split(':');

    let hours = parts.next()?.parse::<u64>().ok()?;
    let minutes = parts.next()?.parse::<u64>().ok()?;
    let seconds = parts.next()?.parse::<u64>().ok()?;
    let milliseconds = milliseconds.parse::<u64>().ok()?;

    if parts.next().is_some() || minutes >= 60 || seconds >= 60 || milliseconds >= 1_000 {
        return None;
    }

    Some(Duration::from_millis(
        hours * 3_600_000 + minutes * 60_000 + seconds * 1_000 + milliseconds,
    ))
}

fn parse_music(music_name: &str, song_id: usize) -> Song {
    let cover_path = format!("{}.jpg", music_name).to_string();
    let fr_lyrics_filename = format!("{}.srt", music_name);
    let audio_filename = format!("{}.mp3", music_name);

    let raw_fr_lyrics =
        fs::read_to_string(fr_lyrics_filename).expect("Failed to read french lyrics");

    let fr_lyrics: Vec<Verse> = raw_fr_lyrics
        .split("\n\n")
        .map(|group| {
            let lines: Vec<&str> = group.lines().collect();

            let timing = lines[1]
                .split_once("-->")
                .map(|(start, end)| {
                    return (
                        parse_duration(start.trim()).expect("Failed to parse start time"),
                        parse_duration(end.trim()).expect("Failed to parse end time"),
                    );
                })
                .expect("Failed to parse start and end");

            let id = lines.first().expect("First line of group doesn't exist");
            let id: usize = id.parse().unwrap();

            let verse = Verse {
                text: lines[2].to_string(),
                spoken_text: lines[3].to_string(),
                english_text: lines[4].to_string(),
                id,
                timing: timing,
            };
            verse
        })
        .collect();

    Song {
        id: song_id,
        audio_filename,
        verses: fr_lyrics,
        cover_path,
    }
}

fn load_state() -> AppState {
    let songs_path = "public";
    let dirs = read_dir(songs_path).expect("failed to read dir");

    let mut songs: Vec<Song> = vec![];

    for (index, dir) in dirs.enumerate() {
        let dir = dir.expect("failed to read dir entry");
        let path = dir.path();
        let path = path
            .to_str()
            .expect("failed to transform path buff to string");
        let filename = dir.file_name();
        let filename = filename
            .to_str()
            .expect("failed to transform path buff to string");
        let full_path = &format!("{}/{}", path, filename);
        let music = parse_music(full_path, index);
        songs.push(music);
    }

    let sink_handle =
        rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");

    let player = Player::connect_new(&sink_handle.mixer());

    AppState {
        current_screen: Screen::Listing,
        songs,
        current_verse_id: None,
        selected_verses_id: vec![],
        translate: false,
        repeat: false,
        phonetic: false,
        is_playing: false,
        player,
        _audio_sink: sink_handle,
    }
}

fn main() -> iced::Result {
    let icon = iced::window::icon::from_file_data(include_bytes!("../logo.png"), None)
        .expect("failed to load application icon");

    iced::application(load_state, AppState::update, AppState::view)
        .title("singit")
        .window(iced::window::Settings {
            icon: Some(icon),
            ..iced::window::Settings::default()
        })
        .subscription(AppState::subscription)
        .run()
}
