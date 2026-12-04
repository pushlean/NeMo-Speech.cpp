// SPDX-License-Identifier: Apache-2.0
//! Raw, unsafe bindings to the installed `nemo_speech/asr.h` C ABI.
#![allow(non_camel_case_types)]

use std::ffi::{c_char, c_int};

#[repr(C)]
pub struct nemo_speech_asr_recognizer {
    _private: [u8; 0],
}
#[repr(C)]
pub struct nemo_speech_asr_stream {
    _private: [u8; 0],
}
#[repr(C)]
pub struct nemo_speech_asr_result {
    _private: [u8; 0],
}

pub type nemo_speech_asr_status = c_int;
pub const NEMO_SPEECH_ASR_OK: c_int = 0;
pub const NEMO_SPEECH_ASR_ERROR_INVALID_ARGUMENT: c_int = 1;
pub const NEMO_SPEECH_ASR_ERROR_OUT_OF_MEMORY: c_int = 2;
pub const NEMO_SPEECH_ASR_ERROR_RUNTIME: c_int = 3;
pub const NEMO_SPEECH_ASR_ERROR_CANCELLED: c_int = 4;
pub type nemo_speech_asr_decoder_kind = c_int;
pub const NEMO_SPEECH_ASR_DECODER_GREEDY: c_int = 0;
pub const NEMO_SPEECH_ASR_DECODER_FLASHLIGHT: c_int = 1;

#[repr(C)]
pub struct nemo_speech_asr_backend_config {
    pub size: usize,
    pub gpu: i32,
}
#[repr(C)]
pub struct nemo_speech_asr_model_config {
    pub size: usize,
    pub path: *const c_char,
    pub name: *const c_char,
}
#[repr(C)]
pub struct nemo_speech_asr_streaming_config {
    pub size: usize,
    pub chunk_size: f32,
    pub ctc_left_padding: f32,
    pub ctc_right_padding: f32,
    pub rnnt_right_context: i32,
}
#[repr(C)]
pub struct nemo_speech_asr_decoder_config {
    pub size: usize,
    pub kind: c_int,
    pub flashlight_lm: *const c_char,
    pub flashlight_lexicon: *const c_char,
    pub flashlight_tokenizer: *const c_char,
    pub beam_size: i32,
    pub beam_size_token: i32,
    pub beam_threshold: f64,
    pub lm_weight: f64,
    pub word_insertion_score: f64,
    pub max_boost: f64,
}
#[repr(C)]
pub struct nemo_speech_asr_vad_config {
    pub size: usize,
    pub model_path: *const c_char,
    pub enable_masking: bool,
    pub onset: f32,
    pub offset: f32,
}
#[repr(C)]
pub struct nemo_speech_asr_endpointing_config {
    pub size: usize,
    pub enable: bool,
    pub vad_based: bool,
    pub stop_history_eou_ms: i32,
}
#[repr(C)]
pub struct nemo_speech_asr_postproc_config {
    pub size: usize,
    pub profanity_list_path: *const c_char,
    pub itn_model_dir: *const c_char,
    pub pnc_model_path: *const c_char,
}
#[repr(C)]
pub struct nemo_speech_asr_diar_config {
    pub size: usize,
    pub model_path: *const c_char,
    pub chunk_frames: i32,
    pub right_context_frames: i32,
    pub left_context_frames: i32,
    pub fifo_frames: i32,
    pub spkcache_frames: i32,
    pub update_period_frames: i32,
}
#[repr(C)]
pub struct nemo_speech_asr_batching_config {
    pub size: usize,
    pub enable: bool,
    pub max_batch_size: i32,
    pub max_queue_delay_us: i32,
    pub max_queue_depth: i32,
    pub ingress_cohort_delay_us: i32,
    pub state_arena_slots: i32,
}
#[repr(C)]
pub struct nemo_speech_asr_salm_config {
    pub size: usize,
    pub encoder_path: *const c_char,
    pub max_sequences: i32,
    pub mtp_draft: i32,
    pub n_cpu_moe: i32,
    pub batched: i32,
    pub n_ctx_per_sequence: i32,
    pub max_context: i32,
    pub n_batch: i32,
    pub encoder_max_batch: i32,
    pub encoder_ahead_seconds: i32,
}
#[repr(C)]
pub struct nemo_speech_asr_recognizer_config {
    pub size: usize,
    pub backend: *const nemo_speech_asr_backend_config,
    pub model: *const nemo_speech_asr_model_config,
    pub streaming: *const nemo_speech_asr_streaming_config,
    pub decoder: *const nemo_speech_asr_decoder_config,
    pub vad: *const nemo_speech_asr_vad_config,
    pub endpointing: *const nemo_speech_asr_endpointing_config,
    pub postproc: *const nemo_speech_asr_postproc_config,
    pub diar: *const nemo_speech_asr_diar_config,
    pub batching: *const nemo_speech_asr_batching_config,
    pub salm: *const nemo_speech_asr_salm_config,
}
#[repr(C)]
pub struct nemo_speech_asr_speech_context {
    pub size: usize,
    pub phrases: *const *const c_char,
    pub phrase_count: usize,
    pub boost: f32,
}
#[repr(C)]
pub struct nemo_speech_asr_recognition_options {
    pub size: usize,
    pub request_id: *const c_char,
    pub language_code: *const c_char,
    pub interim_results: bool,
    pub enable_word_time_offsets: bool,
    pub enable_automatic_punctuation: bool,
    pub verbatim_transcripts: bool,
    pub profanity_filter: bool,
    pub stop_history_eou_ms: i32,
    pub speech_contexts: *const nemo_speech_asr_speech_context,
    pub speech_context_count: usize,
    pub max_alternatives: i32,
    pub enable_speaker_diarization: bool,
    pub max_speaker_count: i32,
    pub interim_words: bool,
    pub instructions: *const c_char,
}

