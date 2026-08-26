use iced::{
    Color, Element, Length, Subscription, Task, alignment, font, time,
    widget::{
        Container, button, column, container, image, mouse_area, row, scrollable, text, toggler,
    },
};
use rodio::{Decoder, MixerDeviceSink, Player};
use std::fs::{self, File};
use std::time::Duration;

type Timing = (Duration, Duration);
#[derive(Debug, Clone)]
struct Verse {
    index: String,
    text: String,
    spoken_text: String,
    timing: Timing,
    english_text: String,
}

#[derive(Default)]
struct Music {
    verses: Vec<Verse>,
    audio_filename: String,
    cover_path: String,
}

struct AppState {
    music: Music,
    player: Player,
    current_verse_index: String,
    selected_verses: Vec<String>,
    is_playing: bool,
    _audio_sink: MixerDeviceSink,
    current_screen: Screen,
    translate: bool,
    phonetic: bool,
    repeat: bool,
}
enum Screen {
    MusicListing,
    MusicSetup,
    MusicPlayer,
}

impl Screen {}
#[derive(Clone)]
enum Message {
    Play,
    VerseSelected(Verse),
    MusicSelected,
    AudioFinished,
    Tick,
    TranslationToggled(bool),
    PhoneticToggled(bool),
    RepeatToggled(bool),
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
        let thumbnail: Element<'_, Message> = image(&self.music.cover_path)
            .scale(0.3_f32)
            .border_radius(10)
            .into();
        let music_button: Element<'_, Message> = button(thumbnail)
            .on_press(Message::MusicSelected)
            .style(|_, _| button::Style {
                background: Some(Color::TRANSPARENT.into()),
                ..button::Style::default()
            })
            .into();

