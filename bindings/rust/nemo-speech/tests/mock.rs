// SPDX-License-Identifier: Apache-2.0
use nemo_speech::{RecognitionOptions, Recognizer, RecognizerConfig, SpeechContext};

#[test]
fn offline_and_streaming_own_results() {
    if std::env::var_os("NEMO_SPEECH_TEST_MOCK").is_none() {
        return;
    }
    let recognizer = Recognizer::new(&RecognizerConfig::new("mock.gguf")).unwrap();
    let options = RecognitionOptions {
        language_code: Some("en-US".into()),
        enable_word_time_offsets: true,
        speech_contexts: vec![SpeechContext {
            phrases: vec!["hello".into()],
            boost: 2.0,
        }],
        ..Default::default()
    };
    let result = recognizer.recognize(&[0.0; 160], 16000, &options).unwrap();
    assert_eq!(result.text(), Some("hello world"));
    assert_eq!(result.alternatives[0].words[0].speaker_tag, 2);
    assert_eq!(result.alternatives[0].language_codes, ["en-US"]);
    let mut stream = recognizer.stream(&options).unwrap();
    stream.push(&[0.0; 16], 16000).unwrap();
    assert!(stream.push(&[0.0; 16], 8000).is_err());
    assert!(stream.poll().unwrap().is_none());
    stream.force_endpoint().unwrap();
    stream.finish().unwrap();
    assert!(stream.push(&[0.0], 16000).is_err());
    assert_eq!(stream.poll().unwrap().unwrap().text(), Some("hello world"));
    assert!(stream.poll().unwrap().is_none());
}

#[test]
fn native_error_is_copied() {
    if std::env::var_os("NEMO_SPEECH_TEST_MOCK").is_none() {
        return;
    }
    let recognizer = Recognizer::new(&RecognizerConfig::new("mock.gguf")).unwrap();
    let options = RecognitionOptions {
        language_code: Some("error".into()),
        ..Default::default()
    };
    let error = recognizer.recognize(&[0.0], 16000, &options).unwrap_err();
    assert_eq!(error.status, 3);
    assert_eq!(error.message, "mock error");
}

#[test]
fn interim_words_are_forwarded_and_copied() {
    if std::env::var_os("NEMO_SPEECH_TEST_MOCK").is_none() {
        return;
    }
    assert!(!RecognitionOptions::default().interim_words);
    let recognizer = Recognizer::new(&RecognizerConfig::new("mock.gguf")).unwrap();
    let options = RecognitionOptions {
        interim_results: true,
        enable_word_time_offsets: true,
        interim_words: true,
        ..Default::default()
    };
    let mut stream = recognizer.stream(&options).unwrap();
    stream.push(&[0.0; 160], 16000).unwrap();
    let result = stream.poll().unwrap().unwrap();
    assert!(!result.is_final);
    let word = &result.alternatives[0].words[0];
    assert_eq!(word.start_time_ms, 10);
    assert_eq!(word.end_time_ms, 120);
    stream.finish().unwrap();
    assert!(stream.poll().unwrap().unwrap().is_final);
    // The copied interim words remain valid after subsequent polls.
    assert_eq!(result.alternatives[0].words[0].start_time_ms, 10);
}

#[test]
fn salm_memory_profile_and_instructions_cross_the_abi() {
    if std::env::var_os("NEMO_SPEECH_TEST_MOCK").is_none() {
        return;
    }
    let mut salm = nemo_speech::SalmConfig::default();
    salm.encoder_path = Some("encoder.gguf".into());
    salm.max_sequences = 1;
    salm.n_cpu_moe = 32;
    salm.mtp_draft = 0;
    salm.batched = false;
    salm.n_ctx_per_sequence = 32768;
    salm.max_context = 32768;
    salm.n_batch = 512;
    salm.encoder_max_batch = 1;
    salm.encoder_ahead_seconds = 600;
    let mut config = RecognizerConfig::new("decoder.gguf");
    config.salm = Some(salm);
    let recognizer = Recognizer::new(&config).unwrap();
    let options = RecognitionOptions {
        instructions: Some("Transcribe the nearest speaker.".into()),
        ..Default::default()
    };
    assert_eq!(
        recognizer
            .recognize(&[0.0; 160], 16000, &options)
            .unwrap()
            .text(),
        Some("hello world")
    );
}
