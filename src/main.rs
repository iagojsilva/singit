use std::fs;
use std::time::Duration;

use iced::{
    Element,
    Length::Fill,
    Subscription, Task, alignment, time,
    widget::{Container, button, column, container, image, scrollable, text},
};

use std::fs::File;

use rodio::{MixerDeviceSink, Player};
use std::io::BufReader;

type Timing = (Duration, Duration);
#[derive(Debug)]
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
    is_playing: bool,
    _audio_sink: MixerDeviceSink,
    current_screen: Screen,
}
enum Screen {
    MusicListing,
    MusicSetup,
    MusicPlayer,
}
#[derive(Clone)]
enum Message {
    Play,
    AudioFinished,
    Tick,
}

const TEXT_SIZE: u32 = 20;

impl AppState {
    pub fn view(&self) -> Container<'_, Message> {
        let mut elements: Vec<Element<'_, Message>> = vec![];
        match self.current_screen {
            Screen::MusicListing => {
                let thumbnail: Element<'_, Message> = image(&self.music.cover_path).into();
                let play_button: Element<'_, Message> =
                    button(thumbnail).on_press(Message::Play).into();

                elements = vec![play_button];
            }

            Screen::MusicPlayer => {
                let no_match: Element<'_, Message> = text("...").size(TEXT_SIZE).into();

                if self.is_playing {
                    let verse = self
                        .music
                        .verses
                        .iter()
                        .find(|verse| verse.index == self.current_verse_index);

                    elements = verse.map_or_else(
                        || vec![no_match],
                        |verse| {
                            let els: Vec<Element<'_, Message>> = vec![
                                text(verse.index.as_str()).size(TEXT_SIZE).into(),
                                text(verse.text.as_str()).size(TEXT_SIZE).into(),
                                text(verse.english_text.as_str()).size(TEXT_SIZE).into(),
                                text(verse.spoken_text.as_str()).size(TEXT_SIZE).into(),
                            ];
                            return els;
                        },
                    );
                }
            }
            Screen::MusicSetup => {}
        }

        container(scrollable(
            column(elements).align_x(alignment::Horizontal::Center),
        ))
        .padding(24)
        .center(Fill)
    }
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Play => {
                self.player.play();
                self.is_playing = true;
                self.current_screen = Screen::MusicPlayer;
                return Task::none();
            }
            Message::Tick => {
                let current_pos = self.player.get_pos();
                if self.player.empty() {
                    return Task::done(Message::AudioFinished);
                }

                let current_index = self
                    .music
                    .verses
                    .iter()
                    .find(|verse| current_pos >= verse.timing.0 && current_pos < verse.timing.1)
                    .map(|verse| verse.index.clone());

                if let Some(index) = current_index {
                    self.current_verse_index = index;
                }
                return Task::none();
            }
            Message::AudioFinished => {
                self.is_playing = false;
                Task::none()
            }
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.is_playing {
            time::every(Duration::from_millis(500)).map(|_| Message::Tick)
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

    let sink_handle =
        rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");

    let file = BufReader::new(File::open(&music.audio_filename).unwrap());
    let player = rodio::play(&sink_handle.mixer(), file).unwrap();
    player.pause();

    AppState {
        music,
        player,
        is_playing: false,
        _audio_sink: sink_handle,
        current_verse_index: "0".to_string(),
        current_screen: Screen::MusicListing,
    }
}

fn main() -> iced::Result {
    iced::application(load_state, AppState::update, AppState::view)
        .subscription(AppState::subscription)
        .run()
}
