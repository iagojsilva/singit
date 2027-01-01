use iced::{
    Color, Element, Length, Subscription, Task, alignment, font, time,
    widget::{
        Container, button, column, container, image, mouse_area, row, scrollable, text, toggler,
    },
};
use std::time::Duration;
use std::{
    fs::{self, read_dir},
    path::{Path, PathBuf},
};
use thiserror::Error;

mod playback;

#[derive(Debug)]
struct Timing {
    start: Duration,
    end: Duration,
}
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
    audio_filename: PathBuf,
    cover_path: PathBuf,
}
struct AppState {
    current_screen: Screen,
    songs: Vec<Song>,

    translate: bool,
    phonetic: bool,
    repeat: bool,

    playback: playback::Playback,
}
#[derive(Clone)]
struct SongSession {
    song_id: usize,
    selected_verses_id: Vec<usize>,
}
enum Screen {
    Listing,
    Setup(SongSession),
    Player {
        session: SongSession,
        current_verse_id: Option<usize>,
        is_playing: bool,
    },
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
    ToPlayer,
    BackToSetup,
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
        if self.songs.is_empty() {
            return container(
                text("No songs found. Add them to ~/singit and reopen the app.").size(TEXT_SIZE),
            )
            .center(Length::Fill);
        }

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

    fn build_music_player_screen(
        &self,
        SongSession {
            song_id,
            selected_verses_id,
        }: &SongSession,
        current_verse_id: Option<usize>,
    ) -> Container<'_, Message> {
        let back: Element<'_, Message> = button("go back").on_press(Message::BackToSetup).into();
        let play: Element<'_, Message> = button("play").on_press(Message::Play).into();
        let mut elements = vec![self.toolbar(Some(back), Some(play))];
        let verse_el: Vec<Element<'_, Message>> = selected_verses_id
            .iter()
            .map(|verse| {
                to_element(
                    current_verse_id.map_or(false, |verse_id| verse_id == *verse),
                    self.translate,
                    self.phonetic,
                    self.verse(*song_id, *verse)
                        .expect("song should exists here"),
                )
            })
            .collect();
        elements.extend(verse_el);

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

