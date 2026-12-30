/* A trail for finding the command that a graphics card died in. It is written to the file that the environment variable QOOKED_TRAIL names,
 * or, on Windows, to debug\trail.txt beside the program if there is a folder debug. Without either of them nothing here does anything. Every line reaches the disk at once. Markers (VK_AMD_buffer_marker) tell how far the card came. */
#define _POSIX_C_SOURCE 200809L
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <io.h>
#else
#include <pthread.h>
#include <time.h>
#include <unistd.h>
#endif
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "qvk.h"

#define NAMES 16384
static FILE *out;
static struct Funcs real;
static GBuf marks;
static bool marking, faults, dead, dumped, testing;
static struct { uint32_t id; char text[56]; } names[NAMES];
static uint32_t crumb, frames, watch, allocs, last_done[MAX_SLOTS];
static uint64_t allocated;
static char pipe_names[512][56];
static uint32_t now_pipe[2];
static volatile double alive;
static double began, last_frame, spent;

static double now_ms(void) {
#ifdef _WIN32
    LARGE_INTEGER f, t;
    QueryPerformanceFrequency(&f), QueryPerformanceCounter(&t);
    return (double)t.QuadPart * 1000.0 / (double)f.QuadPart;
#else
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec * 1e3 + (double)t.tv_nsec * 1e-6;
#endif
}

bool trail_on(void) { return out != NULL; }
int trail_patience(void) { return !out ? 0 : testing ? 45 : 12; }

void trail(const char *fmt, ...) {
    if (!out) return;
    char line[1400];
    int n = snprintf(line, sizeof line, "%10.1f  ", now_ms() - began);
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(line + n, sizeof line - (size_t)n - 2, fmt, ap);
    va_end(ap);
    strcat(line, "\n");
    fputs(line, out);
    fflush(out);
}

static void to_disk(void) {
    if (!testing && !dead) return;
#ifdef _WIN32
    if (out) _commit(_fileno(out));
#else
    if (out) fsync(fileno(out));
#endif
}

static void dump(const char *why) {
    if (dumped || !out) return;
    dumped = true;
    trail("");
    trail("==== THE CARD GAVE UP: %s", why);
    trail("  last fault: %s", g.error);
    if (marking && marks.m.map) {
        volatile uint32_t *m = (volatile uint32_t *)marks.m.map;
        uint32_t low = UINT32_MAX, high = 0;
        for (uint32_t s = 0; s < g.nslots; s++) {
            uint32_t a = m[s * 2], b = m[s * 2 + 1];
            trail("  frame slot %u: begun up to %u (%s), finished up to %u (%s), sent as %llu", s, a, names[a % NAMES].id == a ? names[a % NAMES].text : "?", b,
                  names[b % NAMES].id == b ? names[b % NAMES].text : "?", (unsigned long long)g.slot[s].value);
            if (a != b && b < low) low = b;
            if (a != b && a > high) high = a;
        }
        if (low == UINT32_MAX) trail("  everything that was begun is finished: it died between two commands, or before the first of the next frame");
        else for (uint32_t i = low > 12 ? low - 12 : 0, n = 0; i <= high + 6 && n < 260; i++, n++)
            if (names[i % NAMES].id == i) trail("    %7u %-9s %s", i, i <= low ? "finished" : i <= high ? "BEGUN" : "waiting", names[i % NAMES].text);
    } else trail("  no markers on this card");
    if (faults && vk.GetDeviceFaultInfoEXT) {
        VkDeviceFaultCountsEXT c = { .sType = VK_STRUCTURE_TYPE_DEVICE_FAULT_COUNTS_EXT };
        VkResult r = vk.GetDeviceFaultInfoEXT(g.dev, &c, NULL);
        trail("  device fault: result %d, %u addresses, %u notes, %llu bytes of the maker", (int)r, c.addressInfoCount, c.vendorInfoCount, (unsigned long long)c.vendorBinarySize);
        VkDeviceFaultAddressInfoEXT a[16];
        VkDeviceFaultVendorInfoEXT v[16];
        VkDeviceFaultInfoEXT i = { .sType = VK_STRUCTURE_TYPE_DEVICE_FAULT_INFO_EXT, .pAddressInfos = a, .pVendorInfos = v };
        if (c.addressInfoCount > 16) c.addressInfoCount = 16;
        if (c.vendorInfoCount > 16) c.vendorInfoCount = 16;
        c.vendorBinarySize = 0;
        if (r == VK_SUCCESS) {
            r = vk.GetDeviceFaultInfoEXT(g.dev, &c, &i);
            trail("  description: %.250s (result %d)", i.description, (int)r);
            for (uint32_t k = 0; k < c.addressInfoCount; k++)
                trail("    address %llx, kind %d, precision %llx", (unsigned long long)a[k].reportedAddress, (int)a[k].addressType, (unsigned long long)a[k].addressPrecision);
            for (uint32_t k = 0; k < c.vendorInfoCount; k++) trail("    %.250s: code %llx data %llx", v[k].description, (unsigned long long)v[k].vendorFaultCode, (unsigned long long)v[k].vendorFaultData);
        }
    } else trail("  no fault reports on this card");
    trail("  memory: %llu MB in %u blocks", (unsigned long long)(allocated >> 20), allocs);
    trail("====");
    to_disk();
}

