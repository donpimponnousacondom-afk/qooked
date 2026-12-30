/* The trail (-trail): which command the card was busy with when it gave up, and what its driver has to say about that. For hunting such faults.
 *
 * Every command gets a number and two markers, which the card itself writes into memory that we can read: when it begins with the command and
 * when it is done (VK_AMD_buffer_marker, which Mesa's drivers have too; NVIDIA's has checkpoints instead). After a loss the log gets the
 * commands around the place, and the driver's own report (VK_EXT_device_fault).
 *
 * All of that is in functions that take the place of Vulkan's in the table `vk`. Without the option nobody puts them there. */
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "qvk.h"

#define RING 16384 /* commands, more than there are in the pictures under way */
#define SHOWN 120  /* so many of them go into the log at most */
#define PIPES 256

typedef struct { uint32_t id; char text[60]; } Command;
static Command *ring;
static struct Funcs real;
static GBuf marks; /* for each slot the last command that has begun, and the last that is done */
static struct { uint64_t job; uint32_t id; } opened[MAX_SLOTS]; /* the first command of the last job of each slot */
static uint32_t id, bound[2];
static char pipe_names[PIPES][48];
static uint64_t memory;
static double last, since, spent, slowest;
static uint32_t pictures;

static const char *pipe_name(bool raster) { return bound[raster] < PIPES && pipe_names[bound[raster]][0] ? pipe_names[bound[raster]] : "a pipeline of the window"; }
static const char *command(uint32_t n) { return ring[n % RING].id == n ? ring[n % RING].text : "too long ago"; }

/* The commands ------------------------------------------------------------------------------------- */

static void begins(VkCommandBuffer c, const char *fmt, ...) __attribute__((format(printf, 2, 3)));
static void begins(VkCommandBuffer c, const char *fmt, ...) {
    Command *to = &ring[++id % RING];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(to->text, sizeof to->text, fmt, ap);
    va_end(ap);
    to->id = id;
    if (opened[g.cur].job != g.sent + 1) opened[g.cur].job = g.sent + 1, opened[g.cur].id = id;
    if (g.trail & TRAIL_MARKS) real.CmdWriteBufferMarkerAMD(c, VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, marks.h, g.cur * 8, id);
    if (g.trail & TRAIL_POINTS) real.CmdSetCheckpointNV(c, (void *)(uintptr_t)id);
}
static void ends(VkCommandBuffer c) {
    if (g.trail & TRAIL_MARKS) real.CmdWriteBufferMarkerAMD(c, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, marks.h, g.cur * 8 + 4, id);
}

#define COMMAND(name, params, args, ...) \
    static VKAPI_ATTR void VKAPI_CALL t_##name params { begins(c, __VA_ARGS__); real.name args; ends(c); }

COMMAND(CmdDispatch, (VkCommandBuffer c, uint32_t x, uint32_t y, uint32_t w), (c, x, y, w), "%.40s %ux%ux%u", pipe_name(false), x, y, w)
COMMAND(CmdDispatchIndirect, (VkCommandBuffer c, VkBuffer b, VkDeviceSize at), (c, b, at), "%.40s, indirect", pipe_name(false))
COMMAND(CmdDraw, (VkCommandBuffer c, uint32_t n, uint32_t i, uint32_t from, uint32_t fi), (c, n, i, from, fi), "draw %.32s, %u from %u", pipe_name(true), n, from)
COMMAND(CmdDrawIndexed, (VkCommandBuffer c, uint32_t n, uint32_t i, uint32_t from, int32_t v, uint32_t fi), (c, n, i, from, v, fi), "draw %.32s, %u from %u", pipe_name(true), n, from)
COMMAND(CmdDrawIndexedIndirect, (VkCommandBuffer c, VkBuffer b, VkDeviceSize at, uint32_t n, uint32_t s), (c, b, at, n, s), "draw %.32s, %u indirect", pipe_name(true), n)
COMMAND(CmdCopyBuffer, (VkCommandBuffer c, VkBuffer s, VkBuffer d, uint32_t n, const VkBufferCopy *r), (c, s, d, n, r), "copy %llu bytes", (unsigned long long)r->size)
COMMAND(CmdFillBuffer, (VkCommandBuffer c, VkBuffer b, VkDeviceSize at, VkDeviceSize n, uint32_t v), (c, b, at, n, v), "fill %llu bytes", (unsigned long long)n)
COMMAND(CmdCopyBufferToImage, (VkCommandBuffer c, VkBuffer b, VkImage i, VkImageLayout l, uint32_t n, const VkBufferImageCopy *r), (c, b, i, l, n, r),
        "copy to an image, %ux%u", r->imageExtent.width, r->imageExtent.height)
