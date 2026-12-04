// SPDX-License-Identifier: Apache-2.0
//! Safe ASR bindings for NeMo-Speech.cpp.
//! Audio is mono `f32`; pass its actual sample rate, or `0` for the model rate.

use nemo_speech_sys as sys;
use std::{
    ffi::{CStr, CString},
    fmt,
    marker::PhantomData,
    path::{Path, PathBuf},
    ptr,
    rc::Rc,
};

#[derive(Debug, Clone)]
pub struct Error {
    pub status: i32,
    pub message: String,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ASR error {}: {}", self.status, self.message)
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;

fn invalid(message: impl Into<String>) -> Error {
    Error {
        status: sys::NEMO_SPEECH_ASR_ERROR_INVALID_ARGUMENT,
        message: message.into(),
    }
}
fn cstring(value: &str) -> Result<CString> {
    CString::new(value).map_err(|_| invalid("string contains an interior NUL byte"))
}
fn path_string(path: &Path) -> Result<CString> {
    cstring(path.to_str().ok_or_else(|| invalid("path is not UTF-8"))?)
}
fn optional_path(path: &Option<PathBuf>) -> Result<Option<CString>> {
    path.as_deref().map(path_string).transpose()
}
fn optional_string(value: &Option<String>) -> Result<Option<CString>> {
    value.as_deref().map(cstring).transpose()
}
fn ptr_or_null(value: &Option<CString>) -> *const std::ffi::c_char {
    value.as_ref().map_or(ptr::null(), |s| s.as_ptr())
}
unsafe fn owned_string(value: *const std::ffi::c_char) -> String {
    if value.is_null() {
        String::new()
    } else {
        CStr::from_ptr(value).to_string_lossy().into_owned()
    }
}
fn check(status: i32) -> Result<()> {
    if status == sys::NEMO_SPEECH_ASR_OK {
        return Ok(());
    }
    // Copy immediately: the C error buffer is thread-local and short-lived.
    let message = unsafe { owned_string(sys::nemo_speech_asr_last_error()) };
    Err(Error { status, message })
}

#[derive(Debug, Clone)]
pub struct StreamingConfig {
    pub chunk_size: f32,
    pub ctc_left_padding: f32,
    pub ctc_right_padding: f32,
    pub rnnt_right_context: i32,
}
#[derive(Debug, Clone)]
pub enum DecoderKind {
    Greedy,
    Flashlight,
}

#[derive(Debug, Clone)]
pub struct DecoderConfig {
    pub kind: DecoderKind,
    pub flashlight_lm: Option<PathBuf>,
    pub flashlight_lexicon: Option<PathBuf>,
    pub flashlight_tokenizer: Option<PathBuf>,
    pub beam_size: i32,
    pub beam_size_token: i32,
    pub beam_threshold: f64,
    pub lm_weight: f64,
    pub word_insertion_score: f64,
    pub max_boost: f64,
}
impl Default for DecoderConfig {
    fn default() -> Self {
        Self {
            kind: DecoderKind::Greedy,
            flashlight_lm: None,
            flashlight_lexicon: None,
            flashlight_tokenizer: None,
            beam_size: 0,
            beam_size_token: 0,
            beam_threshold: 0.0,
            lm_weight: 0.0,
            word_insertion_score: 0.0,
            max_boost: 0.0,
        }
    }
}
#[derive(Debug, Clone)]
pub struct VadConfig {
    pub model_path: PathBuf,
    pub enable_masking: bool,
    pub onset: f32,
    pub offset: f32,
}
#[derive(Debug, Clone)]
pub struct EndpointingConfig {
    pub enable: bool,
    pub vad_based: bool,
    pub stop_history_eou_ms: i32,
}
#[derive(Debug, Clone, Default)]
pub struct PostprocConfig {
    pub profanity_list_path: Option<PathBuf>,
    pub itn_model_dir: Option<PathBuf>,
    pub pnc_model_path: Option<PathBuf>,
}
#[derive(Debug, Clone)]
pub struct DiarConfig {
    pub model_path: PathBuf,
    pub chunk_frames: i32,
    pub right_context_frames: i32,
    pub left_context_frames: i32,
    pub fifo_frames: i32,
    pub spkcache_frames: i32,
    pub update_period_frames: i32,
}
#[derive(Debug, Clone)]
pub struct BatchingConfig {
    pub enable: bool,
    pub max_batch_size: i32,
    pub max_queue_delay_us: i32,
    pub max_queue_depth: i32,
    pub ingress_cohort_delay_us: i32,
    pub state_arena_slots: i32,
}
/// Speech-LLM startup configuration. Defaults match the native library.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct SalmConfig {
    pub encoder_path: Option<PathBuf>,
    pub max_sequences: i32,
    pub mtp_draft: i32,
    pub n_cpu_moe: i32,
    pub batched: bool,
    pub n_ctx_per_sequence: i32,
    pub max_context: i32,
    pub n_batch: i32,
    pub encoder_max_batch: i32,
    pub encoder_ahead_seconds: i32,
}
impl Default for SalmConfig {
    fn default() -> Self {
        Self {
            encoder_path: None,
            max_sequences: 16,
            mtp_draft: 7,
            n_cpu_moe: 0,
            batched: true,
            n_ctx_per_sequence: 8192,
            max_context: 73728,
            n_batch: 2048,
            encoder_max_batch: 16,
            encoder_ahead_seconds: 20000,
        }
    }
}
#[derive(Debug, Clone)]
pub struct RecognizerConfig {
    pub model_path: PathBuf,
    pub model_name: Option<String>,
    pub salm: Option<SalmConfig>,
    pub gpu: i32,
    pub streaming: Option<StreamingConfig>,
    pub decoder: Option<DecoderConfig>,
    pub vad: Option<VadConfig>,
    pub endpointing: Option<EndpointingConfig>,
    pub postproc: Option<PostprocConfig>,
    pub diar: Option<DiarConfig>,
    pub batching: Option<BatchingConfig>,
}
impl RecognizerConfig {
    pub fn new(model_path: impl Into<PathBuf>) -> Self {
        Self {
            model_path: model_path.into(),
            model_name: None,
            salm: None,
            gpu: -1,
            streaming: None,
            decoder: None,
            vad: None,
            endpointing: None,
            postproc: None,
            diar: None,
            batching: None,
        }
    }
}

