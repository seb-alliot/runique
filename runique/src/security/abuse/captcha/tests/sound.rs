use super::*;

/// The beeps of `samples`: runs of 20 ms windows louder than the noise.
fn beeps(samples: &[i16]) -> usize {
    let loud: Vec<bool> = samples
        .chunks(160)
        .map(|window| window.iter().any(|s| s.unsigned_abs() > 8_000))
        .collect();
    loud.windows(2).filter(|pair| !pair[0] && pair[1]).count()
}

#[test]
fn as_many_beeps_are_heard_as_the_code_says() {
    let samples = samples(&[3, 1, 5, 2], &mut rand::rng());
    assert_eq!(beeps(&samples), 11);
}

#[test]
fn the_code_has_one_digit_per_series() {
    let sound = Sound::draw();
    assert_eq!(sound.code.len(), SERIES);
    assert!(sound.code.chars().all(|c| ('1'..='5').contains(&c)));
}

#[test]
fn the_file_says_its_own_size() {
    let file = wav(&[0; 10]);
    assert_eq!(file.len(), 64);
    assert_eq!(&file[..4], b"RIFF");
    assert_eq!(file[4..8], 56_u32.to_le_bytes());
    assert_eq!(file[40..44], 20_u32.to_le_bytes());
}
