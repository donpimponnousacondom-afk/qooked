/* What src/abi.blood declares, seen from C. The two are kept equal by hand: the assertions below pin
 * the sizes, and a test sends a value through every field of every struct. */
#ifndef PLAT_H
#define PLAT_H
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

enum {
    Ev_None, Ev_Quit, Ev_KeyDown, Ev_KeyRepeat, Ev_KeyUp, Ev_Text, Ev_MouseMove, Ev_MouseDown, Ev_MouseUp, Ev_Wheel,
    Ev_PadAdded, Ev_PadRemoved, Ev_PadDown, Ev_PadUp, Ev_PadAxis, Ev_FocusGained, Ev_FocusLost, Ev_Resized,
    Ev_Hidden, Ev_Shown, Ev_DisplayChanged,
};

typedef struct HostEvent {
    uint64_t t_ns;
    uint32_t kind, code, which, mods;
    float x, y, dx, dy;
    int32_t key;
    uint32_t sym;
} HostEvent;
_Static_assert(sizeof(HostEvent) == 48, "HostEvent");

typedef struct HostConfig {
    uint32_t win_w, win_h, audio_hz, audio_frames;
    int32_t vsync;
    bool fullscreen, headless, vulkan, audio, mute_unfocused;
} HostConfig;
_Static_assert(sizeof(HostConfig) == 28, "HostConfig");

typedef struct HostInfo {
    uint32_t win_w, win_h, px_w, px_h, audio_hz;
    int32_t vsync;
    float density, display_scale, refresh_hz, sdr_white, hdr_headroom;
    bool fullscreen, maximized, focused, grabbed, hidden, audio, vulkan, hdr, main_thread;
} HostInfo;
_Static_assert(sizeof(HostInfo) == 56, "HostInfo");

typedef struct PadState {
    uint32_t id, buttons;
    float lx, ly, rx, ry, lt, rt;
} PadState;
_Static_assert(sizeof(PadState) == 32, "PadState");

/* For the Vulkan layer in pkg/gpu, which has the same declaration. create_surface returns 0
 * when it worked, like Vulkan, and -1 when it did not; plat_error() then says why. */
typedef struct QvkHooks {
    void *(*get_instance_proc_addr)(void *instance, const char *name);
    const char *const *(*instance_extensions)(uint32_t *count);
    int (*create_surface)(void *instance, uint64_t *surface);
    void (*drawable_size)(uint32_t *w, uint32_t *h);
    void (*note)(const char *text);
    void (*fault)(const char *text);
} QvkHooks;

uint64_t plat_vk_hooks(void);
const char *plat_error(void);

/* log.c. A note is a line for the log alone, a fault is one that is told once and then counted. */
void plat_note(const char *text);
void plat_fault(const char *text);
bool plat_log_write(const uint8_t *text, size_t n);
bool plat_log_error(const uint8_t *text, size_t n);
void plat_log_note(const uint8_t *text, size_t n);
void plat_log_hide(const uint8_t *folder, size_t n);
const char *plat_log_name(void);
void plat_log_sum_up(void);
void plat_log_forget(void);
bool plat_log_open(const uint8_t *dir, size_t dir_len, const uint8_t *called, size_t called_len);
void plat_log_overhear_no_more(void);
void plat_finish(void);
void plat_leave(uint8_t code);

/* about.c */
uint32_t plat_system(uint8_t *out, size_t cap);

#ifdef _WIN32 /* log.c for windows.c. The files are HANDLEs. */
void plat_log_use(void *file, const char *called, bool server);
void plat_log_overhear(void *before);
/* windows.c */
bool plat_attended(void);
bool plat_told_to_end(void);
void plat_server_finish(void);
void plat_say_it_crashed(void);
#endif
#endif