extern "C" {
    pub fn nemo_speech_asr_native_nvfp4(gpu: i32) -> bool;
    pub fn nemo_speech_asr_recognition_options_default() -> nemo_speech_asr_recognition_options;
    pub fn nemo_speech_asr_create(
        cfg: *const nemo_speech_asr_recognizer_config,
        out: *mut *mut nemo_speech_asr_recognizer,
    ) -> nemo_speech_asr_status;
    pub fn nemo_speech_asr_destroy(recognizer: *mut nemo_speech_asr_recognizer);
    pub fn nemo_speech_asr_recognize_f32(
        recognizer: *mut nemo_speech_asr_recognizer,
        options: *const nemo_speech_asr_recognition_options,
        samples: *const f32,
        n_samples: usize,
        sample_rate: i32,
        out: *mut *mut nemo_speech_asr_result,
    ) -> nemo_speech_asr_status;
    pub fn nemo_speech_asr_streaming_recognize(
        recognizer: *mut nemo_speech_asr_recognizer,
        options: *const nemo_speech_asr_recognition_options,
        out: *mut *mut nemo_speech_asr_stream,
    ) -> nemo_speech_asr_status;
    pub fn nemo_speech_asr_stream_push_f32(
        stream: *mut nemo_speech_asr_stream,
        samples: *const f32,
        n_samples: usize,
        sample_rate: i32,
    ) -> nemo_speech_asr_status;
    pub fn nemo_speech_asr_stream_force_endpoint(
        stream: *mut nemo_speech_asr_stream,
    ) -> nemo_speech_asr_status;
    pub fn nemo_speech_asr_stream_finish(
        stream: *mut nemo_speech_asr_stream,
    ) -> nemo_speech_asr_status;
    pub fn nemo_speech_asr_stream_next(
        stream: *mut nemo_speech_asr_stream,
        out: *mut *mut nemo_speech_asr_result,
    ) -> nemo_speech_asr_status;
    pub fn nemo_speech_asr_stream_close(stream: *mut nemo_speech_asr_stream);
    pub fn nemo_speech_asr_result_is_final(result: *const nemo_speech_asr_result) -> bool;
    pub fn nemo_speech_asr_result_audio_processed(result: *const nemo_speech_asr_result) -> f32;
    pub fn nemo_speech_asr_result_channel_tag(result: *const nemo_speech_asr_result) -> i32;
    pub fn nemo_speech_asr_result_alternative_count(result: *const nemo_speech_asr_result)
        -> usize;
    pub fn nemo_speech_asr_result_transcript(
        result: *const nemo_speech_asr_result,
        alt: usize,
    ) -> *const c_char;
    pub fn nemo_speech_asr_result_confidence(
        result: *const nemo_speech_asr_result,
        alt: usize,
    ) -> f32;
    pub fn nemo_speech_asr_result_word_count(
        result: *const nemo_speech_asr_result,
        alt: usize,
    ) -> usize;
    pub fn nemo_speech_asr_result_word_text(
        result: *const nemo_speech_asr_result,
        alt: usize,
        i: usize,
    ) -> *const c_char;
    pub fn nemo_speech_asr_result_word_start_time(
        result: *const nemo_speech_asr_result,
        alt: usize,
        i: usize,
    ) -> i32;
    pub fn nemo_speech_asr_result_word_end_time(
        result: *const nemo_speech_asr_result,
        alt: usize,
        i: usize,
    ) -> i32;
    pub fn nemo_speech_asr_result_word_confidence(
        result: *const nemo_speech_asr_result,
        alt: usize,
        i: usize,
    ) -> f32;
    pub fn nemo_speech_asr_result_word_speaker_tag(
        result: *const nemo_speech_asr_result,
        alt: usize,
        i: usize,
    ) -> i32;
    pub fn nemo_speech_asr_result_language_count(
        result: *const nemo_speech_asr_result,
        alt: usize,
    ) -> usize;
    pub fn nemo_speech_asr_result_language_code(
        result: *const nemo_speech_asr_result,
        alt: usize,
        i: usize,
    ) -> *const c_char;
    pub fn nemo_speech_asr_result_destroy(result: *mut nemo_speech_asr_result);
    pub fn nemo_speech_asr_last_error() -> *const c_char;
    pub fn nemo_speech_asr_version() -> *const c_char;
}

