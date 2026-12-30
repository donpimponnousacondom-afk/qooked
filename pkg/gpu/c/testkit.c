/* For the tests, and for `qooked --lose`. */
#define _POSIX_C_SOURCE 200809L
#include <string.h>
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#else
#include <time.h>
#endif
#include "qvk.h"

/* Losses on purpose. The card says that it is lost when a time has come, counted from the first job for it, and for a while after that no driver
 * answers. Everything in between is as it would be: the pictures under way, what the driver tells, the end. */
enum { LOSE_ONLY, LOSE_HANG, LOSE_CRASH };
static struct { double at, away; uint32_t how; } plan[8];
static uint32_t nplan, next;
static double first, back;
static uint32_t how, reach;
static PFN_vkQueueSubmit2 submit;
static PFN_vkGetInstanceProcAddr find_real;
static PFN_vkCreateInstance create;

void qvk_test_lose(uint32_t at_ms, uint32_t away_ms, uint32_t kind) {
    if (nplan < sizeof plan / sizeof *plan) plan[nplan].at = at_ms, plan[nplan].away = away_ms, plan[nplan++].how = kind;
}
void qvk_test_lose_no_more(void) { nplan = next = reach = 0, first = back = 0, how = LOSE_ONLY; }

static VKAPI_ATTR VkResult VKAPI_CALL losing(VkQueue q, uint32_t n, const VkSubmitInfo2 *s, VkFence f) {
    double now = gk_now_ms();
    if (first <= 0) first = now;
    if (next == nplan || now - first < plan[next].at) return submit(q, n, s, f);
    back = now + plan[next].away, how = plan[next++].how;
    return VK_ERROR_DEVICE_LOST;
}

static VKAPI_ATTR VkResult VKAPI_CALL absent(const VkInstanceCreateInfo *i, const VkAllocationCallbacks *a, VkInstance *out) {
    return gk_now_ms() < back ? VK_ERROR_INCOMPATIBLE_DRIVER : create(i, a, out);
}
/* A driver may also say it while the device is made, before there is anything that could be asked about it. */
static uint32_t stillborn;
static PFN_vkCreateDevice create_device;
void qvk_test_stillborn(uint32_t devices) { stillborn = devices; }
static VKAPI_ATTR VkResult VKAPI_CALL making(VkPhysicalDevice p, const VkDeviceCreateInfo *i, const VkAllocationCallbacks *a, VkDevice *out) {
    if (!stillborn) return create_device(p, i, a, out);
    stillborn--;
    return VK_ERROR_DEVICE_LOST;
}
static VKAPI_ATTR PFN_vkVoidFunction VKAPI_CALL find(VkInstance i, const char *name) {
    PFN_vkVoidFunction f = find_real(i, name);
    if (f && !strcmp(name, "vkCreateInstance")) return create = (PFN_vkCreateInstance)f, (PFN_vkVoidFunction)absent;
    if (f && !strcmp(name, "vkCreateDevice")) return create_device = (PFN_vkCreateDevice)f, (PFN_vkVoidFunction)making;
    return f;
}

PFN_vkGetInstanceProcAddr gk_test_driver(PFN_vkGetInstanceProcAddr real) {
    if ((!nplan && !stillborn) || !real) return real;
    find_real = real;
    return find;
}
/* What only some drivers have, for the test of the trail: the card comes as far as command number `reach`, and has a report of the fault. */
void qvk_test_reach(uint32_t command) { reach = command; }

static const GBuf *marked;
static VKAPI_ATTR void VKAPI_CALL mark(VkCommandBuffer c, VkPipelineStageFlagBits stage, VkBuffer b, VkDeviceSize at, uint32_t n) {
    (void)c, (void)b;
    bool there = stage == VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT ? n <= reach : n < reach;
    if (!marked) marked = gk_trail_marks();
    if (there) memcpy(marked->m.map + at, &n, sizeof n);
}
static VKAPI_ATTR VkResult VKAPI_CALL report(VkDevice d, VkDeviceFaultCountsEXT *c, VkDeviceFaultInfoEXT *i) {
    (void)d;
    c->addressInfoCount = c->vendorInfoCount = 1;
    if (!i) return VK_SUCCESS;
    strcpy(i->description, "an invented fault");
    i->pAddressInfos[0] = (VkDeviceFaultAddressInfoEXT){ VK_DEVICE_FAULT_ADDRESS_TYPE_READ_INVALID_EXT, 0xdead0000, 0x1000 };
    i->pVendorInfos[0] = (VkDeviceFaultVendorInfoEXT){ .description = "the unit for pictures", .vendorFaultCode = 7, .vendorFaultData = 8 };
    return VK_SUCCESS;
}

void gk_test_device(void) {
    if (nplan) submit = vk.QueueSubmit2, vk.QueueSubmit2 = losing;
    if (!reach || !g.trail) return;
    marked = NULL, g.trail |= TRAIL_MARKS | TRAIL_FAULTS;
    vk.CmdWriteBufferMarkerAMD = mark, vk.GetDeviceFaultInfoEXT = report;
}

