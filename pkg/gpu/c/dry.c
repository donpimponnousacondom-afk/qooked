/* Compiling without a graphics card, and what the driver says about the machine code it made.
 *
 * Mesa's driver for AMD can pretend to have a card (RADV_FORCE_FAMILY=navi22): it compiles every shader for it and records
 * commands, but there is nobody who would run them. So with Config.dry the calls that wait for the card answer at once. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "qvk.h"

static uint64_t fakes = 1 << 20;
static PFN_vkGetBufferMemoryRequirements real_buffer;

/* Handles are pointers or numbers of 64 bits, and nobody looks behind these. */
#define FAKE(out) do { uint64_t h_ = fakes += 256; memcpy(out, &h_, sizeof h_); } while (0)
#define MAKER(name, Create, T) \
    static VKAPI_ATTR VkResult VKAPI_CALL name(VkDevice d, const Create *i, const VkAllocationCallbacks *a, T *out) { (void)d, (void)i, (void)a; FAKE(out); return VK_SUCCESS; }
MAKER(make_semaphore, VkSemaphoreCreateInfo, VkSemaphore)
MAKER(make_image, VkImageCreateInfo, VkImage)
MAKER(make_view, VkImageViewCreateInfo, VkImageView)
MAKER(make_queries, VkQueryPoolCreateInfo, VkQueryPool)
MAKER(make_pool, VkCommandPoolCreateInfo, VkCommandPool)
MAKER(make_accel, VkAccelerationStructureCreateInfoKHR, VkAccelerationStructureKHR)

static VKAPI_ATTR VkResult VKAPI_CALL make_commands(VkDevice d, const VkCommandBufferAllocateInfo *i, VkCommandBuffer *out) {
    (void)d;
    for (uint32_t k = 0; k < i->commandBufferCount; k++) FAKE(&out[k]);
    return VK_SUCCESS;
}
static VKAPI_ATTR VkResult VKAPI_CALL take_memory(VkDevice d, const VkMemoryAllocateInfo *i, const VkAllocationCallbacks *a, VkDeviceMemory *out) {
    (void)d, (void)a;
    void *p = calloc(1, i->allocationSize);
    memcpy(out, &p, sizeof *out);
    return p ? VK_SUCCESS : VK_ERROR_OUT_OF_HOST_MEMORY;
}
static VKAPI_ATTR void VKAPI_CALL give_memory(VkDevice d, VkDeviceMemory m, const VkAllocationCallbacks *a) {
    (void)d, (void)a;
    void *p;
    memcpy(&p, &m, sizeof p);
    free(p);
}
static VKAPI_ATTR VkResult VKAPI_CALL map(VkDevice d, VkDeviceMemory m, VkDeviceSize at, VkDeviceSize n, VkMemoryMapFlags f, void **out) {
    (void)d, (void)at, (void)n, (void)f;
    memcpy(out, &m, sizeof *out);
    return VK_SUCCESS;
}
static VKAPI_ATTR void VKAPI_CALL needs_buffer(VkDevice d, VkBuffer b, VkMemoryRequirements *r) { real_buffer(d, b, r); r->memoryTypeBits = 1; }
static VKAPI_ATTR void VKAPI_CALL needs_image(VkDevice d, VkImage m, VkMemoryRequirements *r) { (void)d, (void)m; *r = (VkMemoryRequirements){ 4096, 4096, 1 }; }
static VKAPI_ATTR VkDeviceAddress VKAPI_CALL address(VkDevice d, const VkBufferDeviceAddressInfo *i) { (void)d, (void)i; return fakes += 256; }
static VKAPI_ATTR VkDeviceAddress VKAPI_CALL accel_address(VkDevice d, const VkAccelerationStructureDeviceAddressInfoKHR *i) { (void)d, (void)i; return fakes += 256; }
static VKAPI_ATTR void VKAPI_CALL accel_sizes(VkDevice d, VkAccelerationStructureBuildTypeKHR t, const VkAccelerationStructureBuildGeometryInfoKHR *i, const uint32_t *n,
                                              VkAccelerationStructureBuildSizesInfoKHR *s) {
    (void)d, (void)t, (void)i, (void)n;
    s->accelerationStructureSize = s->buildScratchSize = s->updateScratchSize = 4096;
}
static VKAPI_ATTR VkResult VKAPI_CALL read_semaphore(VkDevice d, VkSemaphore s, uint64_t *v) { (void)d, (void)s; *v = g.sent; return VK_SUCCESS; }
static VKAPI_ATTR VkResult VKAPI_CALL no_results(VkDevice d, VkQueryPool p, uint32_t a, uint32_t n, size_t s, void *o, VkDeviceSize t, VkQueryResultFlags f) {
    (void)d, (void)p, (void)a, (void)n, (void)t, (void)f;
    memset(o, 0, s);
    return VK_SUCCESS;
}
/* Stands for everything else, whatever its arguments are: on the machines of developers the caller clears them away. */
static VKAPI_ATTR VkResult VKAPI_CALL nothing(void) { return VK_SUCCESS; }

