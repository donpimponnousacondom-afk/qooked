/* The last step: the picture goes to the window's image.
 *
 * Usually a copy or a blit does it. Some windows have a format that cannot be blitted to (30-bit X11 screens on some drivers) or
 * only formats that encode to sRGB by themselves: then the picture is blitted to an image of the window's size, and drawn.
 * show_spv.h: glslang -V --target-env vulkan1.3 --vn show_vert show.vert -o a.h, the same for show.frag, both into one file. */
#include <string.h>
#include "qvk.h"
#include "show_spv.h"

static VkImageView views[MAX_SWAP];
static uint32_t pipe, middle, decode;

bool gk_show_init(bool srgb) {
    RasterDesc d = { .colors = 1 };
    ImageDesc id = { g.extent.width, g.extent.height, 1, 1, 1, FMT_RGBA16F, USE_SAMPLED, 0, 0 };
    decode = srgb;
    pipe = gk_raster(&d, &g.swap_format, show_vert, sizeof show_vert / 4, show_frag, sizeof show_frag / 4);
    middle = qvk_img_new(&id);
    if (!pipe || !middle) return false;
    for (uint32_t i = 0; i < g.nswap; i++) {
        VkImageViewCreateInfo vi = { VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO, .image = g.swap_img[i], .viewType = VK_IMAGE_VIEW_TYPE_2D, .format = g.swap_format,
                                     .subresourceRange = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1 } };
        if (!gk_ok(vk.CreateImageView(g.dev, &vi, NULL, &views[i]), "vkCreateImageView")) return false;
    }
    return true;
}

/* Called when the device is idle, before the swapchain goes. */
void gk_show_quit(void) {
    for (uint32_t i = 0; i < MAX_SWAP; i++) {
        if (views[i]) vk.DestroyImageView(g.dev, views[i], NULL);
        views[i] = VK_NULL_HANDLE;
    }
    if (pipe && gk_pipe_count()) qvk_pipe_free(pipe);
    if (middle && gk_image_count()) qvk_img_free(middle);
    pipe = middle = 0;
}

static void move(VkCommandBuffer c, VkImageLayout from, VkImageLayout to, VkPipelineStageFlags2 stage, VkAccessFlags2 access) {
    bool before = from == VK_IMAGE_LAYOUT_UNDEFINED;
    VkImageMemoryBarrier2 b = {
        VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2, .srcStageMask = stage, .srcAccessMask = before ? 0 : access,
        .dstStageMask = before ? stage : VK_PIPELINE_STAGE_2_NONE, .dstAccessMask = before ? access : 0, .oldLayout = from, .newLayout = to,
        .srcQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED, .dstQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED, .image = g.swap_img[g.image],
        .subresourceRange = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1 } };
    VkDependencyInfo di = { VK_STRUCTURE_TYPE_DEPENDENCY_INFO, .imageMemoryBarrierCount = 1, .pImageMemoryBarriers = &b };
    vk.CmdPipelineBarrier2(c, &di);
}

static void after(VkCommandBuffer c, VkPipelineStageFlags2 from, VkPipelineStageFlags2 to, VkAccessFlags2 access) {
    VkMemoryBarrier2 mb = { VK_STRUCTURE_TYPE_MEMORY_BARRIER_2, .srcStageMask = from, .srcAccessMask = VK_ACCESS_2_MEMORY_WRITE_BIT, .dstStageMask = to, .dstAccessMask = access };
    VkDependencyInfo di = { VK_STRUCTURE_TYPE_DEPENDENCY_INFO, .memoryBarrierCount = 1, .pMemoryBarriers = &mb };
    vk.CmdPipelineBarrier2(c, &di);
}