        container(
            scrollable(
                column(vec![row![music_button].into()])
                    .align_x(alignment::Horizontal::Center)
                    .spacing(5)
                    .padding(24)
                    .width(Length::Fill),
            )
            .spacing(20),
        )
        .center(Length::Fill)
    }

    fn build_music_player_screen(&self) -> Container<'_, Message> {
        let mut elements: Vec<Element<'_, Message>> = vec![self.toolbar(true)];
        if self.is_playing {
            let verse: Vec<&Verse> = self
                .music
                .verses
                .iter()
                .filter(|verse| self.selected_verses.contains(&verse.index))
                .collect();

            let verse_el: Vec<Element<'_, Message>> = verse
                .into_iter()
                .map(|verse| {
                    to_element(
                        verse.index == self.current_verse_index,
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

    fn toolbar(&self, back_button: bool) -> Element<'_, Message> {
        let back: Element<'_, Message> = button("go back").on_press(Message::MusicSelected).into();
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
        if back_button {
            toolbar = toolbar.push(back);
        }
        return toolbar.into();
    }

    fn build_music_setup_screen(&self) -> Container<'_, Message> {
        let title = text("Select verses you want to repeat.").size(TEXT_SIZE + 10);
        let mut elements: Vec<Element<'_, Message>> = vec![];
        elements.push(row![title].into());
        elements.push(self.toolbar(false));
        self.music
            .verses
            .iter()
            .map(|verse| {
                let el = to_element(
                    self.selected_verses.contains(&verse.index.to_string()),
                    self.translate,
                    self.phonetic,
                    verse,
                );
                return mouse_area(el)
                    .on_press(Message::VerseSelected(verse.clone()))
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
            Screen::MusicListing => self.build_music_listing_screen(),
            Screen::MusicPlayer => self.build_music_player_screen(),
            Screen::MusicSetup => self.build_music_setup_screen(),
        }
    }
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::MusicSelected => {
                self.current_screen = Screen::MusicSetup;
                self.player.pause();
                self.repeat = false;

                return Task::none();
            }
            Message::VerseSelected(verse) => {
                let exists = self
                    .selected_verses
                    .iter()
                    .position(|index| index.to_string() == verse.index);

                if exists.is_none() {
                    self.selected_verses.push(verse.index);
                } else {
                    self.selected_verses.remove(exists.unwrap());
                }
                return Task::none();
            }
            Message::Play => {
                self.selected_verses.sort();
                if self.selected_verses.is_empty() {
                    self.selected_verses.extend(
                        self.music
                            .verses
                            .iter()
                            .map(|verse| verse.index.to_string()),
                    );
                }
                let start_index = &self.selected_verses[0];
                let verse = self
                    .music
                    .verses
                    .iter()
                    .find(|verse| verse.index == start_index.to_string())
                    .unwrap();
                let _ = self.player.try_seek(verse.timing.0);
                self.player.play();
                self.current_verse_index = start_index.to_string();
                self.current_screen = Screen::MusicPlayer;
                self.is_playing = true;
                return Task::none();
            }
            Message::Tick => {
                if self.player.empty() {
                    println!("not finished");
                    return Task::done(Message::AudioFinished);
                }

                let current_pos = self.player.get_pos();
                let current_index = self
                    .music
                    .verses
                    .iter()
                    .find(|verse| current_pos >= verse.timing.0 && current_pos < verse.timing.1)
                    .map(|verse| verse.index.clone());

                if let Some(index) = current_index {
                    if self.selected_verses.contains(&index) {
                        self.current_verse_index = index;
                    } else {
                        self.player.pause();
                        match self.player.try_seek(Duration::ZERO) {
                            Ok(()) => {
                                self.current_verse_index = "0".to_string();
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
        if self.is_playing {
            return time::every(Duration::from_millis(1)).map(|_| Message::Tick);
        } else {
            return Subscription::none();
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

fn parse_music(music_name: &str) -> Music {
    let cover_path = format!("{}-cover.jpg", music_name).to_string();
    let fr_lyrics_filename = format!("{}-fr.srt", music_name);
    let en_lyrics_filename = format!("{}-en.srt", music_name);
    let audio_filename = format!("{}.mp3", music_name);

    let raw_fr_lyrics =
        fs::read_to_string(fr_lyrics_filename).expect("Failed to read french lyrics");
    let raw_en_lyrics =
        fs::read_to_string(en_lyrics_filename).expect("Failed to read french lyrics");

    let en_lyrics: Vec<&str> = raw_en_lyrics
        .split("\n\n")
        .map(|group| {
            let lines: Vec<&str> = group.lines().collect();
            return lines[2];
        })
        .collect();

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

            let index = lines.first().expect("First line of group doesn't exist");
            let subtitle_index: usize = index.parse().expect("Failed to parse index");

            let verse = Verse {
                text: lines[2].to_string(),
                spoken_text: lines[3].to_string(),
                english_text: en_lyrics[subtitle_index
                    .checked_sub(1)
                    .expect("Failed to subtract one from index")]
                .to_string(),
                index: index.to_string(),
                timing: timing,
            };
            verse
        })
        .collect();

    Music {
        audio_filename: audio_filename,
        verses: fr_lyrics,
        cover_path,
    }
}

fn load_state() -> AppState {
    let music = parse_music("public/derniere-danse/derniere-danse");

    let file = File::open(&music.audio_filename).expect("failed to open audio");

    let decoder = Decoder::try_from(file).expect("failed to decode audio");
    let sink_handle =
        rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");

    let player = Player::connect_new(&sink_handle.mixer());
    player.append(decoder);
    player.pause();

    AppState {
        music,
        player,
        is_playing: false,
        translate: false,
        repeat: false,
        phonetic: false,
        _audio_sink: sink_handle,
        current_verse_index: "0".to_string(),
        selected_verses: vec![],
        current_screen: Screen::MusicListing,
    }
}

fn main() -> iced::Result {
    iced::application(load_state, AppState::update, AppState::view)
        .subscription(AppState::subscription)
        .run()
}
