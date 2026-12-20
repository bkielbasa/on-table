// Thin bridge: miniaudio opens the sound device and asks Rust for samples.
#define MA_NO_DECODING
#define MA_NO_ENCODING
#define MA_NO_GENERATION
#define MA_NO_ENGINE
#define MA_NO_RESOURCE_MANAGER
#define MA_NO_NODE_GRAPH
#define MINIAUDIO_IMPLEMENTATION
#include "miniaudio.h"

extern void ontable_mix(float *out, unsigned int frames);

static ma_device device;

static void on_data(ma_device *d, void *out, const void *in, ma_uint32 frames) {
    (void)d; (void)in;
    ontable_mix((float *)out, frames);
}

int ontable_audio_start(void) {
    ma_device_config c = ma_device_config_init(ma_device_type_playback);
    c.playback.format = ma_format_f32;
    c.playback.channels = 2;
    c.sampleRate = 44100;
    c.dataCallback = on_data;
    if (ma_device_init(NULL, &c, &device) != MA_SUCCESS) return 0;
    if (ma_device_start(&device) != MA_SUCCESS) { ma_device_uninit(&device); return 0; }
    return 1;
}
