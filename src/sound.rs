//! Two soft notes for a reminder, computed here: there is no sound file.

use std::sync::OnceLock;

#[link(name = "winmm")]
extern "system" { fn PlaySoundW(sound: *const u8, module: *mut std::ffi::c_void, flags: u32) -> i32; }

const RATE: usize = 22_050;

fn chime() -> Vec<u8> {
    let length = RATE * 13 / 10;
    let mut out = b"RIFF".to_vec();
    out.extend((36 + length as u32 * 2).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    for value in [1u16, 1] { out.extend(value.to_le_bytes()); }
    for value in [RATE as u32, RATE as u32 * 2] { out.extend(value.to_le_bytes()); }
    for value in [2u16, 16] { out.extend(value.to_le_bytes()); }
    out.extend(b"data");
    out.extend((length as u32 * 2).to_le_bytes());
    for index in 0..length {
        let time = index as f32 / RATE as f32;
        let sum: f32 = [(0., 784.), (0.16, 1047.), (0.32, 1319.)].iter().map(|(start, tone)| {
            let since = time - start;
            // A wooden bar: a soft hit, then two tones that fade.
            if since < 0. { 0. } else { (since * 180.).min(1.) * ((since * tone * std::f32::consts::TAU).sin() * (-since * 5.5).exp() + 0.25 * (since * tone * 4. * std::f32::consts::TAU).sin() * (-since * 22.).exp()) }
        }).sum();
        let end = ((length - index) as f32 / 800.).min(1.);
        out.extend(((sum * end * 6500.) as i16).to_le_bytes());
    }
    out
}

pub fn ring() {
    static SOUND: OnceLock<Vec<u8>> = OnceLock::new();
    // SAFETY: the sound is never freed. 7: from the memory, without waiting, and nothing if it cannot be played.
    unsafe { PlaySoundW(SOUND.get_or_init(chime).as_ptr(), std::ptr::null_mut(), 7) };
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_sound_is_a_proper_file_that_never_saturates() {
        let sound = super::chime();
        assert_eq!((&sound[..4], sound.len() as u32), (&b"RIFF"[..], u32::from_le_bytes(sound[4..8].try_into().unwrap()) + 8));
        let loudest = sound[44..].chunks(2).map(|pair| i16::from_le_bytes([pair[0], pair[1]]).unsigned_abs()).max().unwrap();
        assert!((3000..20_000).contains(&loudest), "{loudest}");
    }
}
