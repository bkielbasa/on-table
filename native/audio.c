// Thin bridge: miniaudio opens the sound device, asks Rust for samples and unpacks the music for it.
#define MA_NO_WAV
#define MA_NO_FLAC
#define MA_NO_ENCODING
#define MA_NO_GENERATION
#define MA_NO_ENGINE
#define MA_NO_RESOURCE_MANAGER
#define MA_NO_NODE_GRAPH
#define MINIAUDIO_IMPLEMENTATION
#include "miniaudio.h"

extern void ontable_mix(float *out, unsigned int frames);

static ma_device device;
static ma_decoder music;
static int playing;

// Both of these are called from the mixer only, so never at the same time.
int ontable_music_open(const void *data, size_t size) {
    if (playing) { ma_decoder_uninit(&music); playing = 0; }
    ma_decoder_config c = ma_decoder_config_init(ma_format_f32, 2, 44100);
    playing = ma_decoder_init_memory(data, size, &c, &music) == MA_SUCCESS;
    return playing;
}

// Fills the buffer with stereo frames, starting the tune again whenever it ends.
void ontable_music_read(float *out, unsigned int frames) {
    unsigned int done = 0, empty = 0;
    while (playing && done < frames && empty < 2) {
        ma_uint64 got = 0;
        ma_decoder_read_pcm_frames(&music, out + done * 2, frames - done, &got);
        done += (unsigned int)got;
        if (got == 0) { empty++; ma_decoder_seek_to_pcm_frame(&music, 0); } else empty = 0;
    }
    memset(out + done * 2, 0, (frames - done) * 2 * sizeof(float));
}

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
