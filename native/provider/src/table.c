/* The tables hd loads for native.Shaper, native.Gpu, native.Media and
 * native.Output. Each slot forwards to a Rust function; the contract hashes
 * come from the header `hd build` writes, so a changed trait fails to
 * compile here. */
#include "nippo.h"

void *shaper_create(void);
void shaper_destroy(void *self);
int32_t shaper_register(void *self, const uint8_t *bytes, size_t bytes_len);
int32_t shaper_outline(void *self, uint32_t font, uint32_t glyph, float size, float *out, size_t out_len);
int32_t shaper_shape(void *self, const uint8_t *family, size_t family_len, float size, float weight,
                     const uint8_t *text, size_t text_len, float *out, size_t out_len);

void *canvas_create(void);
void canvas_destroy(void *self);
int32_t canvas_open(void *self, uint32_t width, uint32_t height, int32_t output);
int32_t canvas_draw(void *self, const float *program, size_t program_len, const uint8_t *head, size_t head_len);
int32_t canvas_repeat(void *self, const uint8_t *head, size_t head_len);
int32_t canvas_flush(void *self);
int32_t canvas_image(void *self, const uint8_t *bytes, size_t bytes_len, float *size, size_t size_len);
int32_t canvas_timings(void *self, double *out, size_t out_len);
int32_t canvas_compile(void *self, const uint8_t *wgsl, size_t wgsl_len, uint8_t *message, size_t message_len);
int32_t canvas_output(void *self, int32_t pipeline, uint32_t bytes, uint32_t groups_x, uint32_t groups_y);

void *media_create(void);
void media_destroy(void *self);
int32_t media_keep(void *self, const uint8_t *bytes, size_t bytes_len);
int32_t media_discard(void *self, int32_t file);
int32_t media_probe(void *self, int32_t file, const uint8_t *args, size_t args_len, uint8_t *out, size_t out_len);
int32_t media_samples(void *self, int32_t file, const uint8_t *args, size_t args_len, float *out, size_t out_len);
int32_t media_start(void *self, int32_t file, const uint8_t *args, size_t args_len, uint32_t size, uint32_t ahead);
int32_t media_next(void *self, int32_t process, int32_t frame);
int32_t media_stop(void *self, int32_t process);
int32_t media_share(void *self, int32_t from, int32_t to);
int32_t media_drop(void *self, int32_t frame);
int32_t media_show(void *self, int32_t frame, int32_t slot, uint32_t width, uint32_t height);
int32_t media_pixels(void *self, int32_t frame, uint8_t *out, size_t out_len);

void *encoder_create(void);
void encoder_destroy(void *self);
int32_t encoder_input(void *self, const uint8_t *bytes, size_t bytes_len);
int32_t encoder_start(void *self, const uint8_t *args, size_t args_len, const uint8_t *path, size_t path_len);
void encoder_finish(void *self, hd_token token);
void encoder_finish_abort(void *self, hd_token token, bool completed);

static const hd_Shaper SHAPER = {
    .abi_version = HD_HOST_ABI_VERSION,
    .contract_hash = HD_CONTRACT_HASH_hd_motion_Shaper,
    .create = shaper_create,
    .destroy = shaper_destroy,
    .shape = shaper_shape,
    .outline = shaper_outline,
    .register_ = shaper_register,
};

static const hd_Gpu GPU = {
    .abi_version = HD_HOST_ABI_VERSION,
    .contract_hash = HD_CONTRACT_HASH_hd_motion_Gpu,
    .create = canvas_create,
    .destroy = canvas_destroy,
    .open = canvas_open,
    .draw = canvas_draw,
    .repeat = canvas_repeat,
    .flush = canvas_flush,
    .image = canvas_image,
    .timings = canvas_timings,
    .compile = canvas_compile,
    .output = canvas_output,
};

static const hd_Media MEDIA = {
    .abi_version = HD_HOST_ABI_VERSION,
    .contract_hash = HD_CONTRACT_HASH_hd_motion_Media,
    .create = media_create,
    .destroy = media_destroy,
    .keep = media_keep,
    .discard = media_discard,
    .probe = media_probe,
    .samples = media_samples,
    .start = media_start,
    .next = media_next,
    .stop = media_stop,
    .share = media_share,
    .drop = media_drop,
    .show = media_show,
    .pixels = media_pixels,
};

static const hd_Output OUTPUT = {
    .abi_version = HD_HOST_ABI_VERSION,
    .contract_hash = HD_CONTRACT_HASH_hd_motion_Output,
    .create = encoder_create,
    .destroy = encoder_destroy,
    .input = encoder_input,
    .start = encoder_start,
    .finish = encoder_finish,
    .finish_abort = encoder_finish_abort,
};

/* A cdylib keeps only Rust's exports, so Rust exports the entry symbols
 * and asks for the tables through these. */
const hd_Shaper *table_shaper(void) { return &SHAPER; }
const hd_Gpu *table_gpu(void) { return &GPU; }
const hd_Media *table_media(void) { return &MEDIA; }
const hd_Output *table_output(void) { return &OUTPUT; }

/* The completions are inline in the header; Rust calls them through these. */
bool complete_i64(hd_token token, int64_t value) { return hd_complete_i64(token, value); }
bool complete_error(hd_token token, int32_t error) { return hd_complete_error(token, error); }
