/* One window, its input, a sound queue and a clock, on SDL3. No renderer: pkg/gpu draws into the window
 * through Vulkan and gets what it needs from plat_vk_hooks().
 *
 * Every function runs on the main thread. One that can fail returns false and leaves the reason in
 * plat_error(). Blood owns main(), so SDL_MAIN_HANDLED comes before SDL_main.h. */
#define _POSIX_C_SOURCE 200809L /* clock_gettime, setenv */
#define SDL_MAIN_HANDLED
#include <SDL3/SDL.h>
#include <SDL3/SDL_main.h>
#include <SDL3/SDL_vulkan.h>
#include <signal.h>
#include <stdlib.h>
#include <time.h>
#ifndef _WIN32
#include <unistd.h>
#endif
#include "plat.h"

#define MAX_PADS 8

static struct {
    HostConfig cfg;
    SDL_Window *win;
    SDL_AudioStream *audio;
    SDL_Gamepad *pad[MAX_PADS];
    SDL_JoystickID pad_id; /* the pad used last */
    bool focused, hidden, vulkan;
    bool want_grab, grabbed;
    Uint64 drained_ns, last_ns; /* when the queue was last emptied; the newest time stamp given out */
    Uint64 sized_ns;            /* when the desktop was last asked for a size */
    Uint64 pressed_ns[32];      /* when each mouse button last went down */
    bool ghost[32];             /* that press was a repetition, so its release is one too */
    char text[256];             /* typed text not yet handed out */
    size_t text_at, text_len;
    Uint64 text_ns;
    char *clip;
    char error[512];
} g;

static bool fail(const char *what) {
    SDL_snprintf(g.error, sizeof g.error, "%s: %s", what, SDL_GetError());
    return false;
}

const char *plat_error(void) { return g.error; }

/* Blood text is a pointer and a length without a NUL at the end, so copy it before SDL sees it. */
static const char *zstr(char *buf, size_t cap, const uint8_t *s, size_t n) {
    if (n >= cap) n = cap - 1;
    SDL_memcpy(buf, s, n);
    buf[n] = 0;
    return buf;
}

/* Opening and closing ------------------------------------------------------------------------- */

static bool open_window(const char *title) {
    SDL_WindowFlags flags = SDL_WINDOW_RESIZABLE | SDL_WINDOW_HIGH_PIXEL_DENSITY;
    if (g.cfg.fullscreen) flags |= SDL_WINDOW_FULLSCREEN;

    /* Windows and X11 measure windows in pixels: a desktop at 200% needs one twice as big. Wayland does
     * that itself and reports 1.0 here. Then keep it on the screen. */
    SDL_DisplayID display = SDL_GetPrimaryDisplay();
    float scale = SDL_max(SDL_GetDisplayContentScale(display), 1.0f);
    float w = (float)SDL_max(g.cfg.win_w, 320u) * scale, h = (float)SDL_max(g.cfg.win_h, 200u) * scale;
    SDL_Rect room;
    if (g.cfg.headless) {
        w = (float)g.cfg.win_w, h = (float)g.cfg.win_h; /* tests get the size they ask for */
    } else if (SDL_GetDisplayUsableBounds(display, &room) && room.w > 0 && room.h > 0) {
        float fit = SDL_min((float)room.w / w, (float)room.h / h);
        if (fit < 1.0f) w *= fit, h *= fit;
    }
    int cw = (int)SDL_lroundf(w), ch = (int)SDL_lroundf(h);
    if (g.cfg.vulkan) g.win = SDL_CreateWindow(title, cw, ch, flags | SDL_WINDOW_VULKAN);
    g.vulkan = g.win != NULL;
    /* A test without a display also runs where no Vulkan driver is installed; a player's window must have one. */
    if (!g.win && (g.cfg.headless || !g.cfg.vulkan)) g.win = SDL_CreateWindow(title, cw, ch, flags);
    if (!g.win) return fail("window");
    SDL_SetWindowMinimumSize(g.win, 320, 200);
    return true;
}

