/* Frames in flight, submission, the window's images, time stamps. */
#include <string.h>
#include "qvk.h"

bool gk_frames_init(void) {
    VkSemaphoreTypeCreateInfo ti = { VK_STRUCTURE_TYPE_SEMAPHORE_TYPE_CREATE_INFO, .semaphoreType = VK_SEMAPHORE_TYPE_TIMELINE };
    VkSemaphoreCreateInfo si = { VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO, .pNext = &ti };
    if (!gk_ok(vk.CreateSemaphore(g.dev, &si, NULL, &g.timeline), "vkCreateSemaphore")) return false;
    si.pNext = NULL;
    for (uint32_t i = 0; i < g.nslots; i++) {
        Slot *s = &g.slot[i];
        VkCommandPoolCreateInfo pi = { VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO, .flags = VK_COMMAND_POOL_CREATE_TRANSIENT_BIT, .queueFamilyIndex = g.family };
        VkQueryPoolCreateInfo qi = { VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO, .queryType = VK_QUERY_TYPE_TIMESTAMP, .queryCount = MAX_MARKS + 1 };
        if (!gk_ok(vk.CreateCommandPool(g.dev, &pi, NULL, &s->pool), "vkCreateCommandPool") ||
            !gk_ok(vk.CreateSemaphore(g.dev, &si, NULL, &s->acquired), "vkCreateSemaphore")) return false;
        if (g.info.timestamps && !gk_ok(vk.CreateQueryPool(g.dev, &qi, NULL, &s->queries), "vkCreateQueryPool")) return false;
        VkCommandBuffer c[2];
        VkCommandBufferAllocateInfo ai = { VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO, .commandPool = s->pool, .commandBufferCount = 2 };
        if (!gk_ok(vk.AllocateCommandBuffers(g.dev, &ai, c), "vkAllocateCommandBuffers")) return false;
        s->cmd = c[0], s->show = c[1];
    }
    return true;
}

static void drop_swap(void) {
    for (uint32_t i = 0; i < g.nswap; i++) {
        if (g.finished[i]) vk.DestroySemaphore(g.dev, g.finished[i], NULL);
        g.finished[i] = VK_NULL_HANDLE;
    }
    if (g.swap) vk.DestroySwapchainKHR(g.dev, g.swap, NULL);
    g.swap = VK_NULL_HANDLE, g.nswap = 0;
}

void gk_frames_quit(void) {
    drop_swap();
    for (uint32_t i = 0; i < g.nslots; i++) {
        Slot *s = &g.slot[i];
        gk_trash_buf(&s->up.b);
        gk_trash_buf(&s->scratch.b);
        if (s->pool) vk.DestroyCommandPool(g.dev, s->pool, NULL);
        if (s->acquired) vk.DestroySemaphore(g.dev, s->acquired, NULL);
        if (s->queries) vk.DestroyQueryPool(g.dev, s->queries, NULL);
    }
    if (g.timeline) vk.DestroySemaphore(g.dev, g.timeline, NULL);
    g.timeline = VK_NULL_HANDLE;
}

/* A processor that plays graphics card may need minutes for a picture. */
static uint64_t patience(uint64_t seconds) { return (g.info.device_type == VK_PHYSICAL_DEVICE_TYPE_CPU ? 1800 : seconds) * 1000000000ull; }

static bool wait_for(uint64_t value) {
    if (!value) return true;
    VkSemaphoreWaitInfo wi = { VK_STRUCTURE_TYPE_SEMAPHORE_WAIT_INFO, .semaphoreCount = 1, .pSemaphores = &g.timeline, .pValues = &value };
    VkResult r = vk.WaitSemaphores(g.dev, &wi, patience(20));
    if (r == VK_TIMEOUT) { g.lost = true; return gk_fail("the graphics device does not answer") != 0; }
    return gk_ok(r, "vkWaitSemaphores");
}

/* The slot's last frame is done: take its times. */
static void read_marks(Slot *s) {
    if (!s->timed) return;
    s->timed = false;
    uint64_t t[MAX_MARKS + 1];
    if (vk.GetQueryPoolResults(g.dev, s->queries, 0, s->nmarks + 1, sizeof t, t, 8, VK_QUERY_RESULT_64_BIT) != VK_SUCCESS) return;
    uint64_t mask = g.ts_bits >= 64 ? UINT64_MAX : (1ull << g.ts_bits) - 1;
    g.nms = s->nmarks;
    memcpy(g.ms_names, s->names, sizeof g.ms_names);
    for (uint32_t i = 0; i < s->nmarks; i++) g.ms[i] = (float)((double)((t[i + 1] - t[i]) & mask) * g.lim.timestampPeriod * 1e-6);
}