pub struct Recognizer {
    raw: *mut sys::nemo_speech_asr_recognizer,
}
impl Recognizer {
    pub fn new(config: &RecognizerConfig) -> Result<Self> {
        let model_path = path_string(&config.model_path)?;
        let model_name = optional_string(&config.model_name)?;
        let backend = sys::nemo_speech_asr_backend_config {
            size: std::mem::size_of::<sys::nemo_speech_asr_backend_config>(),
            gpu: config.gpu,
        };
        let model = sys::nemo_speech_asr_model_config {
            size: std::mem::size_of::<sys::nemo_speech_asr_model_config>(),
            path: model_path.as_ptr(),
            name: ptr_or_null(&model_name),
        };
        let streaming = config
            .streaming
            .as_ref()
            .map(|v| sys::nemo_speech_asr_streaming_config {
                size: std::mem::size_of::<sys::nemo_speech_asr_streaming_config>(),
                chunk_size: v.chunk_size,
                ctc_left_padding: v.ctc_left_padding,
                ctc_right_padding: v.ctc_right_padding,
                rnnt_right_context: v.rnnt_right_context,
            });
        let lm = config
            .decoder
            .as_ref()
            .map(|v| optional_path(&v.flashlight_lm))
            .transpose()?
            .flatten();
        let lexicon = config
            .decoder
            .as_ref()
            .map(|v| optional_path(&v.flashlight_lexicon))
            .transpose()?
            .flatten();
        let tokenizer = config
            .decoder
            .as_ref()
            .map(|v| optional_path(&v.flashlight_tokenizer))
            .transpose()?
            .flatten();
        let decoder = config
            .decoder
            .as_ref()
            .map(|v| sys::nemo_speech_asr_decoder_config {
                size: std::mem::size_of::<sys::nemo_speech_asr_decoder_config>(),
                kind: match v.kind {
                    DecoderKind::Flashlight => sys::NEMO_SPEECH_ASR_DECODER_FLASHLIGHT,
                    DecoderKind::Greedy => sys::NEMO_SPEECH_ASR_DECODER_GREEDY,
                },
                flashlight_lm: ptr_or_null(&lm),
                flashlight_lexicon: ptr_or_null(&lexicon),
                flashlight_tokenizer: ptr_or_null(&tokenizer),
                beam_size: v.beam_size,
                beam_size_token: v.beam_size_token,
                beam_threshold: v.beam_threshold,
                lm_weight: v.lm_weight,
                word_insertion_score: v.word_insertion_score,
                max_boost: v.max_boost,
            });
        let vad_path = config
            .vad
            .as_ref()
            .map(|v| path_string(&v.model_path))
            .transpose()?;
        let vad = config
            .vad
            .as_ref()
            .map(|v| sys::nemo_speech_asr_vad_config {
                size: std::mem::size_of::<sys::nemo_speech_asr_vad_config>(),
                model_path: ptr_or_null(&vad_path),
                enable_masking: v.enable_masking,
                onset: v.onset,
                offset: v.offset,
            });
        let endpointing =
            config
                .endpointing
                .as_ref()
                .map(|v| sys::nemo_speech_asr_endpointing_config {
                    size: std::mem::size_of::<sys::nemo_speech_asr_endpointing_config>(),
                    enable: v.enable,
                    vad_based: v.vad_based,
                    stop_history_eou_ms: v.stop_history_eou_ms,
                });
        let profanity = config
            .postproc
            .as_ref()
            .map(|v| optional_path(&v.profanity_list_path))
            .transpose()?
            .flatten();
        let itn = config
            .postproc
            .as_ref()
            .map(|v| optional_path(&v.itn_model_dir))
            .transpose()?
            .flatten();
        let pnc = config
            .postproc
            .as_ref()
            .map(|v| optional_path(&v.pnc_model_path))
            .transpose()?
            .flatten();
        let postproc = config
            .postproc
            .as_ref()
            .map(|_| sys::nemo_speech_asr_postproc_config {
                size: std::mem::size_of::<sys::nemo_speech_asr_postproc_config>(),
                profanity_list_path: ptr_or_null(&profanity),
                itn_model_dir: ptr_or_null(&itn),
                pnc_model_path: ptr_or_null(&pnc),
            });
        let diar_path = config
            .diar
            .as_ref()
            .map(|v| path_string(&v.model_path))
            .transpose()?;
        let diar = config
            .diar
            .as_ref()
            .map(|v| sys::nemo_speech_asr_diar_config {
                size: std::mem::size_of::<sys::nemo_speech_asr_diar_config>(),
                model_path: ptr_or_null(&diar_path),
                chunk_frames: v.chunk_frames,
                right_context_frames: v.right_context_frames,
                left_context_frames: v.left_context_frames,
                fifo_frames: v.fifo_frames,
                spkcache_frames: v.spkcache_frames,
                update_period_frames: v.update_period_frames,
            });
        let batching = config
            .batching
            .as_ref()
            .map(|v| sys::nemo_speech_asr_batching_config {
                size: std::mem::size_of::<sys::nemo_speech_asr_batching_config>(),
                enable: v.enable,
                max_batch_size: v.max_batch_size,
                max_queue_delay_us: v.max_queue_delay_us,
                max_queue_depth: v.max_queue_depth,
                ingress_cohort_delay_us: v.ingress_cohort_delay_us,
                state_arena_slots: v.state_arena_slots,
            });
        let encoder_path = config
            .salm
            .as_ref()
            .map(|v| optional_path(&v.encoder_path))
            .transpose()?
            .flatten();
        let salm = config
            .salm
            .as_ref()
            .map(|v| sys::nemo_speech_asr_salm_config {
                size: std::mem::size_of::<sys::nemo_speech_asr_salm_config>(),
                encoder_path: ptr_or_null(&encoder_path),
                max_sequences: v.max_sequences,
                mtp_draft: v.mtp_draft,
                n_cpu_moe: v.n_cpu_moe,
                batched: i32::from(v.batched),
                n_ctx_per_sequence: v.n_ctx_per_sequence,
                max_context: v.max_context,
                n_batch: v.n_batch,
                encoder_max_batch: v.encoder_max_batch,
                encoder_ahead_seconds: v.encoder_ahead_seconds,
            });
        let native = sys::nemo_speech_asr_recognizer_config {
            size: std::mem::size_of::<sys::nemo_speech_asr_recognizer_config>(),
            backend: &backend,
            model: &model,
            streaming: streaming.as_ref().map_or(ptr::null(), |v| v),
            decoder: decoder.as_ref().map_or(ptr::null(), |v| v),
            vad: vad.as_ref().map_or(ptr::null(), |v| v),
            endpointing: endpointing.as_ref().map_or(ptr::null(), |v| v),
            postproc: postproc.as_ref().map_or(ptr::null(), |v| v),
            diar: diar.as_ref().map_or(ptr::null(), |v| v),
            batching: batching.as_ref().map_or(ptr::null(), |v| v),
            salm: salm.as_ref().map_or(ptr::null(), |v| v),
        };
        let mut raw = ptr::null_mut();
        check(unsafe { sys::nemo_speech_asr_create(&native, &mut raw) })?;
        if raw.is_null() {
            return Err(invalid("native create returned a null recognizer"));
        }
        Ok(Self { raw })
    }
    pub fn recognize(
        &self,
        samples: &[f32],
        sample_rate: i32,
        options: &RecognitionOptions,
    ) -> Result<RecognitionResult> {
        validate_rate(sample_rate)?;
        with_options(options, |native| {
            let mut raw = ptr::null_mut();
            check(unsafe {
                sys::nemo_speech_asr_recognize_f32(
                    self.raw,
                    native,
                    samples.as_ptr(),
                    samples.len(),
                    sample_rate,
                    &mut raw,
                )
            })?;
            collect_result(raw)
        })
    }
    pub fn stream(&self, options: &RecognitionOptions) -> Result<Stream<'_>> {
        with_options(options, |native| {
            let mut raw = ptr::null_mut();
            check(unsafe { sys::nemo_speech_asr_streaming_recognize(self.raw, native, &mut raw) })?;
            if raw.is_null() {
                return Err(invalid("native streaming create returned a null stream"));
            }
            Ok(Stream {
                raw,
                finished: false,
                sample_rate: None,
                _owner: PhantomData,
                _not_send: PhantomData,
            })
        })
    }
}
impl Drop for Recognizer {
    fn drop(&mut self) {
        unsafe { sys::nemo_speech_asr_destroy(self.raw) }
    }
}