/* SDL's offscreen driver has no mouse to hold, so there it only counts as held. */
static bool apply_grab(void) {
    bool on = g.want_grab && g.focused;
    if (!SDL_SetWindowRelativeMouseMode(g.win, on) && !g.cfg.headless) return fail("mouse");
    g.grabbed = on;
    return true;
}

static void apply_focus(void) {
    if (g.audio) SDL_SetAudioStreamGain(g.audio, g.focused || !g.cfg.mute_unfocused ? 1.0f : 0.0f);
    apply_grab();
}

/* A machine without a sound card still plays: HostInfo.audio says false and pushes do nothing. */
static bool open_audio(void) {
    const SDL_AudioSpec spec = {SDL_AUDIO_F32, 2, (int)g.cfg.audio_hz};
    char frames[16];
    SDL_snprintf(frames, sizeof frames, "%u", (unsigned)g.cfg.audio_frames);
    if (g.cfg.audio_frames) SDL_SetHint(SDL_HINT_AUDIO_DEVICE_SAMPLE_FRAMES, frames);
    if (!SDL_InitSubSystem(SDL_INIT_AUDIO)) return fail("audio");
    g.audio = SDL_OpenAudioDeviceStream(SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK, &spec, NULL, NULL);
    return g.audio ? SDL_ResumeAudioStreamDevice(g.audio) : fail("audio device"); /* it opens paused */
}

void plat_close(void) {
    for (int i = 0; i < MAX_PADS; i++) SDL_CloseGamepad(g.pad[i]);
    SDL_DestroyAudioStream(g.audio);
    SDL_DestroyWindow(g.win);
    SDL_free(g.clip);
    SDL_Quit();
    SDL_memset(&g, 0, offsetof(__typeof__(g), error)); /* a failed plat_open still has to say why */
}

bool plat_open(const uint8_t *title, size_t title_len, const uint8_t *app_id, size_t app_id_len, const HostConfig *cfg) {
    char name[256], id[256];
    SDL_zero(g);
    g.cfg = *cfg;
    zstr(name, sizeof name, title, title_len);
    zstr(id, sizeof id, app_id, app_id_len);
    SDL_SetMainReady();
    SDL_SetAppMetadata(name, NULL, id);
    SDL_SetHint(SDL_HINT_APP_NAME, name); /* what the sound mixer of the desktop shows */
    SDL_SetHint(SDL_HINT_AUDIO_DEVICE_STREAM_ROLE, "game");
    /* DirectInput makes a key in the registry of Windows for every program that uses it, and the game leaves nothing behind there. Only
     * old gamepads need it. SDL_JOYSTICK_DIRECTINPUT=1 in the environment wins over this. */
    SDL_SetHint(SDL_HINT_JOYSTICK_DIRECTINPUT, "0");
    if (cfg->headless) { /* SDL_VIDEO_DRIVER and SDL_AUDIO_DRIVER in the environment win over these */
        SDL_SetHint(SDL_HINT_VIDEO_DRIVER, "offscreen,dummy");
        SDL_SetHint(SDL_HINT_AUDIO_DRIVER, "dummy");
    }
    if (!(SDL_Init(SDL_INIT_VIDEO | SDL_INIT_GAMEPAD) || fail("SDL")) || !open_window(name)) {
        plat_close();
        return false;
    }
    if (cfg->audio) open_audio();
    g.focused = cfg->headless || (SDL_GetWindowFlags(g.win) & SDL_WINDOW_INPUT_FOCUS) != 0;
    apply_focus();
    return true;
}