void gk_dry(void) {
    real_buffer = vk.GetBufferMemoryRequirements;
#define X(n) vk.n = (PFN_vk##n)(void (*)(void))nothing;
    X(DeviceWaitIdle) X(QueueSubmit2) X(WaitSemaphores) X(DestroySemaphore) X(DestroyImage) X(DestroyImageView) X(DestroyQueryPool) X(ResetQueryPool) X(DestroyCommandPool)
    X(ResetCommandPool) X(BeginCommandBuffer) X(EndCommandBuffer) X(BindBufferMemory) X(BindImageMemory) X(UpdateDescriptorSets) X(DestroyAccelerationStructureKHR)
    X(CmdPipelineBarrier2) X(CmdBindDescriptorSets) X(CmdPushConstants) X(CmdBindPipeline) X(CmdDispatch) X(CmdDispatchIndirect) X(CmdCopyBuffer) X(CmdFillBuffer)
    X(CmdCopyBufferToImage) X(CmdCopyImageToBuffer) X(CmdCopyImage) X(CmdBlitImage) X(CmdClearColorImage) X(CmdClearDepthStencilImage) X(CmdBeginRendering)
    X(CmdEndRendering) X(CmdSetViewport) X(CmdSetScissor) X(CmdBindIndexBuffer) X(CmdDraw) X(CmdDrawIndexed) X(CmdDrawIndexedIndirect) X(CmdWriteTimestamp2)
    X(CmdBuildAccelerationStructuresKHR) X(CmdCopyAccelerationStructureKHR) X(CmdWriteAccelerationStructuresPropertiesKHR) X(CmdInsertDebugUtilsLabelEXT)
#undef X
    vk.CreateSemaphore = make_semaphore, vk.CreateImage = make_image, vk.CreateImageView = make_view, vk.CreateQueryPool = make_queries, vk.CreateCommandPool = make_pool;
    vk.CreateAccelerationStructureKHR = make_accel, vk.AllocateCommandBuffers = make_commands;
    vk.AllocateMemory = take_memory, vk.FreeMemory = give_memory, vk.MapMemory = map;
    vk.GetBufferMemoryRequirements = needs_buffer, vk.GetImageMemoryRequirements = needs_image;
    vk.GetBufferDeviceAddress = address, vk.GetAccelerationStructureDeviceAddressKHR = accel_address, vk.GetAccelerationStructureBuildSizesKHR = accel_sizes;
    vk.GetSemaphoreCounterValue = read_semaphore, vk.GetQueryPoolResults = no_results;
}

/* The pretended card has no memory at all. */
void gk_dry_memory(void) {
    g.mem = (VkPhysicalDeviceMemoryProperties){ .memoryTypeCount = 1, .memoryHeapCount = 1 };
    g.mem.memoryHeaps[0] = (VkMemoryHeap){ 8ull << 30, VK_MEMORY_HEAP_DEVICE_LOCAL_BIT };
    g.mem.memoryTypes[0].propertyFlags = VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT | VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
}

uint32_t qvk_pipe_stats(uint32_t pipe, uint8_t *out, size_t n) {
    if (!g.stats || !n) { gk_fail("pipe_stats needs Config.dry and VK_KHR_pipeline_executable_properties"); return 0; }
    VkPipeline p = gk_pipe_any(pipe);
    if (!p) return 0;
    VkPipelineInfoKHR pi = { VK_STRUCTURE_TYPE_PIPELINE_INFO_KHR, .pipeline = p };
    VkPipelineExecutablePropertiesKHR e[8];
    for (int i = 0; i < 8; i++) e[i] = (VkPipelineExecutablePropertiesKHR){ .sType = VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_PROPERTIES_KHR };
    uint32_t ne = 8;
    size_t at = 0;
    vk.GetPipelineExecutablePropertiesKHR(g.dev, &pi, &ne, e);
#define PUT(...) do { int len = snprintf((char *)out + at, n - at, __VA_ARGS__); if (len < 0 || (size_t)len >= n - at) return (uint32_t)at; at += (size_t)len; } while (0)
    for (uint32_t i = 0; i < ne; i++) {
        VkPipelineExecutableStatisticKHR s[64];
        for (int k = 0; k < 64; k++) s[k] = (VkPipelineExecutableStatisticKHR){ .sType = VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_STATISTIC_KHR };
        uint32_t ns = 64;
        VkPipelineExecutableInfoKHR ei = { VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_INFO_KHR, .pipeline = p, .executableIndex = i };
        vk.GetPipelineExecutableStatisticsKHR(g.dev, &ei, &ns, s);
        PUT("%s", e[i].name);
        for (uint32_t k = 0; k < ns; k++) {
            if (s[k].format == VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_FLOAT64_KHR) PUT(";%s=%.2f", s[k].name, s[k].value.f64);
            else PUT(";%s=%llu", s[k].name, (unsigned long long)s[k].value.u64);
        }
        PUT("\n");
    }
#undef PUT
    return (uint32_t)at;
}