static bool begin(VkCommandBuffer c) {
    VkCommandBufferBeginInfo bi = { VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO, .flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT };
    return gk_ok(vk.BeginCommandBuffer(c, &bi), "vkBeginCommandBuffer");
}

bool gk_open_slot(void) {
    Slot *s = &g.slot[g.cur];
    if (s->open) return true;
    if (g.lost) return gk_fail("the graphics device was lost") != 0;
    if (!wait_for(s->value)) return false;
    read_marks(s);
    gk_collect(false);
    s->up.at = s->up.spilled = s->scratch.at = s->scratch.spilled = 0;
    if (!gk_ok(vk.ResetCommandPool(g.dev, s->pool, 0), "vkResetCommandPool") || !begin(s->cmd)) return false;
    s->open = true;
    gk_began(s->cmd);
    return true;
}

/* Everything written becomes visible to the CPU, which READBACK buffers rely on. */
static bool end(VkCommandBuffer c) {
    VkMemoryBarrier2 mb = { VK_STRUCTURE_TYPE_MEMORY_BARRIER_2, .srcStageMask = VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT, .srcAccessMask = VK_ACCESS_2_MEMORY_WRITE_BIT,
                            .dstStageMask = VK_PIPELINE_STAGE_2_HOST_BIT, .dstAccessMask = VK_ACCESS_2_HOST_READ_BIT };
    VkDependencyInfo di = { VK_STRUCTURE_TYPE_DEPENDENCY_INFO, .memoryBarrierCount = 1, .pMemoryBarriers = &mb };
    gk_layouts(c);
    vk.CmdPipelineBarrier2(c, &di);
    return gk_ok(vk.EndCommandBuffer(c), "vkEndCommandBuffer");
}

/* Sends the open slot. With `show` its second command buffer follows, which waits for the window's image. */
static bool submit(Slot *s, bool show) {
    s->open = false;
    if (!end(s->cmd)) return false;
    VkCommandBufferSubmitInfo ci[2] = { { VK_STRUCTURE_TYPE_COMMAND_BUFFER_SUBMIT_INFO, .commandBuffer = s->cmd },
                                        { VK_STRUCTURE_TYPE_COMMAND_BUFFER_SUBMIT_INFO, .commandBuffer = s->show } };
    VkSemaphoreSubmitInfo wait = { VK_STRUCTURE_TYPE_SEMAPHORE_SUBMIT_INFO, .semaphore = s->acquired, .stageMask = VK_PIPELINE_STAGE_2_ALL_TRANSFER_BIT };
    VkSemaphoreSubmitInfo sig[2] = { { VK_STRUCTURE_TYPE_SEMAPHORE_SUBMIT_INFO, .semaphore = g.timeline, .value = g.sent + 1, .stageMask = VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT },
                                     { VK_STRUCTURE_TYPE_SEMAPHORE_SUBMIT_INFO, .semaphore = show ? g.finished[g.image] : VK_NULL_HANDLE, .stageMask = VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT } };
    VkSubmitInfo2 si[2] = { { VK_STRUCTURE_TYPE_SUBMIT_INFO_2, .commandBufferInfoCount = 1, .pCommandBufferInfos = &ci[0] },
                            { VK_STRUCTURE_TYPE_SUBMIT_INFO_2, .waitSemaphoreInfoCount = 1, .pWaitSemaphoreInfos = &wait, .commandBufferInfoCount = 1,
                              .pCommandBufferInfos = &ci[1], .signalSemaphoreInfoCount = 2, .pSignalSemaphoreInfos = sig } };
    if (!show) si[0].signalSemaphoreInfoCount = 1, si[0].pSignalSemaphoreInfos = sig;
    if (!gk_ok(vk.QueueSubmit2(g.queue, show ? 2 : 1, si, VK_NULL_HANDLE), "vkQueueSubmit2")) return false;
    s->value = ++g.sent;
    return true;
}

bool gk_flush(void) {
    if (g.in_pass) return gk_fail("waiting for the GPU inside of a pass") != 0;
    Slot *s = &g.slot[g.cur];
    if (s->open && !submit(s, false)) return false;
    if (!wait_for(g.sent)) return false;
    gk_collect(false);
    return true;
}