void plat_info(HostInfo *out) {
    int w = 0, h = 0, pw = 0, ph = 0;
    SDL_GetWindowSize(g.win, &w, &h);
    SDL_GetWindowSizeInPixels(g.win, &pw, &ph);
    const SDL_DisplayMode *mode = SDL_GetCurrentDisplayMode(SDL_GetDisplayForWindow(g.win));
    SDL_PropertiesID props = SDL_GetWindowProperties(g.win);
    *out = (HostInfo){
        .win_w = (uint32_t)w,
        .win_h = (uint32_t)h,
        .px_w = (uint32_t)pw,
        .px_h = (uint32_t)ph,
        .audio_hz = g.audio ? g.cfg.audio_hz : 0,
        .vsync = g.cfg.vsync,
        .density = SDL_GetWindowPixelDensity(g.win),
        .display_scale = SDL_GetWindowDisplayScale(g.win),
        .refresh_hz = mode ? mode->refresh_rate : 0.0f,
        .sdr_white = SDL_GetFloatProperty(props, SDL_PROP_WINDOW_SDR_WHITE_LEVEL_FLOAT, 1.0f),
        .hdr_headroom = SDL_GetFloatProperty(props, SDL_PROP_WINDOW_HDR_HEADROOM_FLOAT, 1.0f),
        .fullscreen = (SDL_GetWindowFlags(g.win) & SDL_WINDOW_FULLSCREEN) != 0,
        .maximized = (SDL_GetWindowFlags(g.win) & SDL_WINDOW_MAXIMIZED) != 0,
        .focused = g.focused,
        .grabbed = g.grabbed,
        .hidden = g.hidden,
        .audio = g.audio != NULL,
        .vulkan = g.vulkan,
        .hdr = SDL_GetBooleanProperty(props, SDL_PROP_WINDOW_HDR_ENABLED_BOOLEAN, false),
        .main_thread = SDL_IsMainThread(),
    };
}

/* 0 video, 1 audio. NULL when that part is not open. */
const char *plat_driver(uint32_t which) {
    return which == 0 ? SDL_GetCurrentVideoDriver() : g.audio ? SDL_GetCurrentAudioDriver() : NULL;
}

/* A line for each screen, for the log. Returns how many bytes they are. */
uint32_t plat_screens(uint8_t *out, size_t cap) {
    int n = 0;
    size_t at = 0;
    SDL_DisplayID mine = SDL_GetDisplayForWindow(g.win), *d = SDL_GetDisplays(&n);
    for (int i = 0; d && i < n; i++) {
        const SDL_DisplayMode *m = SDL_GetDesktopDisplayMode(d[i]);
        const char *name = SDL_GetDisplayName(d[i]);
        if (!m) continue;
        at += (size_t)SDL_snprintf((char *)out + at, cap - at, "%sScreen %d: %s, %d x %d, %.0f Hz, scale %.0f %%, HDR %s%s", at ? "\n" : "", i + 1, name ? name : "without a name",
                                   (int)((float)m->w * m->pixel_density), (int)((float)m->h * m->pixel_density), (double)m->refresh_rate, (double)SDL_GetDisplayContentScale(d[i]) * 100.0,
                                   SDL_GetBooleanProperty(SDL_GetDisplayProperties(d[i]), SDL_PROP_DISPLAY_HDR_ENABLED_BOOLEAN, false) ? "on" : "off", d[i] == mine ? ", here" : "");
        if (at >= cap) at = cap - 1;
    }
    SDL_free(d);
    return (uint32_t)at;
}

/* Vulkan -------------------------------------------------------------------------------------- */

static void *vk_proc(void *instance, const char *name) {
    typedef void *(*Get)(void *, const char *);
    Get get = (Get)SDL_Vulkan_GetVkGetInstanceProcAddr();
    return get ? get(instance, name) : NULL;
}

static const char *const *vk_extensions(uint32_t *count) { return SDL_Vulkan_GetInstanceExtensions(count); }

static int vk_surface(void *instance, uint64_t *surface) {
    VkSurfaceKHR s = 0;
    if (!SDL_Vulkan_CreateSurface(g.win, (VkInstance)instance, NULL, &s)) return fail("Vulkan surface") - 1;
    *surface = (uint64_t)s;
    return 0;
}