COMMAND(CmdCopyImageToBuffer, (VkCommandBuffer c, VkImage i, VkImageLayout l, VkBuffer b, uint32_t n, const VkBufferImageCopy *r), (c, i, l, b, n, r),
        "copy from an image, %ux%u", r->imageExtent.width, r->imageExtent.height)
COMMAND(CmdCopyImage, (VkCommandBuffer c, VkImage s, VkImageLayout sl, VkImage d, VkImageLayout dl, uint32_t n, const VkImageCopy *r), (c, s, sl, d, dl, n, r),
        "copy an image, %ux%u, %u parts", r->extent.width, r->extent.height, n)
COMMAND(CmdBlitImage, (VkCommandBuffer c, VkImage s, VkImageLayout sl, VkImage d, VkImageLayout dl, uint32_t n, const VkImageBlit *r, VkFilter f), (c, s, sl, d, dl, n, r, f),
        "scale an image to %dx%d", r->dstOffsets[1].x, r->dstOffsets[1].y)
COMMAND(CmdClearColorImage, (VkCommandBuffer c, VkImage i, VkImageLayout l, const VkClearColorValue *v, uint32_t n, const VkImageSubresourceRange *r), (c, i, l, v, n, r), "clear an image")
COMMAND(CmdClearDepthStencilImage, (VkCommandBuffer c, VkImage i, VkImageLayout l, const VkClearDepthStencilValue *v, uint32_t n, const VkImageSubresourceRange *r), (c, i, l, v, n, r),
        "clear a depth image")
COMMAND(CmdBeginRendering, (VkCommandBuffer c, const VkRenderingInfo *r), (c, r), "a pass begins, %ux%u, %u colours%s", r->renderArea.extent.width, r->renderArea.extent.height,
        r->colorAttachmentCount, r->pDepthAttachment ? " and depth" : "")
COMMAND(CmdEndRendering, (VkCommandBuffer c), (c), "the pass ends")
COMMAND(CmdBuildAccelerationStructuresKHR,
        (VkCommandBuffer c, uint32_t n, const VkAccelerationStructureBuildGeometryInfoKHR *i, const VkAccelerationStructureBuildRangeInfoKHR *const *r), (c, n, i, r),
        "build a ray structure of %s", i->type == VK_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR ? "things" : "triangles")

static VKAPI_ATTR void VKAPI_CALL t_CmdBindPipeline(VkCommandBuffer c, VkPipelineBindPoint at, VkPipeline p) {
    bound[at == VK_PIPELINE_BIND_POINT_GRAPHICS] = gk_pipe_number(p);
    real.CmdBindPipeline(c, at, p);
}

static VKAPI_ATTR VkResult VKAPI_CALL t_AllocateMemory(VkDevice d, const VkMemoryAllocateInfo *i, const VkAllocationCallbacks *a, VkDeviceMemory *m) {
    double t = gk_now_ms();
    VkResult r = real.AllocateMemory(d, i, a, m);
    if (r == VK_SUCCESS) memory += i->allocationSize;
    gk_note("trail: %.1f MB of memory type %u, VkResult %d, %.1f ms; %llu MB so far", (double)i->allocationSize / 1048576.0, i->memoryTypeIndex, (int)r, gk_now_ms() - t,
            (unsigned long long)(memory >> 20));
    return r;
}

