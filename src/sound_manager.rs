use rodio::{Decoder, OutputStream, Sink};
use std::io::Cursor;


pub const WORK_SOUND: &'static [u8] = include_bytes!("../sounds/work_sound.wav");
pub const SHORT_BREAK_SOUND: &'static [u8] = include_bytes!("../sounds/short_break_sound.wav");
pub const LONG_BREAK_SOUND: &'static [u8] = include_bytes!("../sounds/long_break_sound.wav");

pub struct SoundManager {
    /// The output stream for audio playback.
    /// This field is kept to ensure the stream remains active.
    _stream: OutputStream,
    /// The sink that controls audio playback (play, pause, stop).
    sink: Sink,
    sink2: Sink,
}

impl SoundManager {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (_stream, stream_handle) = OutputStream::try_default()?;
        let sink = Sink::try_new(&stream_handle)?;
        let sink2 = Sink::try_new(&stream_handle)?;
        Ok(Self { _stream, sink, sink2 })
    }
    
    pub fn play_sound(&self, sound_data: &'static [u8]) {
        let source = Decoder::new(Cursor::new(sound_data)).unwrap();
        // Probably will never use the second sink but ya never know
        if self.sink.empty() {
            self.sink.append(source);
        } else {self.sink2.append(source);}
    }
    
    pub fn stop_all(&self) {
        self.sink.stop();
    }
    
    pub fn _pause(&self) {
        self.sink.pause();
    }
    
    pub fn _resume(&self) {
        self.sink.play();
    }
    
    pub fn _wait_for_completion(&self) {
        self.sink.sleep_until_end();
    }

}
impl Drop for SoundManager {
    fn drop(&mut self) {
        self.sink.stop();
    }
}