/* 0 while minimised, when there is nothing to draw into. */
static void vk_size(uint32_t *w, uint32_t *h) {
    int pw = 0, ph = 0;
    if (!(SDL_GetWindowFlags(g.win) & SDL_WINDOW_MINIMIZED)) SDL_GetWindowSizeInPixels(g.win, &pw, &ph);
    *w = (uint32_t)pw;
    *h = (uint32_t)ph;
}

uint64_t plat_vk_hooks(void) {
    static const QvkHooks hooks = {vk_proc, vk_extensions, vk_surface, vk_size, plat_note, plat_fault};
    return g.vulkan ? (uint64_t)(uintptr_t)&hooks : 0;
}

/* The window ---------------------------------------------------------------------------------- */

bool plat_set_title(const uint8_t *title, size_t n) {
    char name[256];
    return SDL_SetWindowTitle(g.win, zstr(name, sizeof name, title, n)) || fail("title");
}

/* The picture in the title bar and the taskbar: `side` * `side` pixels, 0xAARRGGBB. */
bool plat_set_icon(const uint32_t *argb, size_t n, uint32_t side) {
    if (side == 0 || n != (size_t)side * side) return SDL_SetError("the icon is not square") || fail("icon");
    SDL_Surface *s = SDL_CreateSurfaceFrom((int)side, (int)side, SDL_PIXELFORMAT_ARGB8888, (void *)(uintptr_t)argb,
                                           (int)side * 4);
    bool ok = s && (SDL_SetWindowIcon(g.win, s) || g.cfg.headless);
    if (!ok) fail("icon");
    SDL_DestroySurface(s);
    return ok;
}

/* X11 and Wayland leave the last word to the desktop, and it may take its time: SDL_SyncWindow waits a tenth of a second
 * for it on X11, and on Wayland until it answers. Whoever asks looks into plat_info to see what came of it. */
bool plat_set_fullscreen(bool on) {
    if (!SDL_SetWindowFullscreen(g.win, on)) return fail("fullscreen");
    SDL_SyncWindow(g.win);
    return true;
}

/* A maximized window becomes small again. X11 brings it to the front as well. */
bool plat_restore(void) {
    if (!SDL_RestoreWindow(g.win)) return fail("restoring the window");
    SDL_SyncWindow(g.win);
    return true;
}

/* SDL drops the size without an error as long as the window is full screen or maximized. */
bool plat_set_size(uint32_t w, uint32_t h) {
    /* On Wayland a window gives itself its size, and Sway confirms each one a moment after the picture that shows it. If the
     * next size came before that, SDL would take the old one for an order, and the window would go to and fro for ever. */
    const char *driver = SDL_GetCurrentVideoDriver();
    if (driver && SDL_strcmp(driver, "wayland") == 0) SDL_SyncWindow(g.win);
    if (!SDL_SetWindowSize(g.win, (int)SDL_clamp(w, 320u, 16384u), (int)SDL_clamp(h, 200u, 16384u)))
        return fail("window size");
    /* Only the first question waits: the game repeats it every half second, and would stand still each time. */
    Uint64 now = SDL_GetTicksNS();
    if (now - g.sized_ns > SDL_NS_PER_SECOND) SDL_SyncWindow(g.win);
    g.sized_ns = now;
    return true;
}

void plat_set_vsync(int32_t vsync) { g.cfg.vsync = vsync; }

/* The wish is remembered: without focus the mouse is free, and it is caught again when focus returns. */
bool plat_grab_mouse(bool on) {
    g.want_grab = on;
    return apply_grab();
}

bool plat_show_cursor(bool on) { return (on ? SDL_ShowCursor() : SDL_HideCursor()) || fail("cursor"); }

