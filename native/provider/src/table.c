/* The tables hd loads for native.Shaper, native.Canvas and native.Encoder.
 * Each slot forwards to a Rust function; the contract hashes come from the
 * header `hd build` writes, so a changed trait fails to compile here. */
#include "motion.h"

void *shaper_create(void);
void shaper_destroy(void *self);
int32_t shaper_shape(void *self, const uint8_t *family, size_t family_len, float size, float weight,
                     const uint8_t *text, size_t text_len, float *out, size_t out_len);

void *canvas_create(void);
void canvas_destroy(void *self);
int32_t canvas_open(void *self, uint32_t width, uint32_t height, int32_t encoder);
int32_t canvas_draw(void *self, const float *list, size_t list_len);
int32_t canvas_repeat(void *self);
int32_t canvas_flush(void *self);
int32_t canvas_image(void *self, const uint8_t *bytes, size_t bytes_len, float *size, size_t size_len);

void *encoder_create(void);
void encoder_destroy(void *self);
int32_t encoder_start(void *self, const uint8_t *args, size_t args_len);
int32_t encoder_input(void *self, const uint8_t *bytes, size_t bytes_len);
void encoder_finish(void *self, hd_token token);
void encoder_finish_abort(void *self, hd_token token, bool completed);

static const hd_Shaper SHAPER = {
    .abi_version = HD_HOST_ABI_VERSION,
    .contract_hash = HD_CONTRACT_HASH_hd_motion_Shaper,
    .create = shaper_create,
    .destroy = shaper_destroy,
    .shape = shaper_shape,
};

static const hd_Canvas CANVAS = {
    .abi_version = HD_HOST_ABI_VERSION,
    .contract_hash = HD_CONTRACT_HASH_hd_motion_Canvas,
    .create = canvas_create,
    .destroy = canvas_destroy,
    .open = canvas_open,
    .draw = canvas_draw,
    .repeat = canvas_repeat,
    .flush = canvas_flush,
    .image = canvas_image,
};

static const hd_Encoder ENCODER = {
    .abi_version = HD_HOST_ABI_VERSION,
    .contract_hash = HD_CONTRACT_HASH_hd_motion_Encoder,
    .create = encoder_create,
    .destroy = encoder_destroy,
    .start = encoder_start,
    .input = encoder_input,
    .finish = encoder_finish,
    .finish_abort = encoder_finish_abort,
};

/* A cdylib keeps only Rust's exports, so Rust exports the entry symbols
 * and asks for the tables through these. */
const hd_Shaper *table_shaper(void) { return &SHAPER; }
const hd_Canvas *table_canvas(void) { return &CANVAS; }
const hd_Encoder *table_encoder(void) { return &ENCODER; }

/* The completions are inline in the header; Rust calls them through these. */
bool complete_bytes(hd_token token, const uint8_t *bytes, size_t len) { return hd_complete_bytes(token, bytes, len); }
bool complete_error(hd_token token, int32_t error) { return hd_complete_error(token, error); }
