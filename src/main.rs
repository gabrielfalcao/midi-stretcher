use clap::Parser;

use midi_stretcher::{Error, Exit, Result, stretch_midi};

use midi_stretcher::dispatch::ParserDispatcher;

#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = "midi-stretcher command-line")]
pub struct MidiStretcherCli {
    #[arg(required = true)]
    midi_files: Vec<iocore::Path>,
    #[arg(short, long, default_value = "2.0", help = "by how much midi notes should be stretched for (.e.g.: 0.5 reduces the length of all notes by half)")]
    factor: f64,
}
impl MidiStretcherCli {
    pub fn factor(&self) -> f64 {
        let value: f64 = if self.factor < 0.0 {
            self.factor * -1.0
        } else {
            self.factor
        };
        value
    }
}
impl ParserDispatcher<Error> for MidiStretcherCli {
    fn dispatch(&self) -> Result<()> {
        for midi_file in self.midi_files.iter() {
            let midi_bytes = midi_file.read_bytes()?;
            let result = stretch_midi(&midi_bytes, self.factor())?;
            midi_file.write(&result)?;
            println!("doubled length of midi: {midi_file}")
        }
        Ok(())
    }
}

fn main() -> Exit {
    MidiStretcherCli::main()
}