bool plat_set_text_input(bool on) {
    return (on ? SDL_StartTextInput(g.win) : SDL_StopTextInput(g.win)) || fail("text input");
}

const char *plat_clipboard(void) {
    SDL_free(g.clip);
    return g.clip = SDL_GetClipboardText();
}

bool plat_set_clipboard(const uint8_t *s, size_t n) {
    char *text = SDL_malloc(n + 1);
    if (!text) return fail("clipboard");
    bool ok = SDL_SetClipboardText(zstr(text, n + 1, s, n));
    SDL_free(text);
    return ok || fail("clipboard");
}

/* A window with a message, for errors that end the program. Works before plat_open and after plat_close. */
bool plat_alert(const uint8_t *title, size_t title_len, const uint8_t *text, size_t text_len) {
    char t[256], m[4096];
#ifdef _WIN32
    if (!plat_attended()) return false;
#else
    /* While its window is open SDL listens for these and asks the game to end, but that does nothing any more. */
    signal(SIGINT, SIG_DFL), signal(SIGTERM, SIG_DFL);
#endif
    /* A window that is still there has nothing to show any more, and on the whole screen it would hide the message. */
    if (g.win) SDL_HideWindow(g.win);
    return SDL_ShowSimpleMessageBox(SDL_MESSAGEBOX_ERROR, zstr(t, sizeof t, title, title_len),
                                    zstr(m, sizeof m, text, text_len), NULL);
}

/* Input --------------------------------------------------------------------------------------- */

static bool pad_added(SDL_JoystickID id) {
    for (int i = 0; i < MAX_PADS; i++)
        if (!g.pad[i]) {
            if (!(g.pad[i] = SDL_OpenGamepad(id))) return false;
            if (!g.pad_id) g.pad_id = id;
            return true;
        }
    return false;
}

static void pad_removed(SDL_JoystickID id) {
    if (g.pad_id == id) g.pad_id = 0;
    for (int i = 0; i < MAX_PADS; i++) {
        if (g.pad[i] && SDL_GetGamepadID(g.pad[i]) == id) {
            SDL_CloseGamepad(g.pad[i]);
            g.pad[i] = NULL;
        } else if (g.pad[i] && !g.pad_id) {
            g.pad_id = SDL_GetGamepadID(g.pad[i]);
        }
    }
}

static float axis(Sint16 v) { return (float)v / (v < 0 ? 32768.0f : 32767.0f); }

/* The sticks and buttons of the pad that was used last. False, and all zero, when there is none. */
bool plat_pad(PadState *out) {
    SDL_Gamepad *p = g.pad_id ? SDL_GetGamepadFromID(g.pad_id) : NULL;
    *out = (PadState){0};
    if (!p) return false;
    out->id = g.pad_id;
    for (int b = 0; b < SDL_GAMEPAD_BUTTON_COUNT && b < 32; b++)
        if (SDL_GetGamepadButton(p, (SDL_GamepadButton)b)) out->buttons |= 1u << b;
    out->lx = axis(SDL_GetGamepadAxis(p, SDL_GAMEPAD_AXIS_LEFTX));
    out->ly = axis(SDL_GetGamepadAxis(p, SDL_GAMEPAD_AXIS_LEFTY));
    out->rx = axis(SDL_GetGamepadAxis(p, SDL_GAMEPAD_AXIS_RIGHTX));
    out->ry = axis(SDL_GetGamepadAxis(p, SDL_GAMEPAD_AXIS_RIGHTY));
    out->lt = axis(SDL_GetGamepadAxis(p, SDL_GAMEPAD_AXIS_LEFT_TRIGGER));
    out->rt = axis(SDL_GetGamepadAxis(p, SDL_GAMEPAD_AXIS_RIGHT_TRIGGER));
    return true;
}

/* SDL 3.4.22 stamps relative motion on X11 with the X server's milliseconds instead of its own
 * nanoseconds. No event is older than the moment the queue was last empty, or newer than now, and what
 * is handed out never goes back. */
