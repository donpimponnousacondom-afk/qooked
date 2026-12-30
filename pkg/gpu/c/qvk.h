/* Inside of pkg/gpu. The contract is ../src/gpu.blood; qvk_* functions are the ones it names, gk_* are shared between files.
 *
 * All work is one stream: commands go into the command buffer of the current slot, which opens by itself. A slot is one
 * frame in flight; frame_end sends it and moves to the next. A timeline semaphore counts what was sent, and everything that
 * is freed waits in the garbage list until the GPU has passed that count. */
#ifndef QVK_H
#define QVK_H
#define VK_NO_PROTOTYPES
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <vulkan/vulkan_core.h>
#include "qvk_hooks.h"
#include "qvk_abi.h"

#define MAX_SLOTS 3
#define MAX_IMAGES 8192
#define MAX_TLAS 16
#define MAX_PUSH 128
#define MAX_MARKS 60
#define MAX_COLORS 6
#define MAX_XFER 64
#define MAX_SWAP 16
#define PUSH_STAGES (VK_SHADER_STAGE_COMPUTE_BIT | VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT)

/* Functions that need no instance, an instance, a device. */
#define QVK_GLOBAL(X) X(CreateInstance) X(EnumerateInstanceExtensionProperties) X(EnumerateInstanceLayerProperties)
#define QVK_INSTANCE(X) \
    X(DestroyInstance) X(EnumeratePhysicalDevices) X(GetPhysicalDeviceProperties2) X(GetPhysicalDeviceFeatures2) \
    X(GetPhysicalDeviceMemoryProperties) X(GetPhysicalDeviceQueueFamilyProperties) X(GetPhysicalDeviceFormatProperties) \
    X(GetPhysicalDeviceImageFormatProperties) X(EnumerateDeviceExtensionProperties) X(CreateDevice) X(GetDeviceProcAddr)
#define QVK_INSTANCE_OPT(X) \
    X(CreateDebugUtilsMessengerEXT) X(DestroyDebugUtilsMessengerEXT) X(CreateHeadlessSurfaceEXT) X(DestroySurfaceKHR) \
    X(GetPhysicalDeviceSurfaceSupportKHR) X(GetPhysicalDeviceSurfaceCapabilitiesKHR) X(GetPhysicalDeviceSurfaceFormatsKHR) \
    X(GetPhysicalDeviceSurfacePresentModesKHR)
#define QVK_DEVICE(X) \
    X(DestroyDevice) X(GetDeviceQueue) X(DeviceWaitIdle) X(QueueSubmit2) X(CreateSemaphore) X(DestroySemaphore) X(WaitSemaphores) \
    X(GetSemaphoreCounterValue) X(CreateCommandPool) X(DestroyCommandPool) X(ResetCommandPool) X(AllocateCommandBuffers) \
    X(BeginCommandBuffer) X(EndCommandBuffer) X(AllocateMemory) X(FreeMemory) X(MapMemory) X(CreateBuffer) X(DestroyBuffer) \
    X(GetBufferMemoryRequirements) X(BindBufferMemory) X(GetBufferDeviceAddress) X(CreateImage) X(DestroyImage) \
    X(GetImageMemoryRequirements) X(BindImageMemory) X(CreateImageView) X(DestroyImageView) X(CreateSampler) X(DestroySampler) \
    X(CreateDescriptorSetLayout) X(DestroyDescriptorSetLayout) X(CreateDescriptorPool) X(DestroyDescriptorPool) \
    X(AllocateDescriptorSets) X(UpdateDescriptorSets) X(CreatePipelineLayout) X(DestroyPipelineLayout) X(CreatePipelineCache) \
    X(DestroyPipelineCache) X(GetPipelineCacheData) X(CreateShaderModule) X(DestroyShaderModule) X(CreateComputePipelines) \
    X(CreateGraphicsPipelines) X(DestroyPipeline) X(CreateQueryPool) X(DestroyQueryPool) X(ResetQueryPool) X(GetQueryPoolResults) \
    X(CmdPipelineBarrier2) X(CmdBindDescriptorSets) X(CmdPushConstants) X(CmdBindPipeline) X(CmdDispatch) X(CmdDispatchIndirect) \
    X(CmdCopyBuffer) X(CmdFillBuffer) X(CmdCopyBufferToImage) X(CmdCopyImageToBuffer) X(CmdCopyImage) X(CmdBlitImage) \
    X(CmdClearColorImage) X(CmdClearDepthStencilImage) X(CmdBeginRendering) X(CmdEndRendering) X(CmdSetViewport) X(CmdSetScissor) \
    X(CmdBindIndexBuffer) X(CmdDraw) X(CmdDrawIndexed) X(CmdDrawIndexedIndirect) X(CmdWriteTimestamp2)