    fn toolbar<'a>(
        &self,
        back: Option<Element<'a, Message>>,
        play: Option<Element<'a, Message>>,
    ) -> Element<'a, Message> {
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

        let mut toolbar = row![translate, phonetic, repeat];
        match back {
            Some(el) => toolbar = toolbar.push(el),
            None => {}
        }
        match play {
            Some(el) => toolbar = toolbar.push(el),
            None => {}
        }
        return toolbar.into();
    }

    fn build_music_setup_screen(
        &self,
        song_id: usize,
        selected_verses_id: &[usize],
    ) -> Container<'_, Message> {
        let title = text("Select verses you want to repeat.").size(TEXT_SIZE + 10);
        let back: Element<'_, Message> = button("go back").on_press(Message::BackToListing).into();
        let play: Element<'_, Message> = button("play").on_press(Message::ToPlayer).into();
        let mut elements: Vec<Element<'_, Message>> = vec![];
        elements.push(row![title].into());
        elements.push(self.toolbar(Some(back), Some(play)));
        self.verses(song_id)
            .map(|verse| {
                let el = to_element(
                    selected_verses_id.contains(&verse.id),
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
        match &self.current_screen {
            Screen::Listing => self.build_music_listing_screen(),
            Screen::Setup(session) => {
                self.build_music_setup_screen(session.song_id, &session.selected_verses_id)
            }
            Screen::Player {
                session,
                current_verse_id,
                ..
            } => self.build_music_player_screen(session, *current_verse_id),
        }
    }
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::BackToListing => {
                self.playback.clear();
                self.current_screen = Screen::Listing;
                return Task::none();
            }
            Message::BackToSetup => {
                let current_screen = std::mem::replace(&mut self.current_screen, Screen::Listing);
                match current_screen {
                    Screen::Player { session, .. } => {
                        self.current_screen = Screen::Setup(session);
                        self.playback.pause();
                        self.repeat = false;
                    }
                    _ => return Task::none(),
                }

                return Task::none();
            }
            Message::ToPlayer => {
                let current_screen = std::mem::replace(&mut self.current_screen, Screen::Listing);
                match current_screen {
                    Screen::Setup(session) => {
                        self.current_screen = Screen::Player {
                            session: session,
                            is_playing: false,
                            current_verse_id: None,
                        };
                    }
                    _ => return Task::none(),
                }

                return Task::done(Message::Play);
            }
            Message::SongSelected(song) => {
                self.current_screen = Screen::Setup(SongSession {
                    song_id: song,
                    selected_verses_id: vec![],
                });
                return Task::none();
            }
            Message::VerseSelected(verse_id) => {
                if let Screen::Setup(session) = &mut self.current_screen {
                    let Some(_) = session
                        .selected_verses_id
                        .iter()
                        .find(|id| *id == &verse_id)
                    else {
                        session.selected_verses_id.push(verse_id);
                        return Task::none();
                    };
                    session.selected_verses_id.retain(|id| id != &verse_id);
                }
                return Task::none();
            }
            Message::Play => {
                let song_id = match &self.current_screen {
                    Screen::Player { session, .. } => session.song_id,
                    _ => return Task::none(),
                };

                let default_verses = self.verses_id(song_id);

                if let Screen::Player {
                    session:
                        SongSession {
                            selected_verses_id, ..
                        },
                    ..
                } = &mut self.current_screen
                {
                    if selected_verses_id.is_empty() {
                        *selected_verses_id = default_verses;
                    }
                    selected_verses_id.sort();
                }

                let start_index = match &self.current_screen {
                    Screen::Player { session, .. } => session.selected_verses_id[0],
                    _ => return Task::none(),
                };

                if self.playback.is_empty() {
                    let Some(song) = self.song(song_id) else {
                        return Task::none();
                    };
                    if let Err(playback_error) = self.playback.load(&song.audio_filename) {
                        eprintln!("{playback_error}");
                        return Task::none();
                    };
                }
                let verse = self.verse(song_id, start_index).unwrap();
                if let Err(seek_error) = self.playback.seek(verse.timing.start) {
                    eprintln!("{seek_error}");
                    return Task::none();
                }
                self.playback.play();

                if let Screen::Player {
                    current_verse_id,
                    is_playing,
                    ..
                } = &mut self.current_screen
                {
                    *current_verse_id = Some(start_index);
                    *is_playing = true;
                }

                return Task::none();
            }
            Message::Tick => {
                let song_id = match &self.current_screen {
                    Screen::Player { session, .. } => session.song_id,
                    _ => return Task::none(),
                };

                if self.playback.is_empty() {
                    return Task::done(Message::AudioFinished);
                }

                let current_pos = self.playback.position();
                let current_verse_id_from_player = self
                    .verses(song_id)
                    .find(|verse| {
                        current_pos >= verse.timing.start && current_pos < verse.timing.end
                    })
                    .map(|verse| verse.id);

                if let Screen::Player {
                    session:
                        SongSession {
                            song_id: _,
                            selected_verses_id,
                        },
                    current_verse_id,
                    is_playing,
                } = &mut self.current_screen
                {
                    if let Some(id) = current_verse_id_from_player {
                        if selected_verses_id.contains(&id) {
                            *current_verse_id = Some(id);
                        } else {
                            self.playback.pause();
                            *is_playing = false;
                            *current_verse_id = None;
                            match self.playback.seek(Duration::ZERO) {
                                Ok(()) => {
                                    if self.repeat {
                                        return Task::done(Message::Play);
                                    }
                                }
                                Err(error) => eprintln!("Could not restart audio: {error}"),
                            }
                            //return Task::done(Message::AudioFinished);
                            return Task::none();
                        }
                    }
                };

                return Task::none();
            }
            Message::AudioFinished => {
                if let Screen::Player {
                    session: _,
                    current_verse_id: _,
                    is_playing,
                } = &mut self.current_screen
                {
                    *is_playing = false;
                };
                return Task::none();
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
            Screen::Player { is_playing, .. } if is_playing => {
                return time::every(Duration::from_millis(1)).map(|_| Message::Tick);
            }
            _ => Subscription::none(),
        }
    }
}

fn parse_duration(value: &str) -> Result<Duration, MusicLoadError> {
    let (time, milliseconds) = value
        .split_once(',')
        .ok_or(MusicLoadError::InvalidSubtitle {
            reason: String::from("failed to split at ,"),
        })?;

    let mut parts = time.split(':');

    let hours = parts
        .next()
        .ok_or(MusicLoadError::InvalidSubtitle {
            reason: String::from("failed to parse hours"),
        })?
        .parse::<u64>()
        .map_err(|_| MusicLoadError::InvalidSubtitle {
            reason: String::from("could not parse hours"),
        })?;
    let minutes = parts
        .next()
        .ok_or(MusicLoadError::InvalidSubtitle {
            reason: String::from("failed to parse minutes"),
        })?
        .parse::<u64>()
        .map_err(|_| MusicLoadError::InvalidSubtitle {
            reason: String::from("could parse minutes"),
        })?;
    let seconds = parts
        .next()
        .ok_or(MusicLoadError::InvalidSubtitle {
            reason: String::from("failed to parse seconds"),
        })?
        .parse::<u64>()
        .map_err(|_| MusicLoadError::InvalidSubtitle {
            reason: String::from("could not parse seconds"),
        })?;
    let milliseconds =
        milliseconds
            .parse::<u64>()
            .map_err(|_| MusicLoadError::InvalidSubtitle {
                reason: String::from("failed to parse milliseconds"),
            })?;

    if parts.next().is_some() || minutes >= 60 || seconds >= 60 || milliseconds >= 1_000 {
        return Err(MusicLoadError::InvalidSubtitle {
            reason: String::from("failed to parse duration"),
        });
    }

    Ok(Duration::from_millis(
        hours * 3_600_000 + minutes * 60_000 + seconds * 1_000 + milliseconds,
    ))
}

