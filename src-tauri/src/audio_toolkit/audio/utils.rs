use anyhow::Result;
use hound::{WavReader, WavSpec, WavWriter};
use log::debug;
use std::io::Cursor;
use std::path::Path;

/// Read a WAV file and return normalised f32 samples.
pub fn read_wav_samples<P: AsRef<Path>>(file_path: P) -> Result<Vec<f32>> {
    let reader = WavReader::open(file_path.as_ref())?;
    let samples = reader
        .into_samples::<i16>()
        .map(|s| s.map(|v| v as f32 / i16::MAX as f32))
        .collect::<Result<Vec<f32>, _>>()?;
    Ok(samples)
}

/// Verify a WAV file by reading it back and checking the sample count.
pub fn verify_wav_file<P: AsRef<Path>>(file_path: P, expected_samples: usize) -> Result<()> {
    let reader = WavReader::open(file_path.as_ref())?;
    let actual_samples = reader.len() as usize;
    if actual_samples != expected_samples {
        anyhow::bail!(
            "WAV sample count mismatch: expected {}, got {}",
            expected_samples,
            actual_samples
        );
    }
    Ok(())
}

/// WAV spec used throughout Handy: 16 kHz, 16-bit, mono PCM.
fn wav_spec() -> WavSpec {
    WavSpec {
        channels: 1,
        sample_rate: 16000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    }
}

/// Encode audio samples into an in-memory WAV byte buffer (16 kHz, 16-bit, mono).
///
/// Useful for uploading audio to remote APIs (e.g. cloud ASR) without touching
/// the filesystem.
pub fn encode_wav_bytes(samples: &[f32]) -> Result<Vec<u8>> {
    let mut buffer = Cursor::new(Vec::<u8>::new());
    {
        let mut writer = WavWriter::new(&mut buffer, wav_spec())?;
        // Convert f32 samples to i16 for WAV
        for sample in samples {
            let sample_i16 = (sample * i16::MAX as f32) as i16;
            writer.write_sample(sample_i16)?;
        }
        writer.finalize()?;
    }
    Ok(buffer.into_inner())
}

/// Save audio samples as a WAV file
pub fn save_wav_file<P: AsRef<Path>>(file_path: P, samples: &[f32]) -> Result<()> {
    let bytes = encode_wav_bytes(samples)?;
    std::fs::write(file_path.as_ref(), bytes)?;
    debug!("Saved WAV file: {:?}", file_path.as_ref());
    Ok(())
}
