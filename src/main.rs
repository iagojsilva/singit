use std::{fs, time::Duration};

use iced::{
    Element, Task, Color, color,
    widget::{Container, button, column, container, row, rule, scrollable, text},
};
use std::fs::File;

use rodio;
use std::io::BufReader;

#[derive(Default)]
struct Music {
    verses: Vec<Verse>,
    audio_filename: String,
}

#[derive(Default)]
struct AppState {
    music: Music,
}
#[derive(Clone)]
enum Message {
    Play,
    AudioFinished,
}

async fn play_audio(audio_file: String) {
    let sink_handle =
        rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");

    let file = BufReader::new(File::open(audio_file).unwrap());
    let player = rodio::play(&sink_handle.mixer(), file).unwrap();

    player.sleep_until_end();
}

impl AppState {
    pub fn view(&self) -> Container<'_, Message> {
        let mut lyrics: Vec<Element<'_, Message>> = vec![button("Play").on_press(Message::Play).into()];
        let magic_index = "1".to_string();
        for verse in &self.music.verses {
        let mut color: Color = color!(20, 25, 30);
            if verse.index == magic_index {
                println!("verse index: {}, magic index: {}", verse.index, magic_index);
                color = Color::WHITE;
            }
            lyrics.push(text(verse.index.as_str()).color(color).into());
            lyrics.push(text(verse.text.as_str()).color(color).into());
            lyrics.push(text(verse.spoken_text.as_str()).color(color).into());
            lyrics.push(rule::horizontal(2).into())
        }

        container(scrollable(
            column(lyrics),
        ))
        .padding(24)
        .center(800)
    }
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Play => Task::perform(play_audio(self.music.audio_filename.clone()), |_| {
                Message::AudioFinished
            }),
            Message::AudioFinished => Task::none(),
        }
    }
}

type Timing = (Duration, Duration);
#[derive(Debug)]
struct Verse {
    index: String,
    text: String,
    spoken_text: String,
    timing: Timing,
    english_text: Option<String>,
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
    let fr_lyrics_filename = format!("{}-fr.srt", music_name);
    // let en_lyrics_filename = format!("{}-en.srt", music_name);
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

            let verse = Verse {
                text: lines[2].to_string(),
                spoken_text: lines[3].to_string(),
                english_text: Option::None,
                index: lines
                    .first()
                    .expect("First line of group doesn't exist")
                    .to_string(),
                timing: timing,
            };
            verse
        })
        .collect();

    Music {
        audio_filename: audio_filename,
        verses: fr_lyrics,
    }
}

fn load_state() -> AppState {
    let music = parse_music("public/derniere-danse/derniere-danse");
    AppState { music }
}

fn main() -> iced::Result {
    iced::application(load_state, AppState::update, AppState::view).run()
}