#[derive(Debug, Error)]
enum MusicLoadError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("could not find the home directory")]
    HomeNotFound,
    #[error("{reason}")]
    InvalidSubtitle { reason: String },
    #[error(transparent)]
    PlaybackError(playback::PlaybackError),
}

fn parse_verse(group: &str) -> Result<Verse, MusicLoadError> {
    let mut lines = group.lines();

    let id = lines.next().ok_or_else(|| MusicLoadError::InvalidSubtitle {
        reason: String::from("id missing"),
    });
    let id: usize = id?.parse().map_err(|_| MusicLoadError::InvalidSubtitle {
        reason: String::from("id is not valid"),
    })?;
    let raw_timing = lines.next().ok_or_else(|| MusicLoadError::InvalidSubtitle {
        reason: String::from("timing missing"),
    });
    let timing = raw_timing?.split_once("-->").map_or(
        Err(MusicLoadError::InvalidSubtitle {
            reason: String::from("failed to split on delimeter -->"),
        }),
        |(start, end)| {
            return Ok(Timing {
                start: parse_duration(start.trim())?,
                end: parse_duration(end.trim())?,
            });
        },
    );

    let text = lines.next().ok_or_else(|| MusicLoadError::InvalidSubtitle {
        reason: String::from("text missing"),
    });
    let spoken_text = lines.next().ok_or_else(|| MusicLoadError::InvalidSubtitle {
        reason: String::from("spoken text missing"),
    });
    let english_text = lines.next().ok_or_else(|| MusicLoadError::InvalidSubtitle {
        reason: String::from("english text missing"),
    });

    Ok(Verse {
        text: text?.to_string(),
        spoken_text: spoken_text?.to_string(),
        english_text: english_text?.to_string(),
        id,
        timing: timing?,
    })
}

fn parse_music(base_path: &PathBuf, song_id: usize) -> Result<Song, MusicLoadError> {
    let cover_path = base_path.with_extension("jpg");
    let fr_lyrics_filename = base_path.with_extension("srt");
    let audio_filename = base_path.with_extension("mp3");

    let raw_fr_lyrics = fs::read_to_string(fr_lyrics_filename).map_err(MusicLoadError::Io);

    let fr_lyrics: Result<Vec<Verse>, MusicLoadError> = raw_fr_lyrics?
        .split("\n\n")
        .map(|group| parse_verse(group))
        .collect();

    Ok(Song {
        id: song_id,
        audio_filename,
        verses: fr_lyrics?,
        cover_path,
    })
}

fn songs_dir() -> Result<PathBuf, MusicLoadError> {
    let home = std::env::home_dir().ok_or(MusicLoadError::HomeNotFound)?;
    Ok(home.join("singit"))
}

fn load_songs(songs_dir: &Path) -> Result<Vec<Song>, MusicLoadError> {
    fs::create_dir_all(songs_dir).map_err(MusicLoadError::Io)?;
    let dirs = read_dir(songs_dir).map_err(MusicLoadError::Io)?;

    let mut songs: Vec<Song> = vec![];

    for (index, dir) in dirs.enumerate() {
        let dir = dir.map_err(MusicLoadError::Io)?.path();
        if !dir.is_dir() {
            continue;
        }
        let Some(filename) = dir.file_name() else {
            continue;
        };
        let base_path = dir.join(filename);
        match parse_music(&base_path, index) {
            Ok(song) => songs.push(song),
            Err(error) => eprintln!("skipping song {}: {error}", dir.display()),
        }
    }

    Ok(songs)
}

fn try_load_state() -> Result<AppState, MusicLoadError> {
    let songs = load_songs(&songs_dir()?)?;
    let playback = playback::Playback::new().map_err(MusicLoadError::PlaybackError)?;

    Ok(AppState {
        current_screen: Screen::Listing,
        songs,
        translate: false,
        repeat: false,
        phonetic: false,
        playback,
    })
}

fn load_state() -> AppState {
    try_load_state().expect("failed to load state")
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
