#![allow(unused)]
pub(crate) mod errors;
pub use errors::{Error, Result, Exit};
pub mod dispatch;
pub use dispatch::{ParserDispatcher, SubcommandDispatcher, ArgsDispatcher};
use midly::{Smf, TrackEvent};

pub fn stretch_midi(input_bytes: &[u8], factor: f64) -> Result<Vec<u8>> {
    // Parse the standard MIDI file (SMF)
    let smf = Smf::parse(input_bytes)?;
    let mut stretched_smf = Smf::new(smf.header);

    // Iterate through tracks and modify event timings
    for track in smf.tracks {
        let mut stretched_track = Vec::new();
        for event in track {
            // Scale the delta time (timing between events)
            let raw_delta: u32 = event.delta.into();
            let new_delta = (raw_delta as f64 * factor).round() as u32;

            stretched_track.push(TrackEvent {
                delta: new_delta.into(),
                kind: event.kind,
            });
        }
        stretched_smf.tracks.push(stretched_track);
    }

    // Write back to a byte buffer
    let mut out_buffer = Vec::new();
    stretched_smf.write(&mut out_buffer).map_err(|_| "Failed to write MIDI")?;
    Ok(out_buffer)
}