/* Every ten seconds, and when a picture has taken very long. */
static VKAPI_ATTR VkResult VKAPI_CALL t_QueueSubmit2(VkQueue q, uint32_t n, const VkSubmitInfo2 *s, VkFence f) {
    double t = gk_now_ms(), ms = last > 0 ? t - last : 0, card = 0;
    if (n > 1) { /* with the picture for the window */
        last = t, spent += ms, pictures++;
        if (ms > slowest) slowest = ms;
        for (uint32_t i = 0; i < g.nms; i++) card += (double)g.ms[i];
        if (ms > 250) gk_note("trail: a picture after %.0f ms, the card worked %.1f ms on the last one it told of; commands up to %u", ms, card, id);
        if (t - since > 10000) {
            gk_note("trail: %u pictures, %.1f ms each and %.0f at most, card %.1f ms, commands up to %u", pictures, spent / pictures, slowest, card, id);
            since = t, spent = slowest = 0, pictures = 0;
        }
    }
    return real.QueueSubmit2(q, n, s, f);
}

/* The beginning, the end, and what is left of it ---------------------------------------------------- */

void qvk_pipe_name(uint32_t pipe, const uint8_t *name, size_t n) {
    if (g.trail && pipe < PIPES) snprintf(pipe_names[pipe], sizeof pipe_names[0], "%.*s", (int)(n < 47 ? n : 47), (const char *)name);
}

/* g.trail says what the driver offers for this. */
void gk_trail_begin(void) {
    if (!g.trail) return;
    if (!ring) ring = calloc(RING, sizeof *ring);
    if (!ring) { g.trail = 0; return; }
    memory = 0, last = spent = slowest = 0, pictures = 0, since = gk_now_ms();
    memset(&marks, 0, sizeof marks);
    memset(opened, 0, sizeof opened);
    real = vk;
#define T(n) vk.n = t_##n;
    T(CmdDispatch) T(CmdDispatchIndirect) T(CmdDraw) T(CmdDrawIndexed) T(CmdDrawIndexedIndirect) T(CmdCopyBuffer) T(CmdFillBuffer) T(CmdCopyBufferToImage) T(CmdCopyImageToBuffer)
    T(CmdCopyImage) T(CmdBlitImage) T(CmdClearColorImage) T(CmdClearDepthStencilImage) T(CmdBeginRendering) T(CmdEndRendering) T(CmdBindPipeline) T(AllocateMemory) T(QueueSubmit2)
    if (vk.CmdBuildAccelerationStructuresKHR) { T(CmdBuildAccelerationStructuresKHR) }
#undef T
    if ((g.trail & TRAIL_MARKS) && (!vk.CmdWriteBufferMarkerAMD || !gk_gbuf(256, KIND_MARKS, 0, &marks))) g.trail &= ~TRAIL_MARKS;
    if (!vk.CmdSetCheckpointNV || !vk.GetQueueCheckpointDataNV) g.trail &= ~TRAIL_POINTS;
    if (!vk.GetDeviceFaultInfoEXT) g.trail &= ~TRAIL_FAULTS;
    if (marks.m.map) memset(marks.m.map, 0, 256);
    gk_note("trail: the driver has %s and %s", g.trail & TRAIL_STRAIGHT ? "markers for every command, past its caches," : g.trail & TRAIL_MARKS ? "markers for every command" : g.trail & TRAIL_POINTS ? "checkpoints for every command" : "no markers",
            g.trail & TRAIL_FAULTS ? "reports of faults" : "no reports of faults");
}

const GBuf *gk_trail_marks(void) { return &marks; }

void gk_trail_end(void) {
    if (marks.h) gk_trash_buf(&marks);
}

static void around(uint32_t done, uint32_t begun) {
    uint32_t from = done > 12 ? done - 12 : 1, to = begun + 6;
    if (to - from > SHOWN) to = from + SHOWN;
    for (uint32_t i = from; i <= to; i++)
        if (ring[i % RING].id == i) gk_note("trail: %8u %-7s %s", i, i <= done ? "done" : i <= begun ? "BEGUN" : "waits", ring[i % RING].text);
}