uint32_t qvk_wait_idle(void) {
    if (!g.up) return 0;
    return !gk_flush();
}

/* The window */

static bool pick_format(VkSurfaceFormatKHR *out, uint32_t *hdr) {
    static const VkFormat sdr[] = { VK_FORMAT_B8G8R8A8_UNORM, VK_FORMAT_R8G8B8A8_UNORM, VK_FORMAT_A8B8G8R8_UNORM_PACK32,
                                    VK_FORMAT_A2B10G10R10_UNORM_PACK32, VK_FORMAT_A2R10G10B10_UNORM_PACK32, VK_FORMAT_R16G16B16A16_UNORM };
    VkSurfaceFormatKHR f[128];
    uint32_t n = 128;
    VkResult r = vk.GetPhysicalDeviceSurfaceFormatsKHR(g.phys, g.surface, &n, f);
    if (r != VK_SUCCESS && r != VK_INCOMPLETE) return gk_ok(r, "vkGetPhysicalDeviceSurfaceFormatsKHR");
    int sc = -1, pq = -1;
    for (uint32_t i = 0; i < n; i++) {
        if (f[i].format == VK_FORMAT_R16G16B16A16_SFLOAT && f[i].colorSpace == VK_COLOR_SPACE_EXTENDED_SRGB_LINEAR_EXT) sc = (int)i;
        if ((f[i].format == VK_FORMAT_A2B10G10R10_UNORM_PACK32 || f[i].format == VK_FORMAT_A2R10G10B10_UNORM_PACK32) &&
            f[i].colorSpace == VK_COLOR_SPACE_HDR10_ST2084_EXT && pq < 0) pq = (int)i;
    }
    g.info.hdr_offered = sc >= 0 || pq >= 0;
    if (g.hdr && g.info.hdr_offered) {
        bool ten = pq >= 0 && (g.hdr == 2 || sc < 0);
        *out = f[ten ? pq : sc], *hdr = ten ? 2 : 1;
        return true;
    }
    *hdr = 0;
    for (uint32_t k = 0; k < sizeof sdr / sizeof *sdr; k++)
        for (uint32_t i = 0; i < n; i++) {
            VkFormatProperties p;
            if (f[i].format != sdr[k] || f[i].colorSpace != VK_COLOR_SPACE_SRGB_NONLINEAR_KHR) continue;
            vk.GetPhysicalDeviceFormatProperties(g.phys, sdr[k], &p);
            if (p.optimalTilingFeatures & VK_FORMAT_FEATURE_BLIT_DST_BIT) { *out = f[i]; return true; }
        }
    return gk_fail("the window has no picture format this program knows (%u offered)", n) != 0;
}

static VkPresentModeKHR pick_mode(void) {
    VkPresentModeKHR m[16];
    uint32_t n = 16;
    bool now = false, newest = false;
    vk.GetPhysicalDeviceSurfacePresentModesKHR(g.phys, g.surface, &n, m);
    for (uint32_t i = 0; i < n; i++) now |= m[i] == VK_PRESENT_MODE_IMMEDIATE_KHR, newest |= m[i] == VK_PRESENT_MODE_MAILBOX_KHR;
    if (g.vsync == 0 && now) return VK_PRESENT_MODE_IMMEDIATE_KHR;
    if (g.vsync != 1 && newest) return VK_PRESENT_MODE_MAILBOX_KHR;
    return VK_PRESENT_MODE_FIFO_KHR;
}

static void look(uint32_t *w, uint32_t *h) {
    *w = g.seen_w, *h = g.seen_h;
    if (g.hooks.drawable_size) g.hooks.drawable_size(w, h);
}

