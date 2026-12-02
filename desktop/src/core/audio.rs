use rodio::Source;
use rodio::source::SineWave;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

const OTT_UP: &[u8] = include_bytes!("../../../public/sounds/up.ott");
const OTT_PICKUP: &[u8] = include_bytes!("../../../public/sounds/pickup.ott");
const OTT_POP: &[u8] = include_bytes!("../../../public/sounds/pop.ott");

const TONE_FREQS: [f32; 13] = [
    0.0, 261.625, 277.175, 293.675, 311.125, 329.625, 349.225, 370.0, 392.0, 415.3, 440.0, 466.15,
    493.883,
];
const TEMPO_CODE: [u32; 32] = [
    25, 28, 31, 35, 40, 45, 50, 56, 63, 70, 80, 90, 100, 112, 125, 140, 160, 180, 200, 225, 250,
    285, 320, 355, 400, 450, 500, 565, 635, 715, 800, 900,
];

#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub tone: u8,
    pub length: u8,
    pub scale: u8,
    pub bpm: u32,
}

struct BitReader<'a> {
    buf: &'a [u8],
    ptr: usize,
    bit: usize,
}

impl<'a> BitReader<'a> {
    fn get_bits(&mut self, bits: usize) -> u32 {
        if self.ptr + 1 >= self.buf.len() {
            return 0;
        }
        let holding = ((self.buf[self.ptr] as u32) << 8) + (self.buf[self.ptr + 1] as u32);
        let shift = 16usize.saturating_sub(bits + self.bit);
        let mask = (1u32 << bits) - 1;
        let v = (holding >> shift) & mask;
        self.bit += bits;
        if self.bit > 7 {
            self.bit -= 8;
            self.ptr += 1;
        }
        v
    }
}

pub fn parse_ott(buf: &[u8]) -> Vec<Note> {
    let mut st = BitReader { buf, ptr: 0, bit: 0 };
    let mut notes = Vec::new();
    let mut scale: u8 = 0;
    let mut bpm: u32 = 120;

    st.get_bits(8);
    st.get_bits(8);
    st.get_bits(7);
    let k0 = st.get_bits(3);
    if k0 != 1 && k0 != 2 {
        return notes;
    }
    let name_len = st.get_bits(4) as usize;
    for _ in 0..name_len {
        st.get_bits(8);
    }
    let mut patterns = st.get_bits(8);
    while st.ptr < buf.len() && patterns > 0 {
        st.get_bits(3);
        st.get_bits(2);
        st.get_bits(4);
        let mut count = st.get_bits(8);
        if count > 100 {
            count = 100;
        }
        for _ in 0..count {
            if st.ptr >= buf.len() {
                break;
            }
            let k = st.get_bits(3);
            match k {
                0 => {
                    st.get_bits(2);
                }
                1 => {
                    let tone = st.get_bits(4) as u8;
                    let length = st.get_bits(3) as u8;
                    st.get_bits(2);
                    notes.push(Note { tone, length, scale, bpm });
                }
                2 => {
                    let s = st.get_bits(2) as u8;
                    scale = if s > 0 { s - 1 } else { 0 };
                }
                3 => {
                    st.get_bits(2);
                }
                4 => {
                    let t = st.get_bits(5) as usize;
                    bpm = *TEMPO_CODE.get(t).unwrap_or(&120);
                }
                5 => {
                    st.get_bits(4);
                }
                _ => {}
            }
        }
        if st.ptr >= buf.len() {
            break;
        }
        patterns -= 1;
    }
    notes
}

fn tone_freq(tone: u8, scale: u8) -> f32 {
    if tone == 0 || (tone as usize) > 12 {
        return 0.0;
    }
    TONE_FREQS[tone as usize] * ((1u32 << scale.min(5)) as f32)
}

fn tone_dur(length: u8, bpm: u32) -> f32 {
    let bpm = if bpm == 0 { 120 } else { bpm };
    let length = if length > 7 { 2 } else { length };
    (60.0 / bpm as f32) * (4.0 / ((1u32 << length) as f32))
}

#[derive(Clone, Copy)]
enum SoundKind {
    Hoop,
    Pickup,
    Pop,
}

pub struct Audio {
    tx: Option<Sender<SoundKind>>,
}

impl Audio {
    pub fn new() -> Self {
        let hoop_notes = {
            let n = parse_ott(OTT_UP);
            if n.is_empty() {
                vec![Note { tone: 8, length: 3, scale: 1, bpm: 300 }]
            } else {
                n
            }
        };
        let pickup_notes = {
            let n = parse_ott(OTT_PICKUP);
            if n.is_empty() {
                vec![Note { tone: 5, length: 3, scale: 1, bpm: 300 }]
            } else {
                n
            }
        };
        let pop_notes = {
            let n = parse_ott(OTT_POP);
            if n.is_empty() {
                vec![Note { tone: 3, length: 2, scale: 0, bpm: 140 }]
            } else {
                n
            }
        };

        let (tx, rx) = channel::<SoundKind>();
        std::thread::spawn(move || {
            let Ok(stream_handle) = rodio::DeviceSinkBuilder::open_default_sink() else {
                return;
            };
            let mixer = stream_handle.mixer();
            while let Ok(kind) = rx.recv() {
                let notes = match kind {
                    SoundKind::Hoop => &hoop_notes,
                    SoundKind::Pickup => &pickup_notes,
                    SoundKind::Pop => &pop_notes,
                };
                let mut offset_ms = 0u64;
                for n in notes {
                    let f = tone_freq(n.tone, n.scale);
                    let d = tone_dur(n.length, n.bpm).clamp(0.05, 1.2);
                    let dur = Duration::from_secs_f32(d);
                    if f > 0.0 {
                        let wave = SineWave::new(f)
                            .amplify(0.25)
                            .take_duration(dur)
                            .fade_in(Duration::from_millis(10))
                            .fade_out(Duration::from_millis(20))
                            .delay(Duration::from_millis(offset_ms));
                        mixer.add(wave);
                    }
                    offset_ms += (d * 1000.0) as u64;
                }
            }
        });

        Self { tx: Some(tx) }
    }

    pub fn play_hoop(&self) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(SoundKind::Hoop);
        }
    }

    pub fn play_pickup(&self) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(SoundKind::Pickup);
        }
    }

    pub fn play_pop(&self) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(SoundKind::Pop);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ott_files_parse() {
        assert!(!parse_ott(OTT_UP).is_empty(), "up.ott should parse notes");
        assert!(!parse_ott(OTT_PICKUP).is_empty(), "pickup.ott should parse notes");
        assert!(!parse_ott(OTT_POP).is_empty(), "pop.ott should parse notes");
    }
}
