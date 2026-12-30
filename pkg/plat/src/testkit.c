/* For tests and platdemo only: input made by software, and the first steps of a Vulkan program through
 * plat_vk_hooks(), as pkg/gpu does them. */
#include <SDL3/SDL.h>
#include <stdio.h>
#include "plat.h"

void plat_test_fault(const uint8_t *text, size_t n) {
    char t[400];
    SDL_snprintf(t, sizeof t, "%.*s", (int)n, (const char *)text);
    plat_fault(t);
}
void plat_test_say(const uint8_t *text, size_t n) {
    fprintf(stderr, "%.*s", (int)n, (const char *)text);
    fflush(stderr);
}

/* Fills every field with a number of its own, so that Blood can check that both sides agree. */
void plat_test_fill(HostEvent *e, HostInfo *i, PadState *p) {
    *e = (HostEvent){1, Ev_DisplayChanged, 3, 4, 5, 6, 7, 8, 9, -10, 11};
    *i = (HostInfo){1, 2, 3, 4, 5, -6, 7, 8, 9, 10, 11, true, false, true, false, true, false, true, false, true};
    *p = (PadState){1, 2, 3, 4, 5, 6, 7, 8};
}
bool plat_test_config(const HostConfig *c) {
    return c->win_w == 1 && c->win_h == 2 && c->audio_hz == 3 && c->audio_frames == 4 && c->vsync == -5 &&
           c->fullscreen && !c->headless && c->vulkan && !c->audio && c->mute_unfocused;
}

/* A variable of the environment, as the C library sees it. */
bool plat_test_set_env(const uint8_t *name, size_t name_len, const uint8_t *value, size_t value_len) {
    char n[256], v[1024];
    if (name_len >= sizeof n || value_len >= sizeof v) return false;
    SDL_memcpy(n, name, name_len), n[name_len] = 0;
    SDL_memcpy(v, value, value_len), v[value_len] = 0;
    return SDL_setenv_unsafe(n, v, 1) == 0;
}

static bool push(SDL_Event *e) {
    int n = 0;
    SDL_Window **w = SDL_GetWindows(&n);
    if (n > 0) e->window.windowID = SDL_GetWindowID(w[0]); /* at the same place in every event used here */
    SDL_free(w);
    return SDL_PushEvent(e); /* sets the time stamp to now if it is 0 */
}
bool plat_test_key(uint32_t scancode, bool down) {
    SDL_Event e = {.key = {.type = down ? SDL_EVENT_KEY_DOWN : SDL_EVENT_KEY_UP, .scancode = (SDL_Scancode)scancode,
                           .key = SDL_GetKeyFromScancode((SDL_Scancode)scancode, 0, true), .down = down}};
    return push(&e);
}
/* `t` is the time stamp; X11 gives a wrong one. */
bool plat_test_motion(float dx, float dy, uint64_t t) {
    SDL_Event e = {.motion = {.type = SDL_EVENT_MOUSE_MOTION, .timestamp = t, .x = 10, .y = 20, .xrel = dx, .yrel = dy}};
    return push(&e);
}
bool plat_test_button(uint32_t button, bool down) {
    SDL_Event e = {.button = {.type = down ? SDL_EVENT_MOUSE_BUTTON_DOWN : SDL_EVENT_MOUSE_BUTTON_UP,
                              .button = (Uint8)button, .down = down}};
    return push(&e);
}
/* `ticks` is how many whole steps are full with this one: SDL counts them. */
bool plat_test_wheel(float dy, int32_t ticks) {
    SDL_Event e = {.wheel = {.type = SDL_EVENT_MOUSE_WHEEL, .y = dy, .integer_y = ticks}};
    return push(&e);
}
bool plat_test_focus(bool on) {
    SDL_Event e = {.window = {.type = on ? SDL_EVENT_WINDOW_FOCUS_GAINED : SDL_EVENT_WINDOW_FOCUS_LOST}};
    return push(&e);
}
/* One, two, three and four bytes of UTF-8 for a character. */
bool plat_test_text(void) {
    SDL_Event e = {.text = {.type = SDL_EVENT_TEXT_INPUT, .text = "a\xc3\xa9\xe2\x82\xac\xf0\x9f\x98\x80z"}};
    return push(&e);
}