static void transfer(VkCommandBuffer c, const Img *m, VkImage to, VkImageLayout layout, VkFormat f) {
    int32_t w = (int32_t)(m->d.w >> m->mip), h = (int32_t)(m->d.h >> m->mip);
    w += !w, h += !h;
    bool same = (uint32_t)w == g.extent.width && (uint32_t)h == g.extent.height;
    VkImageBlit b = { { VK_IMAGE_ASPECT_COLOR_BIT, m->mip, 0, 1 }, { { 0, 0, 0 }, { w, h, 1 } }, { VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1 },
                      { { 0, 0, 0 }, { (int32_t)g.extent.width, (int32_t)g.extent.height, 1 } } };
    VkImageCopy k = { b.srcSubresource, { 0, 0, 0 }, b.dstSubresource, { 0, 0, 0 }, { g.extent.width, g.extent.height, 1 } };
    if (same && m->f == f) vk.CmdCopyImage(c, m->h, VK_IMAGE_LAYOUT_GENERAL, to, layout, 1, &k);
    else vk.CmdBlitImage(c, m->h, VK_IMAGE_LAYOUT_GENERAL, to, layout, 1, &b, same ? VK_FILTER_NEAREST : VK_FILTER_LINEAR);
}

static void draw(VkCommandBuffer c, const Img *m) {
    const VkPipelineStageFlags2 out = VK_PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT;
    const VkImageLayout layout = VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL;
    if (m) {
        transfer(c, m, gk_img(middle)->h, VK_IMAGE_LAYOUT_GENERAL, VK_FORMAT_R16G16B16A16_SFLOAT);
        after(c, VK_PIPELINE_STAGE_2_ALL_TRANSFER_BIT, VK_PIPELINE_STAGE_2_FRAGMENT_SHADER_BIT, VK_ACCESS_2_SHADER_READ_BIT);
    }
    move(c, VK_IMAGE_LAYOUT_UNDEFINED, layout, out, VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT);
    VkRenderingAttachmentInfo a = { VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO, .imageView = views[g.image], .imageLayout = layout,
                                    .loadOp = VK_ATTACHMENT_LOAD_OP_CLEAR, .storeOp = VK_ATTACHMENT_STORE_OP_STORE };
    VkRenderingInfo ri = { VK_STRUCTURE_TYPE_RENDERING_INFO, .renderArea = { { 0, 0 }, g.extent }, .layerCount = 1, .colorAttachmentCount = 1, .pColorAttachments = &a };
    vk.CmdBeginRendering(c, &ri);
    VkPipeline p = m ? gk_pipe(pipe, true) : VK_NULL_HANDLE;   /* without it the window stays black, and gk_pipe has kept the reason */
    if (p) {
        VkViewport v = { 0, 0, (float)g.extent.width, (float)g.extent.height, 0, 1 };
        uint32_t push[2] = { middle, decode };
        vk.CmdSetViewport(c, 0, 1, &v);
        vk.CmdSetScissor(c, 0, 1, &ri.renderArea);
        vk.CmdBindPipeline(c, VK_PIPELINE_BIND_POINT_GRAPHICS, p);
        vk.CmdBindDescriptorSets(c, VK_PIPELINE_BIND_POINT_GRAPHICS, g.layout, 0, 1, &g.set, 0, NULL);
        vk.CmdPushConstants(c, g.layout, PUSH_STAGES, 0, sizeof push, push);
        vk.CmdDraw(c, 3, 1, 0, 0);
    }
    vk.CmdEndRendering(c);
    move(c, layout, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR, out, VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT);
}

bool gk_show(Slot *s, Img *m) {
    VkCommandBuffer c = s->show;
    if (!gk_begin(c)) return false;
    after(c, VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT, VK_PIPELINE_STAGE_2_ALL_TRANSFER_BIT, VK_ACCESS_2_TRANSFER_READ_BIT | VK_ACCESS_2_TRANSFER_WRITE_BIT);
    if (pipe) draw(c, m);
    else {
        const VkImageLayout layout = VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL;
        move(c, VK_IMAGE_LAYOUT_UNDEFINED, layout, VK_PIPELINE_STAGE_2_ALL_TRANSFER_BIT, VK_ACCESS_2_TRANSFER_WRITE_BIT);
        if (m) transfer(c, m, g.swap_img[g.image], layout, g.swap_format);
        else {
            VkClearColorValue black = { { 0, 0, 0, 1 } };
            VkImageSubresourceRange r = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1 };
            vk.CmdClearColorImage(c, g.swap_img[g.image], layout, &black, 1, &r);
        }
        move(c, layout, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR, VK_PIPELINE_STAGE_2_ALL_TRANSFER_BIT, VK_ACCESS_2_TRANSFER_WRITE_BIT);
    }
    return gk_ok(vk.EndCommandBuffer(c), "vkEndCommandBuffer");
}