static Uint64 stamp(Uint64 at) {
    Uint64 now = SDL_GetTicksNS();
    if (at < g.drained_ns || at > now) at = now;
    return g.last_ns = SDL_max(at, g.last_ns);
}

/* On X11 a free mouse reports each button twice: as the device and as the pointer it moves. SDL drops the
 * second report while the button is down, but a window manager can hold it back until the button is up
 * again, and then a quick tap clicks twice. Nobody presses a button again within 10 ms. */
static bool ghost_click(const SDL_MouseButtonEvent *b) {
    if (b->button >= 32) return false;
    if (b->down) {
        g.ghost[b->button] = !g.grabbed && g.pressed_ns[b->button] && b->timestamp - g.pressed_ns[b->button] < 10000000;
        if (!g.ghost[b->button]) g.pressed_ns[b->button] = b->timestamp;
    }
    return g.ghost[b->button];
}

/* Fills `out` and returns true, or returns false for an event the game has no use for. */
static bool translate(const SDL_Event *e, HostEvent *out) {
    float px = SDL_GetWindowPixelDensity(g.win); /* mouse positions come in window units */
    *out = (HostEvent){0};
    switch (e->type) {
    case SDL_EVENT_QUIT:
        out->kind = Ev_Quit;
        break;
    case SDL_EVENT_KEY_DOWN:
    case SDL_EVENT_KEY_UP:
        out->kind = !e->key.down ? Ev_KeyUp : e->key.repeat ? Ev_KeyRepeat : Ev_KeyDown;
        out->which = e->key.which;
        out->code = (uint32_t)e->key.scancode;
        out->mods = e->key.mod;
        out->sym = e->key.key;
        break;
    case SDL_EVENT_MOUSE_MOTION:
        out->kind = Ev_MouseMove;
        out->which = e->motion.which;
        out->x = e->motion.x * px;
        out->y = e->motion.y * px;
        out->dx = e->motion.xrel;
        out->dy = e->motion.yrel;
        break;
    case SDL_EVENT_MOUSE_BUTTON_DOWN:
    case SDL_EVENT_MOUSE_BUTTON_UP:
        if (ghost_click(&e->button)) return false;
        out->kind = e->button.down ? Ev_MouseDown : Ev_MouseUp;
        out->which = e->button.which;
        out->code = e->button.button;
        out->x = e->button.x * px;
        out->y = e->button.y * px;
        break;
    case SDL_EVENT_MOUSE_WHEEL: {
        /* Fine wheels and touchpads report many small parts of a step. SDL adds them up. */
        int turn = e->wheel.direction == SDL_MOUSEWHEEL_FLIPPED ? -1 : 1;
        if (!e->wheel.integer_x && !e->wheel.integer_y) return false;
        out->kind = Ev_Wheel;
        out->which = e->wheel.which;
        out->x = e->wheel.mouse_x * px;
        out->y = e->wheel.mouse_y * px;
        out->dx = (float)(e->wheel.integer_x * turn);
        out->dy = (float)(e->wheel.integer_y * turn);
        break;
    }
    case SDL_EVENT_GAMEPAD_ADDED:
        if (!pad_added(e->gdevice.which)) return false;
        out->kind = Ev_PadAdded;
        out->which = e->gdevice.which;
        break;
    case SDL_EVENT_GAMEPAD_REMOVED:
        pad_removed(e->gdevice.which);
        out->kind = Ev_PadRemoved;
        out->which = e->gdevice.which;
        break;
    case SDL_EVENT_GAMEPAD_BUTTON_DOWN:
    case SDL_EVENT_GAMEPAD_BUTTON_UP:
        if (e->gbutton.down) g.pad_id = e->gbutton.which;
        out->kind = e->gbutton.down ? Ev_PadDown : Ev_PadUp;
        out->which = e->gbutton.which;
        out->code = e->gbutton.button;
        break;
    case SDL_EVENT_GAMEPAD_AXIS_MOTION:
        /* a resting stick drifts a little; only a real push makes its pad the one in use */
        if (e->gaxis.value > 16000 || e->gaxis.value < -16000) g.pad_id = e->gaxis.which;
        out->kind = Ev_PadAxis;
        out->which = e->gaxis.which;
        out->code = e->gaxis.axis;
        out->x = axis(e->gaxis.value);
        break;
    case SDL_EVENT_WINDOW_FOCUS_GAINED:
    case SDL_EVENT_WINDOW_FOCUS_LOST:
        g.focused = e->type == SDL_EVENT_WINDOW_FOCUS_GAINED;
        apply_focus();
        out->kind = g.focused ? Ev_FocusGained : Ev_FocusLost;
        break;
    case SDL_EVENT_WINDOW_PIXEL_SIZE_CHANGED:
        out->kind = Ev_Resized;
        out->x = (float)e->window.data1;
        out->y = (float)e->window.data2;
        break;
    case SDL_EVENT_WINDOW_MINIMIZED:
    case SDL_EVENT_WINDOW_HIDDEN:
    case SDL_EVENT_WINDOW_OCCLUDED:
        if (g.hidden) return false;
        g.hidden = true;
        out->kind = Ev_Hidden;
        break;
    case SDL_EVENT_WINDOW_RESTORED:
    case SDL_EVENT_WINDOW_MAXIMIZED:
    case SDL_EVENT_WINDOW_SHOWN:
    case SDL_EVENT_WINDOW_EXPOSED:
        if (!g.hidden) return false;
        g.hidden = false;
        out->kind = Ev_Shown;
        break;
    case SDL_EVENT_WINDOW_DISPLAY_CHANGED:
    case SDL_EVENT_WINDOW_DISPLAY_SCALE_CHANGED:
    case SDL_EVENT_WINDOW_HDR_STATE_CHANGED:
        out->kind = Ev_DisplayChanged;
        break;
    default:
        return false;
    }
    out->t_ns = stamp(e->common.timestamp);
    return true;
}