#define QVK_DEVICE_OPT(X) \
    X(CreateSwapchainKHR) X(DestroySwapchainKHR) X(GetSwapchainImagesKHR) X(AcquireNextImageKHR) X(QueuePresentKHR) \
    X(SetHdrMetadataEXT) X(CmdInsertDebugUtilsLabelEXT) X(CreateAccelerationStructureKHR) X(DestroyAccelerationStructureKHR) \
    X(GetAccelerationStructureBuildSizesKHR) X(GetAccelerationStructureDeviceAddressKHR) X(CmdBuildAccelerationStructuresKHR) \
    X(CmdCopyAccelerationStructureKHR) X(CmdWriteAccelerationStructuresPropertiesKHR) \
    X(GetPipelineExecutablePropertiesKHR) X(GetPipelineExecutableStatisticsKHR) X(CmdWriteBufferMarkerAMD) X(CmdSetCheckpointNV) \
    X(GetQueueCheckpointDataNV) X(GetDeviceFaultInfoEXT)

struct Funcs {
#define X(n) PFN_vk##n n;
    QVK_GLOBAL(X) QVK_INSTANCE(X) QVK_INSTANCE_OPT(X) QVK_DEVICE(X) QVK_DEVICE_OPT(X)
#undef X
};
extern struct Funcs vk;

/* A piece of a memory block. */
typedef struct { uint32_t block; uint64_t at, size; VkDeviceMemory mem; char *map; } Mem;
/* A Vulkan buffer with its memory and address. */
typedef struct { VkBuffer h; Mem m; uint64_t size, addr; } GBuf;
/* Memory handed out from the front, all at once free again when its slot is. */
typedef struct { GBuf b; uint64_t at, spilled; } Ring;

typedef struct { GBuf b; uint32_t kind; bool live; } Buf;
typedef struct {
    VkImage h;
    VkImageView sampled, storage, target;
    Mem m;
    ImageDesc d;
    VkFormat f;
    uint32_t bytes, block; /* of a texel, or of a compressed block of block x block texels */
    uint32_t parent, mip;  /* a view made by img_view: its image and mip */
    bool live;
} Img;
typedef struct {
    VkPipeline h;
    VkResult made;             /* what came of it */
    bool raster, live, waits;  /* waits: a helper thread still translates it */
} Pipe;
typedef struct {
    VkAccelerationStructureKHR h;
    GBuf b;
    uint64_t addr, scratch_build, scratch_update, batch;
    uint32_t flags, ngeom, *tris;
    bool live, built, compact;
} Blas;
typedef struct { VkAccelerationStructureKHR h; GBuf b; uint64_t scratch; uint32_t max; bool live; } Tlas;

typedef enum { G_BUF, G_IMAGE, G_VIEW, G_PIPE, G_ACCEL, G_IMG_SLOT, G_TLAS_SLOT } GarbageKind;
typedef struct { GarbageKind kind; uint64_t when, h; Mem m; } Garbage;