/* A window that nobody sees, and a log that the test reads. */
static char said[20000];
static void hear(const char *text) {
    size_t at = strlen(said), n = strlen(text);
    if (at + n + 2 < sizeof said) memcpy(said + at, text, n), memcpy(said + at + n, "\n", 2);
}
const char *qvk_test_said(void) { return said; }
static void *loader(void *instance, const char *name) {
    void *p;
    PFN_vkGetInstanceProcAddr real = gk_loader();
    PFN_vkVoidFunction f = real ? real((VkInstance)instance, name) : NULL;
    memcpy(&p, &f, sizeof p);
    return p;
}
static const char *const *needs(uint32_t *n) {
    static const char *const list[] = { VK_KHR_SURFACE_EXTENSION_NAME, VK_EXT_HEADLESS_SURFACE_EXTENSION_NAME };
    *n = 2;
    return list;
}
static int surface(void *instance, uint64_t *out) {
    VkHeadlessSurfaceCreateInfoEXT i = { .sType = VK_STRUCTURE_TYPE_HEADLESS_SURFACE_CREATE_INFO_EXT };
    VkSurfaceKHR s = VK_NULL_HANDLE;
    if (!vk.CreateHeadlessSurfaceEXT || vk.CreateHeadlessSurfaceEXT((VkInstance)instance, &i, NULL, &s) != VK_SUCCESS) return -1;
    memcpy(out, &s, sizeof *out);
    return 0;
}
uint64_t qvk_test_hooks(void) {
    static const struct QvkHooks hooks = { loader, needs, surface, NULL, hear, hear };
    said[0] = 0;
    return (uint64_t)(uintptr_t)&hooks;
}
/* The card is not lost in truth, so what still runs there has to end before its memory goes. */
void gk_test_settle(void) {
    int *volatile nowhere = NULL;
    if (how == LOSE_CRASH) *nowhere = 0;
    while (how == LOSE_HANG) {
#ifdef _WIN32
        Sleep(100);
#else
        nanosleep(&(struct timespec){ 0, 100000000 }, NULL);
#endif
    }
    if (nplan) vk.DeviceWaitIdle(g.dev);
}

/* From now on the window has this size. The surface leaves it open, as on Wayland. */
static uint32_t window_w, window_h;
static void window_size(uint32_t *w, uint32_t *h) { *w = window_w, *h = window_h; }
void qvk_test_window(uint32_t w, uint32_t h) {
    window_w = w, window_h = h;
    g.hooks.drawable_size = window_size;
}

/* Writes a different number into every field of every struct that crosses the border. */

void qvk_test_fill(Config *c, Info *i, Stats *s, Loss *l, ImageDesc *d, RasterDesc *r, PassDesc *p, Geom *q, Instance *t) {
    *c = (Config){ .hooks = 1, .width = 2, .height = 3, .vsync = 4, .hdr = 5, .validate = 6, .device = -7, .frames = 8, .careful = 9, .dry = 10, .trail = 11 };
    *i = (Info){ .name = { 1 }, .driver = { 2 }, .vendor = 3, .device_type = 4, .driver_version = 5, .api_version = 6, .ray_query = 7, .position_fetch = 8, .swap_w = 9,
                 .swap_h = 10, .swap_hdr = 11, .hdr_offered = 12, .max_nits = 13, .memory_mb = 14, .validation = 15, .bc = 16, .subgroup = 17, .timestamps = 18, .devices = 19 };
    *s = (Stats){ .memory = 1, .peak = 12, .buffers = 2, .images = 3, .pipes = 4, .blases = 5, .tlases = 6, .allocations = 7, .garbage = 8, .validation = 9, .errors = 10,
                  .made = 11 };
    *l = (Loss){ .said = { [0] = 1, [127] = 2 }, .sent = 3, .done = 4, .told = 5, .timed = 6, .finished = 7, .begun = 8 };
    *d = (ImageDesc){ .w = 1, .h = 2, .d = 3, .mips = 4, .layers = 5, .format = 6, .usage = 7, .cube = 8, .array = 9 };
    *r = (RasterDesc){ .color_formats = { 1, 0, 0, 0, 0, 2 }, .colors = 3, .depth_format = 4, .topology = 5, .cull = 6, .front_cw = 7, .depth_test = 8, .depth_write = 9,
                       .depth_compare = 10, .blend = { 11, 0, 0, 0, 0, 12 }, .depth_bias = 13, .depth_bias_slope = 14, .wire = 15 };
    *p = (PassDesc){ .colors = { 1, 0, 0, 0, 0, 2 }, .ncolors = 3, .depth = 4, .clear = 5, .clear_depth = 6, .clear_color = { [0] = 7, [23] = 8 }, .x = 9, .y = 10, .w = 11, .h = 12 };
    *q = (Geom){ .vertex_addr = 1, .index_addr = 2, .stride = 3, .vertices = 4, .triangles = 5, .is_opaque = 6 };
    *t = (Instance){ .transform = { [0] = 1, [11] = 2 }, .custom_and_mask = 3, .sbt_and_flags = 4, .blas_addr = 5 };
}