/* Writes up to `cap` events and returns how many. A full `out` means there may be more. */
uint64_t plat_poll(HostEvent *out, size_t cap) {
    size_t n = 0;
    SDL_Event e;
    Uint64 began = SDL_GetTicksNS();
#ifdef _WIN32
    if (n < cap && plat_told_to_end()) out[n++] = (HostEvent){.t_ns = stamp(began), .kind = Ev_Quit};
#endif
    while (n < cap) {
        if (g.text_at < g.text_len) { /* typed text becomes one event for each character */
            const char *at = g.text + g.text_at;
            size_t left = g.text_len - g.text_at;
            Uint32 c = SDL_StepUTF8(&at, &left);
            g.text_at = g.text_len - left;
            if (c) out[n++] = (HostEvent){.t_ns = g.text_ns, .kind = Ev_Text, .code = c};
        } else if (!SDL_PollEvent(&e)) {
            g.drained_ns = began;
            break;
        } else if (e.type == SDL_EVENT_TEXT_INPUT) {
            g.text_at = 0;
            g.text_len = SDL_utf8strlcpy(g.text, e.text.text, sizeof g.text);
            g.text_ns = stamp(e.text.timestamp);
        } else if (translate(&e, &out[n])) {
            n++;
        }
    }
    return n;
}

/* Adds gamepads that SDL does not know from a gamecontrollerdb.txt. Returns how many are new, 0 without such a file.
 * One that is plugged in already comes as an event. */
uint32_t plat_pad_mappings(const uint8_t *file, size_t n) {
    char path[4096];
    int count = n < sizeof path ? SDL_AddGamepadMappingsFromFile(zstr(path, sizeof path, file, n)) : 0;
    return count > 0 ? (uint32_t)count : 0;
}