void trail_dead(const char *why) { dead = true; dump(why); }

/* Ends the program when no picture has been finished for 40 seconds, so that the next test can begin. */
#ifdef _WIN32
static DWORD WINAPI guard(void *x) {
#else
static void *guard(void *x) {
#endif
    (void)x;
    for (;;) {
#ifdef _WIN32
        Sleep(500);
#else
        struct timespec t = { 0, 500000000 };
        nanosleep(&t, NULL);
#endif
        double since = now_ms() - alive;
        if (alive > 0 && since > 40000) {
            dump("no picture for 40 seconds");
            trail("the program is ended by its guard");
            to_disk();
#ifdef _WIN32
            TerminateProcess(GetCurrentProcess(), 77);
#else
            _exit(77);
#endif
        }
    }
    return 0;
}

void trail_open(void) {
    if (out) return;
    const char *name = getenv("QOOKED_TRAIL");
    testing = name && *name;
#ifdef _WIN32
    static char path[1100];
    if (!testing) {
        DWORD n = GetModuleFileNameA(NULL, path, 1000);
        while (n && path[n - 1] != '\\') n--;
        if (!n) return;
        strcpy(path + n, "debug");
        if (GetFileAttributesA(path) == INVALID_FILE_ATTRIBUTES) return;
        strcpy(path + n, "debug\\trail.txt");
        name = path;
    }
#endif
    if (!name || !*name) return;
    out = fopen(name, "ab");
    if (!out) return;
    began = now_ms();
    trail("---- a trail begins");
    if (!testing) return;
#ifdef _WIN32
    CreateThread(NULL, 0, guard, NULL, 0, NULL);
#else
    pthread_t t;
    pthread_create(&t, NULL, guard, NULL);
#endif
}

/* The commands --------------------------------------------------------------------------------- */

static void a(VkCommandBuffer c, const char *fmt, ...) {
    uint32_t id = ++crumb;
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(names[id % NAMES].text, sizeof names[0].text, fmt, ap);
    va_end(ap);
    names[id % NAMES].id = id;
    if (marking) real.CmdWriteBufferMarkerAMD(c, VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, marks.h, g.cur * 8, id);
}
static void z(VkCommandBuffer c) {
    if (marking) real.CmdWriteBufferMarkerAMD(c, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, marks.h, g.cur * 8 + 4, crumb);
}
static const char *pn(bool raster) { uint32_t p = now_pipe[raster]; return p < 512 && pipe_names[p][0] ? pipe_names[p] : "?"; }
void trail_bound(uint32_t pipe, bool raster) { now_pipe[raster] = pipe; }

static VKAPI_ATTR void VKAPI_CALL my_CmdDispatch(VkCommandBuffer c, uint32_t x, uint32_t y, uint32_t w) { a(c, "%.34s %ux%ux%u", pn(false), x, y, w); real.CmdDispatch(c, x, y, w); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdDispatchIndirect(VkCommandBuffer c, VkBuffer b, VkDeviceSize o) { a(c, "%.40s indirect", pn(false)); real.CmdDispatchIndirect(c, b, o); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdDraw(VkCommandBuffer c, uint32_t n, uint32_t i, uint32_t f, uint32_t fi) { a(c, "draw %.30s n %u from %u", pn(true), n, f); real.CmdDraw(c, n, i, f, fi); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdDrawIndexed(VkCommandBuffer c, uint32_t n, uint32_t i, uint32_t f, int32_t v, uint32_t fi) { a(c, "draw %.26s n %u at %u", pn(true), n, f); real.CmdDrawIndexed(c, n, i, f, v, fi); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdDrawIndexedIndirect(VkCommandBuffer c, VkBuffer b, VkDeviceSize o, uint32_t n, uint32_t s) { a(c, "draw indirect %.26s n %u", pn(true), n); real.CmdDrawIndexedIndirect(c, b, o, n, s); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdCopyBuffer(VkCommandBuffer c, VkBuffer s, VkBuffer d, uint32_t n, const VkBufferCopy *r) { a(c, "copy buffer %llu", (unsigned long long)r->size); real.CmdCopyBuffer(c, s, d, n, r); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdFillBuffer(VkCommandBuffer c, VkBuffer b, VkDeviceSize o, VkDeviceSize n, uint32_t v) { a(c, "fill buffer %llu", (unsigned long long)n); real.CmdFillBuffer(c, b, o, n, v); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdCopyBufferToImage(VkCommandBuffer c, VkBuffer b, VkImage i, VkImageLayout l, uint32_t n, const VkBufferImageCopy *r) { a(c, "copy buffer to image %ux%u", r->imageExtent.width, r->imageExtent.height); real.CmdCopyBufferToImage(c, b, i, l, n, r); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdCopyImageToBuffer(VkCommandBuffer c, VkImage i, VkImageLayout l, VkBuffer b, uint32_t n, const VkBufferImageCopy *r) { a(c, "copy image to buffer %ux%u", r->imageExtent.width, r->imageExtent.height); real.CmdCopyImageToBuffer(c, i, l, b, n, r); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdCopyImage(VkCommandBuffer c, VkImage s, VkImageLayout sl, VkImage d, VkImageLayout dl, uint32_t n, const VkImageCopy *r) { a(c, "COPY IMAGE %ux%u regions %u", r->extent.width, r->extent.height, n); real.CmdCopyImage(c, s, sl, d, dl, n, r); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdBlitImage(VkCommandBuffer c, VkImage s, VkImageLayout sl, VkImage d, VkImageLayout dl, uint32_t n, const VkImageBlit *r, VkFilter f) { a(c, "blit to %dx%d", r->dstOffsets[1].x, r->dstOffsets[1].y); real.CmdBlitImage(c, s, sl, d, dl, n, r, f); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdClearColorImage(VkCommandBuffer c, VkImage i, VkImageLayout l, const VkClearColorValue *v, uint32_t n, const VkImageSubresourceRange *r) { a(c, "clear image"); real.CmdClearColorImage(c, i, l, v, n, r); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdClearDepthStencilImage(VkCommandBuffer c, VkImage i, VkImageLayout l, const VkClearDepthStencilValue *v, uint32_t n, const VkImageSubresourceRange *r) { a(c, "clear depth image"); real.CmdClearDepthStencilImage(c, i, l, v, n, r); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdBeginRendering(VkCommandBuffer c, const VkRenderingInfo *r) { a(c, "pass begins %ux%u targets %u%s", r->renderArea.extent.width, r->renderArea.extent.height, r->colorAttachmentCount, r->pDepthAttachment ? " and depth" : ""); real.CmdBeginRendering(c, r); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdEndRendering(VkCommandBuffer c) { a(c, "pass ends"); real.CmdEndRendering(c); z(c); }
static VKAPI_ATTR void VKAPI_CALL my_CmdBuildAccelerationStructuresKHR(VkCommandBuffer c, uint32_t n, const VkAccelerationStructureBuildGeometryInfoKHR *i, const VkAccelerationStructureBuildRangeInfoKHR *const *r) { a(c, "build ray structure, kind %d", (int)i->type); real.CmdBuildAccelerationStructuresKHR(c, n, i, r); z(c); }
static VKAPI_ATTR VkResult VKAPI_CALL my_AllocateMemory(VkDevice d, const VkMemoryAllocateInfo *i, const VkAllocationCallbacks *p, VkDeviceMemory *m) {
    double t = now_ms();
    VkResult r = real.AllocateMemory(d, i, p, m);
    if (r == VK_SUCCESS) allocs++, allocated += i->allocationSize;
    trail("memory: %.1f MB of type %u: %s, %.1f ms (now %llu MB)", (double)i->allocationSize / 1048576.0, i->memoryTypeIndex, r == VK_SUCCESS ? "ok" : gk_result(r) ? gk_result(r) : "failed", now_ms() - t, (unsigned long long)(allocated >> 20));
    return r;
}

/* After the device was made: which memory it has, and our own commands around the driver's. */
void trail_device(bool with_marks, bool with_faults) {
    if (!out) return;
    dumped = dead = marking = false;
    faults = with_faults;
    memset(&marks, 0, sizeof marks);
    memset(last_done, 0, sizeof last_done);
    allocs = 0, allocated = 0;
    trail("card: %s, vendor %x, driver %s (%x), Vulkan %u.%u.%u, type %u", (const char *)g.info.name, g.info.vendor, (const char *)g.info.driver, g.info.driver_version,
          VK_API_VERSION_MAJOR(g.info.api_version), VK_API_VERSION_MINOR(g.info.api_version), VK_API_VERSION_PATCH(g.info.api_version), g.info.device_type);
    for (uint32_t i = 0; i < g.mem.memoryHeapCount; i++) trail("heap %u: %llu MB, flags %x", i, (unsigned long long)(g.mem.memoryHeaps[i].size >> 20), g.mem.memoryHeaps[i].flags);
    for (uint32_t i = 0; i < g.mem.memoryTypeCount; i++) trail("memory type %u: heap %u, flags %x", i, g.mem.memoryTypes[i].heapIndex, g.mem.memoryTypes[i].propertyFlags);
    trail("rays %d, markers %d, fault reports %d, largest allocation %llu MB, subgroup %u", g.rt, with_marks, with_faults, (unsigned long long)(g.max_buffer >> 20), g.info.subgroup);
    real = vk;
#define W(n) vk.n = my_##n;
    W(CmdDispatch) W(CmdDispatchIndirect) W(CmdDraw) W(CmdDrawIndexed) W(CmdDrawIndexedIndirect) W(CmdCopyBuffer) W(CmdFillBuffer) W(CmdCopyBufferToImage) W(CmdCopyImageToBuffer)
    W(CmdCopyImage) W(CmdBlitImage) W(CmdClearColorImage) W(CmdClearDepthStencilImage) W(CmdBeginRendering) W(CmdEndRendering) W(AllocateMemory)
    if (vk.CmdBuildAccelerationStructuresKHR) { W(CmdBuildAccelerationStructuresKHR) }
#undef W
    if (with_marks && vk.CmdWriteBufferMarkerAMD && gk_gbuf(256, KIND_READBACK, 0, &marks)) {
        memset(marks.m.map, 0, 256);
        marking = true;
    }
    to_disk();
}

void trail_quit(void) {
    if (!out) return;
    trail("the card is closed");
    if (marks.h) gk_trash_buf(&marks);
    marking = false;
}

/* "pipe 12 name" gives a pipeline its name, "gun ..." makes the next pictures be told one by one. */
bool trail_label(const uint8_t *text, size_t n) {
    if (!out) return false;
    char t[256];
    snprintf(t, sizeof t, "%.*s", (int)(n < 250 ? n : 250), (const char *)text);
    unsigned p;
    int at = 0;
    if (sscanf(t, "pipe %u %n", &p, &at) == 1 && at && p < 512) { snprintf(pipe_names[p], sizeof pipe_names[p], "%s", t + at); return true; }
    if (!strncmp(t, "gun", 3)) watch = 40;
    trail("%s", t);
    if (watch) to_disk();
    return true;
}

void trail_frame(void) {
    if (!out) return;
    double t = now_ms(), ms = last_frame ? t - last_frame : 0;
    last_frame = t, alive = t;
    frames++, spent += ms;
    double card = 0;
    char marks_text[400] = "";
    for (uint32_t i = 0, k = 0; i < g.nms; i++) { card += g.ms[i]; k += (uint32_t)snprintf(marks_text + k, sizeof marks_text - k, " %u:%.1f", g.ms_names[i], g.ms[i]); if (k > 360) break; }
    if (watch || ms > 250) {
        trail("picture %u: %.1f ms, card %.1f ms (%s ), commands up to %u", frames, ms, card, marks_text, crumb);
        if (watch) watch--, to_disk();
    }
    if (frames % 60 == 0) { trail("60 pictures: %.1f ms each, card %.1f ms, memory %llu MB", spent / 60, card, (unsigned long long)(allocated >> 20)); spent = 0; }
}