static void show_marks(void) {
    const volatile uint32_t *m = (const volatile uint32_t *)(const void *)marks.m.map;
    uint32_t done = UINT32_MAX, begun = 0;
    for (uint32_t s = 0; s < g.nslots; s++) {
        uint32_t a = m[s * 2], z = m[s * 2 + 1];
        gk_note("trail: slot %u, sent as job %llu: begun up to %u (%s), done up to %u (%s)", s, (unsigned long long)g.slot[s].value, a, command(a), z, command(z));
        if (a == z) continue;
        if (z < opened[s].id) z = opened[s].id - 1; /* the job of before that one is done, and no command of this one */
        if (z < done) done = z;
        if (a > begun) begun = a;
    }
    if (begun) around(done, begun);
    else gk_note("trail: all that was begun is done: the card died between two commands, or somewhere else");
}

/* The same for NVIDIA: the last checkpoint that each stage has passed. It stands before its command, so only what comes before it is done. */
static void show_points(void) {
    VkCheckpointDataNV p[32];
    uint32_t n = 32, done = UINT32_MAX, begun = 0;
    for (uint32_t i = 0; i < n; i++) p[i] = (VkCheckpointDataNV){ .sType = VK_STRUCTURE_TYPE_CHECKPOINT_DATA_NV };
    vk.GetQueueCheckpointDataNV(g.queue, &n, p);
    for (uint32_t i = 0; i < n; i++) {
        uint32_t at = (uint32_t)(uintptr_t)p[i].pCheckpointMarker;
        gk_note("trail: stage %x came to %u (%s)", (unsigned)p[i].stage, at, command(at));
        if (at && at - 1 < done) done = at - 1;
        if (at > begun) begun = at;
    }
    if (begun) around(done, begun);
}

static void show_faults(void) {
    VkDeviceFaultCountsEXT c = { .sType = VK_STRUCTURE_TYPE_DEVICE_FAULT_COUNTS_EXT };
    VkDeviceFaultAddressInfoEXT a[16];
    VkDeviceFaultVendorInfoEXT v[16];
    VkDeviceFaultInfoEXT i = { .sType = VK_STRUCTURE_TYPE_DEVICE_FAULT_INFO_EXT, .pAddressInfos = a, .pVendorInfos = v };
    static const char *kinds[] = { "no address,", "a bad read at", "a bad write at", "a bad jump to", "an instruction at", "a bad instruction at", "the instruction at" };
    VkResult r = vk.GetDeviceFaultInfoEXT(g.dev, &c, NULL);
    if (r == VK_SUCCESS || r == VK_INCOMPLETE) {
        if (c.addressInfoCount > 16) c.addressInfoCount = 16;
        if (c.vendorInfoCount > 16) c.vendorInfoCount = 16;
        c.vendorBinarySize = 0;
        r = vk.GetDeviceFaultInfoEXT(g.dev, &c, &i);
    }
    if (r != VK_SUCCESS && r != VK_INCOMPLETE) { gk_note("trail: the driver reports no fault (VkResult %d)", (int)r); return; }
    gk_note("trail: the driver says: %.250s", i.description);
    for (uint32_t k = 0; k < c.addressInfoCount; k++)
        gk_note("trail:   %s %llx, give or take %llx", (unsigned)a[k].addressType < 7 ? kinds[a[k].addressType] : "an address,", (unsigned long long)a[k].reportedAddress,
                (unsigned long long)a[k].addressPrecision);
    for (uint32_t k = 0; k < c.vendorInfoCount; k++)
        gk_note("trail:   %.250s: code %llx, data %llx", v[k].description, (unsigned long long)v[k].vendorFaultCode, (unsigned long long)v[k].vendorFaultData);
}

void gk_trail_dump(void) {
    if (!g.trail) return;
    if (g.trail & TRAIL_MARKS) show_marks();
    if (g.trail & TRAIL_POINTS) show_points();
    if (g.trail & TRAIL_FAULTS) show_faults();
    gk_note("trail: commands up to %u, %llu MB of memory", id, (unsigned long long)(memory >> 20));
}
