use rodio::{Decoder, OutputStream, Sink};
use std::{fs::File, io::BufReader, path::PathBuf};

pub fn play(path: PathBuf, volume: &str) -> Result<(), String> {
    let (_stream, handle) = OutputStream::try_default().map_err(|e| e.to_string())?;
    let sink = Sink::try_new(&handle).map_err(|e| e.to_string())?;
    let file = File::open(path).map_err(|e| e.to_string())?;
    sink.set_volume(volume.parse::<f32>().map_err(|e| e.to_string())?);
    sink.append(Decoder::new(BufReader::new(file)).map_err(|e| e.to_string())?);
    sink.sleep_until_end();
    Ok(())
}