static SDL_Joystick *joy;
static uint32_t rumbled;
static bool SDLCALL on_rumble(void *user, Uint16 low, Uint16 high) {
    (void)user;
    rumbled = ((uint32_t)low << 16) | high;
    return true;
}
uint32_t plat_test_pad_attach(bool known) {
    SDL_VirtualJoystickDesc d;
    SDL_INIT_INTERFACE(&d);
    d.type = known ? SDL_JOYSTICK_TYPE_GAMEPAD : SDL_JOYSTICK_TYPE_UNKNOWN;
    d.naxes = SDL_GAMEPAD_AXIS_COUNT;
    d.nbuttons = SDL_GAMEPAD_BUTTON_COUNT;
    d.name = "Test pad";
    d.Rumble = on_rumble;
    SDL_JoystickID id = SDL_AttachVirtualJoystick(&d);
    joy = id ? SDL_OpenJoystick(id) : NULL;
    return joy ? id : 0;
}
/* The first word of its line in a gamecontrollerdb.txt. */
const char *plat_test_pad_guid(void) {
    static char guid[33];
    SDL_GUIDToString(SDL_GetJoystickGUID(joy), guid, sizeof guid);
    return guid;
}
bool plat_test_pad_button(uint32_t b, bool down) { return SDL_SetJoystickVirtualButton(joy, (int)b, down); }
bool plat_test_pad_axis(uint32_t a, int32_t v) { return SDL_SetJoystickVirtualAxis(joy, (int)a, (Sint16)v); }
uint32_t plat_test_pad_rumbled(void) { return rumbled; }
void plat_test_pad_detach(void) {
    SDL_JoystickID id = SDL_GetJoystickID(joy);
    SDL_CloseJoystick(joy);
    SDL_DetachVirtualJoystick(id);
}

/* The few Vulkan declarations this needs, so that the package needs no Vulkan headers. */
typedef struct {
    int type;
    const void *next;
    uint32_t flags;
    const void *app;
    uint32_t layers;
    const char *const *layer_names;
    uint32_t extensions;
    const char *const *extension_names;
} InstanceInfo;
typedef struct { uint32_t min_images, max_images, w, h, rest[9]; } SurfaceCaps;

/* Makes an instance and a surface, asks each device whether it can draw there, and takes both down
 * again. Says what it found, or at which step it stopped. */
const char *plat_test_vulkan(void) {
    static char said[512];
    const QvkHooks *h = (const QvkHooks *)(uintptr_t)plat_vk_hooks();
    if (!h) return "no hooks";
    uint32_t n = 0;
    InstanceInfo info = {.type = 1};
    info.extension_names = h->instance_extensions(&n);
    info.extensions = n;
    int (*create)(const void *, const void *, void **) =
        (int (*)(const void *, const void *, void **))h->get_instance_proc_addr(NULL, "vkCreateInstance");
    if (!create) return "no vkCreateInstance";
    void *vk = NULL;
    int r = create(&info, NULL, &vk);
    if (r != 0) {
        SDL_snprintf(said, sizeof said, "vkCreateInstance %d", r);
        return said;
    }
    uint64_t surface = 0;
    if (h->create_surface(vk, &surface) != 0 || !surface) return plat_error();

    int (*devices)(void *, uint32_t *, void **) =
        (int (*)(void *, uint32_t *, void **))h->get_instance_proc_addr(vk, "vkEnumeratePhysicalDevices");
    int (*supports)(void *, uint32_t, uint64_t, uint32_t *) = (int (*)(void *, uint32_t, uint64_t, uint32_t *))
        h->get_instance_proc_addr(vk, "vkGetPhysicalDeviceSurfaceSupportKHR");
    int (*caps)(void *, uint64_t, SurfaceCaps *) = (int (*)(void *, uint64_t, SurfaceCaps *))
        h->get_instance_proc_addr(vk, "vkGetPhysicalDeviceSurfaceCapabilitiesKHR");
    void (*drop_surface)(void *, uint64_t, const void *) =
        (void (*)(void *, uint64_t, const void *))h->get_instance_proc_addr(vk, "vkDestroySurfaceKHR");
    void (*drop)(void *, const void *) =
        (void (*)(void *, const void *))h->get_instance_proc_addr(vk, "vkDestroyInstance");
    void *dev[8];
    uint32_t count = 8, w = 0, hh = 0;
    r = devices(vk, &count, dev);
    h->drawable_size(&w, &hh);
    size_t at = (size_t)SDL_snprintf(said, sizeof said, "surface, %u extensions, drawable %ux%u", n, w, hh);
    for (uint32_t i = 0; r >= 0 && i < count; i++) {
        uint32_t yes = 0;
        SurfaceCaps c = {0};
        supports(dev[i], 0, surface, &yes);
        caps(dev[i], surface, &c);
        at += (size_t)SDL_snprintf(said + at, sizeof said - at, ", device %u present %u extent %dx%d", i, yes, (int)c.w,
                                   (int)c.h);
    }
    drop_surface(vk, surface, NULL);
    drop(vk, NULL);
    return said;
}