typedef struct {
    VkCommandPool pool;
    VkCommandBuffer cmd, show; /* the frame, and its copy to the window */
    uint64_t value;            /* what the timeline reads when the GPU is done with this slot; 0: nothing of it is under way */
    VkSemaphore acquired;
    Ring up, scratch;
    VkQueryPool queries;
    uint32_t nmarks, names[MAX_MARKS];
    bool open, timed;
} Slot;

typedef struct { uint64_t id, lo, hi; bool write; } Xfer;

/* What the driver offers for the trail. STRAIGHT: memory that the card writes to past its caches, which nobody empties when it hangs. */
enum { TRAIL_ON = 1, TRAIL_MARKS = 2, TRAIL_POINTS = 4, TRAIL_FAULTS = 8, TRAIL_STRAIGHT = 16 };
enum { KIND_MARKS = KIND_NEAR + 1 }; /* one more kind of buffer, for the markers */

struct Gpu {
    uint32_t trail; /* TRAIL_*, 0 without -trail */
    bool up, lost, careful, validating, debug_utils, rt, posfetch, hdr_meta, bc, dry, stats;
    void *lib;
    struct QvkHooks hooks;
    bool window;
    VkInstance inst;
    VkDebugUtilsMessengerEXT messenger;
    VkPhysicalDevice phys;
    VkDevice dev;
    VkQueue queue;
    uint32_t family, ts_bits;
    VkPhysicalDeviceLimits lim;
    VkPhysicalDeviceMemoryProperties mem;
    uint32_t scratch_align;
    uint64_t max_buffer;
    Info info;
    char pipe_uuid[VK_UUID_SIZE];

    VkDescriptorSetLayout set_layout;
    VkDescriptorPool set_pool;
    VkDescriptorSet set;
    VkPipelineLayout layout;
    VkPipelineCache cache;
    VkSampler samplers[7];

    Slot slot[MAX_SLOTS];
    uint32_t nslots, cur;
    VkSemaphore timeline;
    uint64_t sent; /* value of the last submission */
    bool in_frame, in_pass;
    uint32_t pass_w, pass_h;
    float ms[MAX_MARKS];
    uint32_t nms, ms_names[MAX_MARKS];

    /* What was recorded since the last barrier. */
    bool dirty;       /* dispatches and passes */
    bool drew;        /* passes, or nobody knows what */
    uint32_t nbuilds; /* acceleration structures */
    uint64_t batch;
    Xfer xfer[MAX_XFER];
    uint32_t nxfer;
    VkPipeline bound[2];

    VkSurfaceKHR surface;
    VkSwapchainKHR swap;
    VkImage swap_img[MAX_SWAP];
    VkSemaphore finished[MAX_SWAP];
    uint32_t nswap, image, seen_w, seen_h, vsync, hdr;
    VkExtent2D extent;
    VkFormat swap_format;
    bool stale, surface_lost;

    char error[1024], first_message[2048];
    uint32_t errors, messages;
    uint32_t made; /* memory blocks, buffers, images, views, pipelines and ray structures since the start */
};
extern struct Gpu g;

/* device.c */
uint32_t gk_fail(const char *fmt, ...) __attribute__((format(printf, 1, 2))); /* keeps the reason and tells the log, returns 0 */
bool gk_ok(VkResult r, const char *what);                                      /* false and an error unless VK_SUCCESS */
PFN_vkGetInstanceProcAddr gk_loader(void);                                     /* without a window that has one */
const char *gk_result(VkResult r);
void qvk_quit(void);
uint32_t qvk_wait_idle(void);
bool gk_grow(void *list, uint32_t *cap, uint32_t need, size_t size); /* list: address of the pointer */

