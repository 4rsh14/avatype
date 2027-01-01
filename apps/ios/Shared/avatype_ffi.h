#ifndef AVATYPE_FFI_H
#define AVATYPE_FFI_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct AvaTypeEngine AvaTypeEngine;
typedef struct AvaTypeStream AvaTypeStream;
typedef struct AvaTypeCancelToken AvaTypeCancelToken;

int32_t avatype_ensure_model(const char *dir,
                             void (*progress)(uint64_t, uint64_t, void *),
                             void *ctx);
int32_t avatype_ensure_model_pack(const char *dir, const char *pack_id,
                                  void (*progress)(uint64_t, uint64_t, void *),
                                  void *ctx);
/*
 * Cancellable download: create a token, pass it to
 * avatype_ensure_model_pack_cancellable, request cancellation from
 * any thread (cooperative; .part files stay for resume, the call
 * fails with code 9), free the token after the call returns.
 */
AvaTypeCancelToken *avatype_cancel_token_create(void);
void avatype_cancel_token_request(AvaTypeCancelToken *token);
void avatype_cancel_token_free(AvaTypeCancelToken *token);
int32_t avatype_ensure_model_pack_cancellable(
    const char *dir, const char *pack_id,
    void (*progress)(uint64_t, uint64_t, void *), void *ctx,
    AvaTypeCancelToken *token);
int32_t avatype_model_installed(const char *dir);
int32_t avatype_model_installed_pack(const char *dir, const char *pack_id);
AvaTypeEngine *avatype_engine_create(const char *dir, int32_t threads);
AvaTypeEngine *avatype_engine_create_pack(const char *dir, const char *pack_id,
                                          int32_t threads);
void avatype_engine_free(AvaTypeEngine *engine);
char *avatype_detect_language(AvaTypeEngine *engine, const float *audio, size_t len);
char *avatype_transcribe(AvaTypeEngine *engine, const float *audio, size_t len,
                         const char *lang);
/*
 * Long-dictation final pass: transcribe segment_count (1..256)
 * independent segments concurrently on the shared engine.
 * audio holds all segments concatenated (16 kHz mono float,
 * total_len samples); segment_lens must sum to total_len, each
 * segment at most AVATYPE_SEGMENT_MAX_SAMPLES (30 min), the total
 * at most AVATYPE_SEGMENTS_MAX_TOTAL_SAMPLES (2 h). Empty segments
 * yield empty strings. workers is clamped to 1..segment_count.
 * lang is one explicit language for all segments: "auto"/empty/
 * NULL resolves only on a single-language pack (code 10 on a
 * multilingual pack; detect first). Returns a JSON array of
 * normalized transcript strings in segment order, freed with
 * avatype_string_free; an empty string on failure with the last
 * error set (1 bounds, 5 language, 7 audio, 8 transcription,
 * 10 detection required).
 */
#define AVATYPE_MAX_SEGMENTS 256
#define AVATYPE_SEGMENT_MAX_SAMPLES 28800000
#define AVATYPE_SEGMENTS_MAX_TOTAL_SAMPLES 115200000
char *avatype_transcribe_segments(AvaTypeEngine *engine, const float *audio,
                                  size_t total_len,
                                  const int64_t *segment_lens,
                                  size_t segment_count, const char *lang,
                                  int32_t workers);
void avatype_string_free(char *s);

/*
 * Streaming session: one language per stream, fixed at create time
 * and validated against the loaded pack ("auto"/empty/NULL resolves
 * only on a single-language pack; on a multilingual pack detect
 * first and pass the explicit language, else creation fails with
 * code 10). Feed 16 kHz mono float chunks; each feed is processed
 * synchronously and bounded (chunk at most
 * AVATYPE_STREAM_MAX_CHUNK_SAMPLES, stream at most
 * AVATYPE_STREAM_MAX_TOTAL_SAMPLES; a rejected chunk is not
 * processed at all). Poll returns the full current hypothesis text
 * when it changed since the last poll, or NULL when no new partial
 * is ready (error code 0; poll never blocks behind an in-progress
 * feed). Finish flushes and returns the final text (NULL on
 * failure) and does not free the handle. Cancel discards the stream
 * and is idempotent. Feed/cancel return 0 or the typed error code
 * directly. Returned strings are freed with avatype_string_free.
 * Feed/poll/finish/cancel may be called from different threads
 * (serialized internally); avatype_stream_free must not race other
 * calls on the same stream. A stream keeps the engine's models
 * alive, so the engine may be freed before its streams.
 */
#define AVATYPE_STREAM_MAX_CHUNK_SAMPLES 480000
#define AVATYPE_STREAM_MAX_TOTAL_SAMPLES 28800000
AvaTypeStream *avatype_stream_create(AvaTypeEngine *engine, const char *lang);
int32_t avatype_stream_feed(AvaTypeStream *stream, const float *pcm, size_t len);
char *avatype_stream_poll_partial(AvaTypeStream *stream);
char *avatype_stream_finish(AvaTypeStream *stream);
int32_t avatype_stream_cancel(AvaTypeStream *stream);
void avatype_stream_free(AvaTypeStream *stream);

/*
 * Last-error reporting for the most recent failed call on this
 * thread. Codes: 0 ok, 1 invalid argument, 2 model missing,
 * 3 model corrupt/integrity, 4 download failure,
 * 5 unsupported language, 6 engine init failure, 7 invalid audio,
 * 8 transcription failure, 9 cancelled,
 * 10 language detection failed, 11 unknown pack, 12 internal.
 * The message is heap-allocated; free it with avatype_string_free.
 */
/*
 * Offline speech translation: TinyTranslate primary direct
 * any-to-any among 82 languages (incl. all 73 speech languages),
 * Bergamot fa<->en light/fast fallback (0.6.0). Packs install
 * under <dir>/translation/ after explicit user consent; status
 * is a JSON string (Bergamot pairs + tinytranslate object).
 * Engine is "auto", "tinytranslate" or "bergamot"; beam 1..4.
 * Translate returns NULL on failure (including
 * model-not-downloaded, code 2) so the shell commits the original
 * finalized text instead. Returned strings are freed with
 * avatype_string_free.
 */
char *avatype_translation_status(const char *dir);
int32_t avatype_translation_ensure(const char *dir, const char *source,
                                   const char *target,
                                   void (*progress)(uint64_t, uint64_t, void *),
                                   void *ctx);
int32_t avatype_translation_ensure_engine(
    const char *dir, const char *engine, const char *source,
    const char *target, void (*progress)(uint64_t, uint64_t, void *),
    void *ctx);
int64_t avatype_translation_delete(const char *dir, const char *source,
                                   const char *target);
int64_t avatype_translation_delete_engine(const char *dir,
                                          const char *engine,
                                          const char *source,
                                          const char *target);
int64_t avatype_translation_delete_language(const char *dir,
                                            const char *language);
char *avatype_translate_text(const char *dir, const char *text,
                             const char *source, const char *target);
char *avatype_translate_text_engine(const char *dir, const char *text,
                                    const char *source,
                                    const char *target,
                                    const char *engine, uint8_t beam);

int32_t avatype_last_error_code(void);
char *avatype_last_error_message(void);

#ifdef __cplusplus
}
#endif

#endif