bool gk_swap_make(uint32_t w, uint32_t h) {
    if (g.in_frame || g.in_pass) return gk_fail("resize inside of a frame") != 0;
    if (g.slot[g.cur].open || g.sent) if (!gk_flush()) return false;
    vk.DeviceWaitIdle(g.dev);
    g.stale = false;
    g.info.swap_w = g.info.swap_h = 0;
    if (g.surface_lost && g.hooks.create_surface) {
        drop_swap();
        vk.DestroySurfaceKHR(g.inst, g.surface, NULL);
        g.surface = VK_NULL_HANDLE;
        uint64_t s = 0;
        if (g.hooks.create_surface(g.inst, &s) || !s) return gk_fail("the window gives no Vulkan surface") != 0;
        memcpy(&g.surface, &s, sizeof g.surface);
        VkBool32 shows = VK_FALSE;
        vk.GetPhysicalDeviceSurfaceSupportKHR(g.phys, g.family, g.surface, &shows);
        if (!shows) return gk_fail("the graphics card cannot draw to the new window") != 0;
        g.surface_lost = false;
    }
    g.seen_w = w, g.seen_h = h;
    look(&g.seen_w, &g.seen_h);
    VkSurfaceCapabilitiesKHR c;
    if (!gk_ok(vk.GetPhysicalDeviceSurfaceCapabilitiesKHR(g.phys, g.surface, &c), "vkGetPhysicalDeviceSurfaceCapabilitiesKHR")) return false;
    VkExtent2D e = c.currentExtent;
    if (e.width == UINT32_MAX) {
        e.width = w < c.minImageExtent.width ? c.minImageExtent.width : w > c.maxImageExtent.width ? c.maxImageExtent.width : w;
        e.height = h < c.minImageExtent.height ? c.minImageExtent.height : h > c.maxImageExtent.height ? c.maxImageExtent.height : h;
        if (!w || !h) e.width = e.height = 0;
    }
    if (!e.width || !e.height) { drop_swap(); return true; } /* minimised: frame_begin says so */
    VkSurfaceFormatKHR f;
    uint32_t hdr;
    if (!pick_format(&f, &hdr)) return false;
    if (!(c.supportedUsageFlags & VK_IMAGE_USAGE_TRANSFER_DST_BIT)) return gk_fail("the window's images cannot be copied to") != 0;
    VkPresentModeKHR mode = pick_mode();
    uint32_t n = mode == VK_PRESENT_MODE_MAILBOX_KHR && c.minImageCount < 3 ? 3 : c.minImageCount + 1;
    if (c.maxImageCount && n > c.maxImageCount) n = c.maxImageCount;
    VkCompositeAlphaFlagBitsKHR alpha = VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR;
    while (alpha < VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR && !(c.supportedCompositeAlpha & alpha)) alpha <<= 1;
    VkSwapchainCreateInfoKHR si = {
        VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR, .surface = g.surface, .minImageCount = n, .imageFormat = f.format, .imageColorSpace = f.colorSpace,
        .imageExtent = e, .imageArrayLayers = 1, .imageUsage = VK_IMAGE_USAGE_TRANSFER_DST_BIT, .preTransform = c.currentTransform, .compositeAlpha = alpha,
        .presentMode = mode, .clipped = VK_TRUE, .oldSwapchain = g.swap };
    VkSwapchainKHR fresh = VK_NULL_HANDLE;
    bool ok = gk_ok(vk.CreateSwapchainKHR(g.dev, &si, NULL, &fresh), "vkCreateSwapchainKHR");
    drop_swap();
    if (!ok) return false;
    g.swap = fresh, g.extent = e, g.swap_format = f.format;
    uint32_t count = 0;
    vk.GetSwapchainImagesKHR(g.dev, g.swap, &count, NULL);
    if (count > MAX_SWAP) return gk_fail("the window wants %u images", count) != 0;
    if (!gk_ok(vk.GetSwapchainImagesKHR(g.dev, g.swap, &count, g.swap_img), "vkGetSwapchainImagesKHR")) return false;
    VkSemaphoreCreateInfo semi = { .sType = VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO };
    for (; g.nswap < count; g.nswap++)
        if (!gk_ok(vk.CreateSemaphore(g.dev, &semi, NULL, &g.finished[g.nswap]), "vkCreateSemaphore")) return false;
    g.info.swap_w = e.width, g.info.swap_h = e.height, g.info.swap_hdr = hdr;
    return true;
}

void qvk_hdr_nits(float peak, float average) {
    if (!g.swap || g.info.swap_hdr != 2 || !g.hdr_meta || !vk.SetHdrMetadataEXT) return;
    VkHdrMetadataEXT m = { VK_STRUCTURE_TYPE_HDR_METADATA_EXT, .displayPrimaryRed = { 0.708f, 0.292f }, .displayPrimaryGreen = { 0.170f, 0.797f },
                           .displayPrimaryBlue = { 0.131f, 0.046f }, .whitePoint = { 0.3127f, 0.3290f }, .maxLuminance = peak, .minLuminance = 0.001f,
                           .maxContentLightLevel = peak, .maxFrameAverageLightLevel = average };
    vk.SetHdrMetadataEXT(g.dev, 1, &g.swap, &m);
}