// The C ABI explicitly permits independent recognition calls on a recognizer
// from multiple threads. Streams retain a borrow, so Drop cannot race them.
unsafe impl Send for Recognizer {}
unsafe impl Sync for Recognizer {}

#[derive(Debug, Clone)]
pub struct SpeechContext {
    pub phrases: Vec<String>,
    pub boost: f32,
}
#[derive(Debug, Clone)]
pub struct RecognitionOptions {
    pub request_id: Option<String>,
    pub language_code: Option<String>,
    pub interim_results: bool,
    pub enable_word_time_offsets: bool,
    pub enable_automatic_punctuation: bool,
    pub verbatim_transcripts: bool,
    pub profanity_filter: bool,
    pub stop_history_eou_ms: i32,
    pub speech_contexts: Vec<SpeechContext>,
    pub max_alternatives: i32,
    pub enable_speaker_diarization: bool,
    pub max_speaker_count: i32,
    /// Include provisional words in interim streaming results.
    /// Requires `interim_results` and `enable_word_time_offsets` (or speaker
    /// diarization). Words and timings may change until the final result.
    pub interim_words: bool,
    pub instructions: Option<String>,
}
impl Default for RecognitionOptions {
    fn default() -> Self {
        let v = unsafe { sys::nemo_speech_asr_recognition_options_default() };
        Self {
            request_id: None,
            language_code: None,
            interim_results: v.interim_results,
            enable_word_time_offsets: v.enable_word_time_offsets,
            enable_automatic_punctuation: v.enable_automatic_punctuation,
            verbatim_transcripts: v.verbatim_transcripts,
            profanity_filter: v.profanity_filter,
            stop_history_eou_ms: v.stop_history_eou_ms,
            speech_contexts: Vec::new(),
            max_alternatives: v.max_alternatives,
            enable_speaker_diarization: v.enable_speaker_diarization,
            max_speaker_count: v.max_speaker_count,
            interim_words: v.interim_words,
            instructions: None,
        }
    }
}
fn with_options<T>(
    options: &RecognitionOptions,
    f: impl FnOnce(&sys::nemo_speech_asr_recognition_options) -> Result<T>,
) -> Result<T> {
    let request_id = optional_string(&options.request_id)?;
    let language_code = optional_string(&options.language_code)?;
    let instructions = optional_string(&options.instructions)?;
    let phrases = options
        .speech_contexts
        .iter()
        .map(|ctx| {
            ctx.phrases
                .iter()
                .map(|p| cstring(p))
                .collect::<Result<Vec<_>>>()
        })
        .collect::<Result<Vec<_>>>()?;
    let phrase_ptrs = phrases
        .iter()
        .map(|v| v.iter().map(|s| s.as_ptr()).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let contexts = options
        .speech_contexts
        .iter()
        .zip(&phrase_ptrs)
        .map(|(ctx, ps)| sys::nemo_speech_asr_speech_context {
            size: std::mem::size_of::<sys::nemo_speech_asr_speech_context>(),
            phrases: ps.as_ptr(),
            phrase_count: ps.len(),
            boost: ctx.boost,
        })
        .collect::<Vec<_>>();
    let native = sys::nemo_speech_asr_recognition_options {
        size: std::mem::size_of::<sys::nemo_speech_asr_recognition_options>(),
        request_id: ptr_or_null(&request_id),
        language_code: ptr_or_null(&language_code),
        interim_results: options.interim_results,
        enable_word_time_offsets: options.enable_word_time_offsets,
        enable_automatic_punctuation: options.enable_automatic_punctuation,
        verbatim_transcripts: options.verbatim_transcripts,
        profanity_filter: options.profanity_filter,
        stop_history_eou_ms: options.stop_history_eou_ms,
        speech_contexts: if contexts.is_empty() {
            ptr::null()
        } else {
            contexts.as_ptr()
        },
        speech_context_count: contexts.len(),
        max_alternatives: options.max_alternatives,
        enable_speaker_diarization: options.enable_speaker_diarization,
        max_speaker_count: options.max_speaker_count,
        interim_words: options.interim_words,
        instructions: ptr_or_null(&instructions),
    };
    f(&native)
}
fn validate_rate(rate: i32) -> Result<()> {
    if rate == 0 || (8000..=96000).contains(&rate) {
        Ok(())
    } else {
        Err(invalid(
            "sample rate must be 0 or between 8000 and 96000 Hz",
        ))
    }
}

pub struct Stream<'a> {
    raw: *mut sys::nemo_speech_asr_stream,
    finished: bool,
    sample_rate: Option<i32>,
    _owner: PhantomData<&'a Recognizer>,
    _not_send: PhantomData<Rc<()>>,
}
impl Stream<'_> {
    pub fn push(&mut self, samples: &[f32], sample_rate: i32) -> Result<()> {
        if self.finished {
            return Err(invalid("stream is finished"));
        }
        validate_rate(sample_rate)?;
        if self.sample_rate.is_some_and(|rate| rate != sample_rate) {
            return Err(invalid("sample rate cannot change within a stream"));
        }
        check(unsafe {
            sys::nemo_speech_asr_stream_push_f32(
                self.raw,
                samples.as_ptr(),
                samples.len(),
                sample_rate,
            )
        })?;
        self.sample_rate = Some(sample_rate);
        Ok(())
    }
    pub fn force_endpoint(&mut self) -> Result<()> {
        if self.finished {
            return Err(invalid("stream is finished"));
        }
        check(unsafe { sys::nemo_speech_asr_stream_force_endpoint(self.raw) })
    }
    pub fn finish(&mut self) -> Result<()> {
        if !self.finished {
            check(unsafe { sys::nemo_speech_asr_stream_finish(self.raw) })?;
            self.finished = true;
        }
        Ok(())
    }
    pub fn poll(&mut self) -> Result<Option<RecognitionResult>> {
        let mut raw = ptr::null_mut();
        check(unsafe { sys::nemo_speech_asr_stream_next(self.raw, &mut raw) })?;
        if raw.is_null() {
            Ok(None)
        } else {
            collect_result(raw).map(Some)
        }
    }
}
impl Drop for Stream<'_> {
    fn drop(&mut self) {
        unsafe { sys::nemo_speech_asr_stream_close(self.raw) }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    pub text: String,
    pub start_time_ms: i32,
    pub end_time_ms: i32,
    pub confidence: f32,
    pub speaker_tag: i32,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Alternative {
    pub transcript: String,
    pub confidence: f32,
    pub words: Vec<Word>,
    pub language_codes: Vec<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct RecognitionResult {
    pub is_final: bool,
    pub audio_processed: f32,
    pub channel_tag: i32,
    pub alternatives: Vec<Alternative>,
}
impl RecognitionResult {
    pub fn text(&self) -> Option<&str> {
        self.alternatives.first().map(|a| a.transcript.as_str())
    }
}
struct ResultHandle(*mut sys::nemo_speech_asr_result);
impl Drop for ResultHandle {
    fn drop(&mut self) {
        unsafe { sys::nemo_speech_asr_result_destroy(self.0) }
    }
}
fn collect_result(raw: *mut sys::nemo_speech_asr_result) -> Result<RecognitionResult> {
    if raw.is_null() {
        return Err(invalid("native recognition returned a null result"));
    }
    let handle = ResultHandle(raw);
    unsafe {
        let mut alternatives = Vec::new();
        for alt in 0..sys::nemo_speech_asr_result_alternative_count(handle.0) {
            let mut words = Vec::new();
            for i in 0..sys::nemo_speech_asr_result_word_count(handle.0, alt) {
                words.push(Word {
                    text: owned_string(sys::nemo_speech_asr_result_word_text(handle.0, alt, i)),
                    start_time_ms: sys::nemo_speech_asr_result_word_start_time(handle.0, alt, i),
                    end_time_ms: sys::nemo_speech_asr_result_word_end_time(handle.0, alt, i),
                    confidence: sys::nemo_speech_asr_result_word_confidence(handle.0, alt, i),
                    speaker_tag: sys::nemo_speech_asr_result_word_speaker_tag(handle.0, alt, i),
                });
            }
            let language_codes = (0..sys::nemo_speech_asr_result_language_count(handle.0, alt))
                .map(|i| owned_string(sys::nemo_speech_asr_result_language_code(handle.0, alt, i)))
                .collect();
            alternatives.push(Alternative {
                transcript: owned_string(sys::nemo_speech_asr_result_transcript(handle.0, alt)),
                confidence: sys::nemo_speech_asr_result_confidence(handle.0, alt),
                words,
                language_codes,
            });
        }
        Ok(RecognitionResult {
            is_final: sys::nemo_speech_asr_result_is_final(handle.0),
            audio_processed: sys::nemo_speech_asr_result_audio_processed(handle.0),
            channel_tag: sys::nemo_speech_asr_result_channel_tag(handle.0),
            alternatives,
        })
    }
}

pub fn version() -> String {
    unsafe { owned_string(sys::nemo_speech_asr_version()) }
}

/// Whether this build and CUDA device have native NVFP4 kernels.
pub fn native_nvfp4(gpu: i32) -> bool {
    unsafe { sys::nemo_speech_asr_native_nvfp4(gpu) }
}