bool plat_rumble(uint32_t pad, float low, float high, uint32_t ms) {
    return SDL_RumbleGamepad(SDL_GetGamepadFromID(pad), (Uint16)(SDL_clamp(low, 0.0f, 1.0f) * 65535.0f),
                             (Uint16)(SDL_clamp(high, 0.0f, 1.0f) * 65535.0f), ms) ||
           fail("rumble");
}

/* Time ---------------------------------------------------------------------------------------- */

uint64_t plat_now_ns(void) { return SDL_GetTicksNS(); }
#ifndef _WIN32 /* windows.c has the other one */
uint64_t plat_worked_ns(void) {
    struct timespec t;
    return clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t) ? 0 : (uint64_t)t.tv_sec * 1000000000u + (uint64_t)t.tv_nsec;
}
#endif
void plat_sleep_ns(uint64_t ns) { SDL_DelayPrecise(ns); }

/* Sound --------------------------------------------------------------------------------------- */

/* Left, right, left, right. SDL copies them and plays them from its own thread. */
bool plat_audio_push(const float *pcm, size_t n) {
    return !g.audio || SDL_PutAudioStreamData(g.audio, pcm, (int)(n * sizeof *pcm)) || fail("audio push");
}

/* Pairs of samples pushed and not yet taken by the sound card. */
uint64_t plat_audio_queued(void) {
    int bytes = g.audio ? SDL_GetAudioStreamQueued(g.audio) : 0;
    return bytes > 0 ? (uint64_t)bytes / (sizeof(float) * 2) : 0;
}

bool plat_audio_clear(void) { return !g.audio || SDL_ClearAudioStream(g.audio) || fail("audio clear"); }

void plat_mute_unfocused(bool on) {
    g.cfg.mute_unfocused = on;
    apply_focus();
}

/* What the stream multiplies samples with now: 0 when muted. */
float plat_audio_gain(void) { return g.audio ? SDL_GetAudioStreamGain(g.audio) : 0.0f; }

/* Folders ------------------------------------------------------------------------------------- */

/* Libraries of a Linux system and the drivers keep things in the home of the player, and the game is to leave nothing there. Call this
 * before a window, sound or Vulkan is opened, for some of them read these variables as soon as they are loaded. `dir` is the player's
 * folder of the game, for what cannot be switched off. What the player has set himself stays as it is, but for the place of caches. */
void plat_leave_nothing(const uint8_t *dir, size_t n) {
#ifdef _WIN32
    (void)dir, (void)n; /* there is nothing that a program could say about it */
#else
    char here[4000], path[4096], old[4096];
    zstr(here, sizeof here, dir, n);
    /* Shaders that were translated: shaders.bin has them already. */
    setenv("MESA_SHADER_CACHE_DISABLE", "true", 0);
    setenv("__GL_SHADER_DISK_CACHE", "0", 0);
    /* Mesa before 25.0 keeps those that its driver for AMD brings along, whatever is switched off, and GTK, which draws the frame of the
     * window on some desktops, a list of the fonts. */
    setenv("XDG_CACHE_HOME", here, 1);
    /* libpulse makes a key for the sound server if there is none yet. A server on this computer does not ask for it. */
    const char *home = getenv("HOME"), *config = getenv("XDG_CONFIG_HOME");
    if (!home) return;
    SDL_snprintf(path, sizeof path, "%s%s/pulse/cookie", config ? config : home, config ? "" : "/.config");
    SDL_snprintf(old, sizeof old, "%s/.pulse-cookie", home);
    if (!access(path, F_OK) || !access(old, F_OK)) return;
    SDL_snprintf(path, sizeof path, "%s/pulse-cookie", here);
    setenv("PULSE_COOKIE", path, 0);
#endif
}

/* The folder the program lies in, with a separator at the end. */
const char *plat_program_dir(void) {
    const char *dir = SDL_GetBasePath();
    if (!dir) fail("program folder");
    return dir;
}