/* memory.c */
void qvk_buf_fill(uint32_t h, uint64_t at, uint64_t size, uint32_t value);
bool gk_gbuf(uint64_t size, uint32_t kind, VkBufferUsageFlags extra, GBuf *out);
bool gk_alloc(VkMemoryRequirements r, uint32_t kind, bool linear, Mem *out);
void gk_mem_free(Mem *m);
void gk_trash(GarbageKind kind, uint64_t h, const Mem *m);
void gk_trash_buf(GBuf *b);
void gk_collect(bool all);
bool gk_ring(Ring *r, uint32_t kind, uint64_t size, uint64_t align, uint64_t *at); /* room in r->b at *at */
bool gk_staging(uint64_t size, uint64_t align, VkBuffer *buf, uint64_t *at, char **map);
Buf *gk_buf(uint32_t h);
void gk_memory_quit(void);
void gk_memory_stats(Stats *s);

/* image.c */
bool gk_image_init(void);
Img *gk_img(uint32_t h);
void gk_layouts(VkCommandBuffer cmd); /* new images leave UNDEFINED and become black */
void gk_image_slot_free(uint32_t h);
void gk_image_quit(void);
uint32_t gk_image_count(void);
VkFormat gk_format(uint32_t fmt);

/* record.c */
VkCommandBuffer gk_cmd(void);  /* the open command buffer, or NULL after an error */
VkCommandBuffer gk_work(void); /* before anything that is no copy: sees earlier copies and builds */
VkCommandBuffer gk_xfer(uint64_t id, uint64_t lo, uint64_t hi, bool write, uint64_t id2, uint64_t lo2, uint64_t hi2, bool write2);
void gk_full_barrier(VkCommandBuffer cmd);
void qvk_pass_end(void);
uint32_t qvk_img_new(const ImageDesc *want);
void qvk_img_free(uint32_t h);
void qvk_pipe_free(uint32_t h);
void gk_began(VkCommandBuffer cmd); /* state at the start of a command buffer */
#define ID_BUF(h) ((uint64_t)(h))
#define ID_IMG(h) ((uint64_t)(h) | 1ull << 40)

/* gone.c */
void gk_note(const char *fmt, ...) __attribute__((format(printf, 1, 2))); /* a line for the log */
void gk_lost(const char *what, VkResult r);                               /* the card is lost: this call has said so */
void gk_ours(uint32_t vendor, uint32_t device);                           /* the card that is used now */
double gk_now_ms(void);

/* trail.c, only with -trail */
void gk_trail_begin(void); /* from now on every command leaves a trail */
void gk_trail_end(void);
void gk_trail_dump(void);
const GBuf *gk_trail_marks(void); /* for the test */

/* testkit.c. Without a loss on purpose they do nothing. */
PFN_vkGetInstanceProcAddr gk_test_driver(PFN_vkGetInstanceProcAddr find);
void gk_test_device(void);
void gk_test_settle(void);

/* frame.c */
bool gk_frames_init(void);
void gk_frames_quit(void);
bool gk_open_slot(void);
bool gk_flush(void); /* sends what is recorded, waits for everything, garbage goes */
bool gk_swap_make(uint32_t w, uint32_t h);
bool gk_begin(VkCommandBuffer c);

/* show.c */
bool gk_show_init(bool srgb); /* only for windows that cannot be copied to */
void gk_show_quit(void);
bool gk_show(Slot *s, Img *m); /* records the way of a picture to the window, or black without one */

/* pipe.c */
bool gk_pipes_init(void);
void gk_pipes_quit(void);
uint32_t gk_pipe_count(void);
VkPipeline gk_pipe(uint32_t h, bool raster);
VkPipeline gk_pipe_any(uint32_t h);
uint32_t gk_pipe_number(VkPipeline p); /* 0 if it is none of ours */
uint32_t gk_raster(const RasterDesc *d, const VkFormat *cf, const uint32_t *vs, size_t nvs, const uint32_t *fs, size_t nfs);

/* dry.c */
void gk_dry(void); /* calls that need a card do nothing */
void gk_dry_memory(void);

/* accel.c */
void gk_accel_quit(void);
void gk_accel_count(uint32_t *b, uint32_t *t);
void gk_tlas_slot_free(uint32_t h);
#endif
