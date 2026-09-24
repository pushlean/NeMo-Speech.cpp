// SPDX-License-Identifier: Apache-2.0
use nemo_speech::{RecognitionOptions, Recognizer, RecognizerConfig};
use std::{env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let model = args
        .next()
        .ok_or("usage: transcribe MODEL.gguf AUDIO.f32le SAMPLE_RATE")?;
    let audio_path = args.next().ok_or("missing AUDIO.f32le")?;
    let rate: i32 = args.next().ok_or("missing SAMPLE_RATE")?.parse()?;
    let bytes = fs::read(audio_path)?;
    if bytes.len() % 4 != 0 {
        return Err("audio must be mono little-endian f32 samples".into());
    }
    let pcm: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap()))
        .collect();

    let recognizer = Recognizer::new(&RecognizerConfig::new(model))?;
    let options = RecognitionOptions {
        enable_word_time_offsets: true,
        ..Default::default()
    };
    let result = recognizer.recognize(&pcm, rate, &options)?;
    println!("offline: {}", result.text().unwrap_or(""));

    let mut stream = recognizer.stream(&options)?;
    for chunk in pcm.chunks((rate.max(1) as usize / 5).max(1)) {
        stream.push(chunk, rate)?;
        while let Some(result) = stream.poll()? {
            println!(
                "stream{}: {}",
                if result.is_final { " final" } else { "" },
                result.text().unwrap_or("")
            );
        }
    }
    stream.finish()?;
    while let Some(result) = stream.poll()? {
        println!("stream final: {}", result.text().unwrap_or(""));
    }
    Ok(())
}
