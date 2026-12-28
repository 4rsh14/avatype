#ifndef AVATYPE_FFI_H
#define AVATYPE_FFI_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct AvaTypeEngine AvaTypeEngine;

int32_t avatype_ensure_model(const char *dir,
                             void (*progress)(uint64_t, uint64_t, void *),
                             void *ctx);
int32_t avatype_ensure_model_pack(const char *dir, const char *pack_id,
                                  void (*progress)(uint64_t, uint64_t, void *),
                                  void *ctx);
int32_t avatype_model_installed(const char *dir);
int32_t avatype_model_installed_pack(const char *dir, const char *pack_id);
AvaTypeEngine *avatype_engine_create(const char *dir, int32_t threads);
AvaTypeEngine *avatype_engine_create_pack(const char *dir, const char *pack_id,
                                          int32_t threads);
void avatype_engine_free(AvaTypeEngine *engine);
char *avatype_detect_language(AvaTypeEngine *engine, const float *audio, size_t len);
char *avatype_transcribe(AvaTypeEngine *engine, const float *audio, size_t len,
                         const char *lang);
void avatype_string_free(char *s);

/*
 * Last-error reporting for the most recent failed call on this
 * thread. Codes: 0 ok, 1 invalid argument, 2 model missing,
 * 3 model corrupt/integrity, 4 download failure,
 * 5 unsupported language, 6 engine init failure, 7 invalid audio,
 * 8 transcription failure, 9 cancelled,
 * 10 language detection failed, 11 unknown pack, 12 internal.
 * The message is heap-allocated; free it with avatype_string_free.
 */
int32_t avatype_last_error_code(void);
char *avatype_last_error_message(void);

#ifdef __cplusplus
}
#endif

#endif