#[cfg(all(test, target_pointer_width = "64"))]
mod layout_tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    #[test]
    fn matches_c_header_layout() {
        // Values from a C compiler using include/nemo_speech/asr.h.
        assert_eq!(size_of::<nemo_speech_asr_backend_config>(), 16);
        assert_eq!(size_of::<nemo_speech_asr_model_config>(), 24);
        assert_eq!(size_of::<nemo_speech_asr_streaming_config>(), 24);
        assert_eq!(size_of::<nemo_speech_asr_decoder_config>(), 80);
        assert_eq!(size_of::<nemo_speech_asr_vad_config>(), 32);
        assert_eq!(size_of::<nemo_speech_asr_endpointing_config>(), 16);
        assert_eq!(size_of::<nemo_speech_asr_postproc_config>(), 32);
        assert_eq!(size_of::<nemo_speech_asr_diar_config>(), 40);
        assert_eq!(size_of::<nemo_speech_asr_batching_config>(), 32);
        assert_eq!(size_of::<nemo_speech_asr_salm_config>(), 32);
        assert_eq!(size_of::<nemo_speech_asr_recognizer_config>(), 88);
        assert_eq!(offset_of!(nemo_speech_asr_recognizer_config, salm), 80);
        assert_eq!(size_of::<nemo_speech_asr_speech_context>(), 32);
        assert_eq!(size_of::<nemo_speech_asr_recognition_options>(), 72);
        assert_eq!(
            offset_of!(nemo_speech_asr_recognition_options, speech_contexts),
            40
        );
    }
}
