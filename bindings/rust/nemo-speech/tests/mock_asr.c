// SPDX-License-Identifier: Apache-2.0
// Test-only C ABI implementation for Rust ownership and streaming checks.
#include "nemo_speech/asr.h"
#include <stdlib.h>
#include <string.h>

struct nemo_speech_asr_recognizer { int marker; };
struct nemo_speech_asr_stream { int finished; int emitted; int rate; int interim_words; int interim_emitted; };
struct nemo_speech_asr_result { int final; };
static const char* error = "mock error";

nemo_speech_asr_recognition_options nemo_speech_asr_recognition_options_default(void) {
    nemo_speech_asr_recognition_options o = {0};
    o.size = sizeof(o);
    return o;
}
nemo_speech_asr_status nemo_speech_asr_create(const nemo_speech_asr_recognizer_config* cfg, nemo_speech_asr_recognizer** out) {
    if (!cfg || cfg->size != sizeof(*cfg) || !cfg->model || !cfg->model->path || !out) return NEMO_SPEECH_ASR_ERROR_INVALID_ARGUMENT;
    if (cfg->salm) {
        const nemo_speech_asr_salm_config* s = cfg->salm;
        if (s->size != sizeof(*s) || !s->encoder_path || strcmp(s->encoder_path, "encoder.gguf") ||
            s->max_sequences != 1 || s->n_cpu_moe != 32 || s->mtp_draft != 0 || s->batched != 0 ||
            s->n_ctx_per_sequence != 32768 || s->max_context != 32768 || s->n_batch != 512 ||
            s->encoder_max_batch != 1 || s->encoder_ahead_seconds != 600)
            return NEMO_SPEECH_ASR_ERROR_INVALID_ARGUMENT;
    }
    *out = calloc(1, sizeof(**out));
    if (*out) (*out)->marker = cfg->salm != NULL;
    return *out ? NEMO_SPEECH_ASR_OK : NEMO_SPEECH_ASR_ERROR_OUT_OF_MEMORY;
}
void nemo_speech_asr_destroy(nemo_speech_asr_recognizer* r) { free(r); }
nemo_speech_asr_status nemo_speech_asr_recognize_f32(nemo_speech_asr_recognizer* r, const nemo_speech_asr_recognition_options* o, const float* samples, size_t n, int32_t rate, nemo_speech_asr_result** out) {
    (void)samples; (void)n; (void)rate;
    if (r && r->marker && (!o || !o->instructions || strcmp(o->instructions, "Transcribe the nearest speaker.") || o->speech_context_count))
        return NEMO_SPEECH_ASR_ERROR_INVALID_ARGUMENT;
    if (!r || !o || o->size != sizeof(*o) || !out) return NEMO_SPEECH_ASR_ERROR_INVALID_ARGUMENT;
    if (o->speech_context_count && (!o->speech_contexts || !o->speech_contexts[0].phrases ||
        strcmp(o->speech_contexts[0].phrases[0], "hello") != 0)) return NEMO_SPEECH_ASR_ERROR_INVALID_ARGUMENT;
    if (o->language_code && strcmp(o->language_code, "error") == 0) return NEMO_SPEECH_ASR_ERROR_RUNTIME;
    *out = calloc(1, sizeof(**out));
    if (*out) (*out)->final = 1;
    return *out ? NEMO_SPEECH_ASR_OK : NEMO_SPEECH_ASR_ERROR_OUT_OF_MEMORY;
}
nemo_speech_asr_status nemo_speech_asr_streaming_recognize(nemo_speech_asr_recognizer* r, const nemo_speech_asr_recognition_options* o, nemo_speech_asr_stream** out) {
    if (!r || !o || o->size != sizeof(*o) || !out) return NEMO_SPEECH_ASR_ERROR_INVALID_ARGUMENT;
    *out = calloc(1, sizeof(**out));
    if (*out) (*out)->interim_words = o->interim_results && o->enable_word_time_offsets && o->interim_words;
    return *out ? NEMO_SPEECH_ASR_OK : NEMO_SPEECH_ASR_ERROR_OUT_OF_MEMORY;
}
nemo_speech_asr_status nemo_speech_asr_stream_push_f32(nemo_speech_asr_stream* s, const float* samples, size_t n, int32_t rate) {
    if (!s || (!samples && n) || s->finished || (s->rate && s->rate != rate)) return NEMO_SPEECH_ASR_ERROR_INVALID_ARGUMENT;
    s->rate = rate;
    return NEMO_SPEECH_ASR_OK;
}
nemo_speech_asr_status nemo_speech_asr_stream_force_endpoint(nemo_speech_asr_stream* s) { return s ? NEMO_SPEECH_ASR_OK : NEMO_SPEECH_ASR_ERROR_INVALID_ARGUMENT; }
nemo_speech_asr_status nemo_speech_asr_stream_finish(nemo_speech_asr_stream* s) { if (!s) return NEMO_SPEECH_ASR_ERROR_INVALID_ARGUMENT; s->finished = 1; return NEMO_SPEECH_ASR_OK; }
nemo_speech_asr_status nemo_speech_asr_stream_next(nemo_speech_asr_stream* s, nemo_speech_asr_result** out) {
    if (!s || !out) return NEMO_SPEECH_ASR_ERROR_INVALID_ARGUMENT;
    *out = NULL;
    if (!s->finished && s->rate && s->interim_words && !s->interim_emitted) {
        *out = calloc(1, sizeof(**out));
        if (!*out) return NEMO_SPEECH_ASR_ERROR_OUT_OF_MEMORY;
        s->interim_emitted = 1;
    }
    if (s->finished && !s->emitted) { *out = calloc(1, sizeof(**out)); if (!*out) return NEMO_SPEECH_ASR_ERROR_OUT_OF_MEMORY; (*out)->final = 1; s->emitted = 1; }
    return NEMO_SPEECH_ASR_OK;
}
void nemo_speech_asr_stream_close(nemo_speech_asr_stream* s) { free(s); }
bool nemo_speech_asr_result_is_final(const nemo_speech_asr_result* r) { return r->final != 0; }
float nemo_speech_asr_result_audio_processed(const nemo_speech_asr_result* r) { (void)r; return 0.5f; }
int32_t nemo_speech_asr_result_channel_tag(const nemo_speech_asr_result* r) { (void)r; return 1; }
size_t nemo_speech_asr_result_alternative_count(const nemo_speech_asr_result* r) { (void)r; return 1; }
const char* nemo_speech_asr_result_transcript(const nemo_speech_asr_result* r, size_t a) { (void)r; (void)a; return "hello world"; }
float nemo_speech_asr_result_confidence(const nemo_speech_asr_result* r, size_t a) { (void)r; (void)a; return 0.9f; }
size_t nemo_speech_asr_result_word_count(const nemo_speech_asr_result* r, size_t a) { (void)r; (void)a; return 1; }
const char* nemo_speech_asr_result_word_text(const nemo_speech_asr_result* r, size_t a, size_t i) { (void)r; (void)a; (void)i; return "hello"; }
int32_t nemo_speech_asr_result_word_start_time(const nemo_speech_asr_result* r, size_t a, size_t i) { (void)r; (void)a; (void)i; return 10; }
int32_t nemo_speech_asr_result_word_end_time(const nemo_speech_asr_result* r, size_t a, size_t i) { (void)r; (void)a; (void)i; return 120; }
float nemo_speech_asr_result_word_confidence(const nemo_speech_asr_result* r, size_t a, size_t i) { (void)r; (void)a; (void)i; return 0.8f; }
int32_t nemo_speech_asr_result_word_speaker_tag(const nemo_speech_asr_result* r, size_t a, size_t i) { (void)r; (void)a; (void)i; return 2; }
size_t nemo_speech_asr_result_language_count(const nemo_speech_asr_result* r, size_t a) { (void)r; (void)a; return 1; }
const char* nemo_speech_asr_result_language_code(const nemo_speech_asr_result* r, size_t a, size_t i) { (void)r; (void)a; (void)i; return "en-US"; }
void nemo_speech_asr_result_destroy(nemo_speech_asr_result* r) { free(r); }
const char* nemo_speech_asr_last_error(void) { return error; }
const char* nemo_speech_asr_version(void) { return "0.1.0-mock"; }

bool nemo_speech_asr_native_nvfp4(int32_t gpu) { (void)gpu; return false; }