/* Frames */

uint32_t qvk_frame_index(void) { return g.cur; }

uint32_t qvk_frame_begin(void) {
    if (!g.up || g.lost) return FRAME_LOST;
    if (g.in_frame) { gk_fail("frame_begin twice"); return FRAME_OK; }
    if (g.window) {
        uint32_t w, h;
        look(&w, &h);
        if (!w || !h) return FRAME_HIDDEN;
        if (!g.swap || g.stale || g.surface_lost || w != g.seen_w || h != g.seen_h) {
            if (g.swap || g.surface_lost) return FRAME_RESIZE;
            /* Without a swapchain the surface itself tells whether there is anything to see again. */
            VkSurfaceCapabilitiesKHR c;
            VkResult r = vk.GetPhysicalDeviceSurfaceCapabilitiesKHR(g.phys, g.surface, &c);
            return r == VK_SUCCESS && (!c.currentExtent.width || !c.currentExtent.height) ? FRAME_HIDDEN : FRAME_RESIZE;
        }
    }
    if (!gk_open_slot()) return FRAME_LOST;
    Slot *s = &g.slot[g.cur];
    if (g.window) {
        VkResult r = vk.AcquireNextImageKHR(g.dev, g.swap, patience(5), s->acquired, VK_NULL_HANDLE, &g.image);
        if (r == VK_ERROR_SURFACE_LOST_KHR) g.surface_lost = true;
        if (r == VK_ERROR_OUT_OF_DATE_KHR || r == VK_ERROR_SURFACE_LOST_KHR || r == VK_ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT) return FRAME_RESIZE;
        if (r == VK_TIMEOUT || r == VK_NOT_READY) return FRAME_HIDDEN; /* some systems give no image to a covered window */
        if (r == VK_SUBOPTIMAL_KHR) g.stale = true;                    /* the image is ours all the same: show this frame first */
        else if (!gk_ok(r, "vkAcquireNextImageKHR")) return g.lost ? FRAME_LOST : FRAME_RESIZE;
    }
    s->nmarks = 0;
    if (s->queries) {
        vk.ResetQueryPool(g.dev, s->queries, 0, MAX_MARKS + 1);
        vk.CmdWriteTimestamp2(s->cmd, VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT, s->queries, 0);
    }
    g.in_frame = true;
    return FRAME_OK;
}

static void swap_barrier(VkCommandBuffer c, bool before) {
    VkImageMemoryBarrier2 b = {
        VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2, .srcStageMask = VK_PIPELINE_STAGE_2_ALL_TRANSFER_BIT,
        .srcAccessMask = before ? 0 : VK_ACCESS_2_TRANSFER_WRITE_BIT,
        .dstStageMask = before ? VK_PIPELINE_STAGE_2_ALL_TRANSFER_BIT : VK_PIPELINE_STAGE_2_NONE, .dstAccessMask = before ? VK_ACCESS_2_TRANSFER_WRITE_BIT : 0,
        .oldLayout = before ? VK_IMAGE_LAYOUT_UNDEFINED : VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
        .newLayout = before ? VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL : VK_IMAGE_LAYOUT_PRESENT_SRC_KHR,
        .srcQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED, .dstQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED, .image = g.swap_img[g.image],
        .subresourceRange = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1 } };
    VkMemoryBarrier2 mb = { VK_STRUCTURE_TYPE_MEMORY_BARRIER_2, .srcStageMask = VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT, .srcAccessMask = VK_ACCESS_2_MEMORY_WRITE_BIT,
                            .dstStageMask = VK_PIPELINE_STAGE_2_ALL_TRANSFER_BIT, .dstAccessMask = VK_ACCESS_2_TRANSFER_READ_BIT };
    VkDependencyInfo di = { VK_STRUCTURE_TYPE_DEPENDENCY_INFO, .memoryBarrierCount = before, .pMemoryBarriers = &mb, .imageMemoryBarrierCount = 1, .pImageMemoryBarriers = &b };
    vk.CmdPipelineBarrier2(c, &di);
}

