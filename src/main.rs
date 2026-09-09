use clap::Parser;

use midi_stretcher::{Error, Exit, Result, stretch_midi};

use midi_stretcher::dispatch::ParserDispatcher;

#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = "midi-stretcher command-line")]
pub struct MidiStretcherCli {
    #[arg()]
    midi_files: Vec<iocore::Path>,
}
impl ParserDispatcher<Error> for MidiStretcherCli {
    fn dispatch(&self) -> Result<()> {
        for midi_file in self.midi_files.iter() {
            let midi_bytes = midi_file.read_bytes()?;
            let result = stretch_midi(&midi_bytes, 2.0)?;
            midi_file.write(&result)?;
            println!("doubled length of midi: {midi_file}")
        }
        Ok(())
    }
}

fn main() -> Exit {
    MidiStretcherCli::main()
}