/* Copies the picture to the window's image. Without a picture the window turns black. */
static bool record_show(Slot *s, Img *m) {
    if (!begin(s->show)) return false;
    swap_barrier(s->show, true);
    if (m) {
        int32_t w = (int32_t)(m->d.w >> m->mip), h = (int32_t)(m->d.h >> m->mip);
        w += !w, h += !h;
        bool same = (uint32_t)w == g.extent.width && (uint32_t)h == g.extent.height;
        VkImageBlit b = { { VK_IMAGE_ASPECT_COLOR_BIT, m->mip, 0, 1 }, { { 0, 0, 0 }, { w, h, 1 } }, { VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1 },
                          { { 0, 0, 0 }, { (int32_t)g.extent.width, (int32_t)g.extent.height, 1 } } };
        VkImageCopy c = { b.srcSubresource, { 0, 0, 0 }, b.dstSubresource, { 0, 0, 0 }, { g.extent.width, g.extent.height, 1 } };
        if (same && m->f == g.swap_format)
            vk.CmdCopyImage(s->show, m->h, VK_IMAGE_LAYOUT_GENERAL, g.swap_img[g.image], VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &c);
        else
            vk.CmdBlitImage(s->show, m->h, VK_IMAGE_LAYOUT_GENERAL, g.swap_img[g.image], VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &b, same ? VK_FILTER_NEAREST : VK_FILTER_LINEAR);
    } else {
        VkClearColorValue black = { { 0, 0, 0, 1 } };
        VkImageSubresourceRange r = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1 };
        vk.CmdClearColorImage(s->show, g.swap_img[g.image], VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, &black, 1, &r);
    }
    swap_barrier(s->show, false);
    return gk_ok(vk.EndCommandBuffer(s->show), "vkEndCommandBuffer");
}

uint32_t qvk_frame_end(uint32_t img) {
    if (!g.in_frame) { gk_fail("frame_end without frame_begin"); return g.lost ? FRAME_LOST : FRAME_OK; }
    if (g.in_pass) { gk_fail("frame_end inside of a pass"); qvk_pass_end(); }
    g.in_frame = false;
    if (!gk_open_slot()) return FRAME_LOST; /* a flush in the middle of the frame closed it */
    Slot *s = &g.slot[g.cur];
    Img *m = img && g.window ? gk_img(img) : NULL;
    if (m && (m->d.format == FMT_D32F || m->d.d > 1 || m->block > 1)) { gk_fail("frame_end: image %u cannot be shown", img); m = NULL; }
    if (g.window && !record_show(s, m)) return FRAME_LOST;
    s->timed = s->queries != VK_NULL_HANDLE;
    if (!submit(s, g.window)) return FRAME_LOST;
    g.cur = (g.cur + 1) % g.nslots;
    if (!g.window) return FRAME_OK;
    VkPresentInfoKHR pi = { VK_STRUCTURE_TYPE_PRESENT_INFO_KHR, .waitSemaphoreCount = 1, .pWaitSemaphores = &g.finished[g.image], .swapchainCount = 1,
                            .pSwapchains = &g.swap, .pImageIndices = &g.image };
    VkResult r = vk.QueuePresentKHR(g.queue, &pi);
    if (r == VK_ERROR_SURFACE_LOST_KHR) g.surface_lost = true;
    if (r == VK_SUBOPTIMAL_KHR || r == VK_ERROR_OUT_OF_DATE_KHR || r == VK_ERROR_SURFACE_LOST_KHR || r == VK_ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT) g.stale = true;
    else if (!gk_ok(r, "vkQueuePresentKHR")) return g.lost ? FRAME_LOST : FRAME_RESIZE;
    return g.stale ? FRAME_RESIZE : FRAME_OK;
}

void qvk_mark(uint32_t name) {
    if (!g.in_frame) { gk_fail("mark outside of a frame"); return; }
    if (g.in_pass) { gk_fail("mark inside of a pass"); return; }
    VkCommandBuffer cmd = gk_cmd();
    Slot *s = &g.slot[g.cur];
    if (!cmd || !s->queries || s->nmarks == MAX_MARKS) return;
    s->names[s->nmarks++] = name;
    vk.CmdWriteTimestamp2(cmd, VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT, s->queries, s->nmarks);
}

uint32_t qvk_marks(float *ms, size_t n) {
    for (uint32_t i = 0; i < g.nms && i < n; i++) ms[i] = g.ms[i];
    return g.nms;
}

uint32_t qvk_mark_names(uint32_t *names, size_t n) {
    for (uint32_t i = 0; i < g.nms && i < n; i++) names[i] = g.ms_names[i];
    return g.nms;
}
