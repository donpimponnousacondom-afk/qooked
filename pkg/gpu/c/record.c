/* Commands, and the barriers between them.
 *
 * One global barrier does for everything, because all images stay in one layout. Copies keep a list of what they touched, so
 * that a thousand uploads need one barrier and two copies to the same place still get one between them. */
#include <stdio.h>
#include <string.h>
#include "qvk.h"

void gk_full_barrier(VkCommandBuffer cmd) {
    /* Most follow compute shaders only. A card that knows need not empty the caches for colour and depth, which costs it time each
     * time. What came before the last barrier is seen by everything already. */
    bool compute = g.dirty && !g.drew && !g.nbuilds && !g.nxfer;
    VkMemoryBarrier2 mb = { VK_STRUCTURE_TYPE_MEMORY_BARRIER_2,
                            .srcStageMask = compute ? VK_PIPELINE_STAGE_2_COMPUTE_SHADER_BIT : VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT,
                            .srcAccessMask = compute ? VK_ACCESS_2_SHADER_WRITE_BIT : VK_ACCESS_2_MEMORY_WRITE_BIT, .dstStageMask = VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT,
                            .dstAccessMask = VK_ACCESS_2_MEMORY_READ_BIT | VK_ACCESS_2_MEMORY_WRITE_BIT };
    VkDependencyInfo di = { VK_STRUCTURE_TYPE_DEPENDENCY_INFO, .memoryBarrierCount = 1, .pMemoryBarriers = &mb };
    vk.CmdPipelineBarrier2(cmd, &di);
    g.dirty = g.drew = false, g.nbuilds = 0, g.nxfer = 0;
    g.batch++;
}

void gk_began(VkCommandBuffer cmd) {
    static const char zero[MAX_PUSH];
    vk.CmdBindDescriptorSets(cmd, VK_PIPELINE_BIND_POINT_COMPUTE, g.layout, 0, 1, &g.set, 0, NULL);
    vk.CmdBindDescriptorSets(cmd, VK_PIPELINE_BIND_POINT_GRAPHICS, g.layout, 0, 1, &g.set, 0, NULL);
    vk.CmdPushConstants(cmd, g.layout, PUSH_STAGES, 0, MAX_PUSH, zero);
    g.bound[0] = g.bound[1] = VK_NULL_HANDLE;
    g.drew = true;
    gk_full_barrier(cmd); /* what the frames before this one wrote */
}

VkCommandBuffer gk_cmd(void) {
    if (!g.up) { gk_fail("no device"); return NULL; }
    if (g.lost) { gk_fail("the graphics device was lost"); return NULL; }
    return gk_open_slot() ? g.slot[g.cur].cmd : NULL;
}

VkCommandBuffer gk_work(void) {
    VkCommandBuffer cmd = gk_cmd();
    if (!cmd || g.in_pass) return cmd;
    gk_layouts(cmd);
    if (g.nxfer || g.nbuilds || (g.careful && g.dirty)) gk_full_barrier(cmd);
    return cmd;
}

static bool clash(uint64_t id, uint64_t lo, uint64_t hi, bool write) {
    for (uint32_t i = 0; i < g.nxfer; i++) {
        const Xfer *x = &g.xfer[i];
        if (x->id == id && lo < x->hi && x->lo < hi && (write || x->write)) return true;
    }
    return false;
}

VkCommandBuffer gk_xfer(uint64_t id, uint64_t lo, uint64_t hi, bool write, uint64_t id2, uint64_t lo2, uint64_t hi2, bool write2) {
    if (g.in_pass) { gk_fail("a copy inside of a pass"); return NULL; }
    VkCommandBuffer cmd = gk_cmd();
    if (!cmd) return NULL;
    gk_layouts(cmd);
    if (g.dirty || g.nbuilds || g.nxfer + 2 > MAX_XFER || clash(id, lo, hi, write) || (id2 && clash(id2, lo2, hi2, write2))) gk_full_barrier(cmd);
    g.xfer[g.nxfer++] = (Xfer){ id, lo, hi, write };
    if (id2) g.xfer[g.nxfer++] = (Xfer){ id2, lo2, hi2, write2 };
    return cmd;
}

void qvk_barrier(void) {
    if (g.in_pass) { gk_fail("barrier inside of a pass"); return; }
    if (!g.dirty && !g.nbuilds && !g.nxfer) return;
    VkCommandBuffer cmd = gk_cmd();
    if (cmd) gk_full_barrier(cmd);
}

/* Binds pipeline and push constants. */
static bool set(VkCommandBuffer cmd, uint32_t pipe, bool raster, const uint32_t *push, size_t n) {
    VkPipeline p = gk_pipe(pipe, raster);
    if (!p) return false;
    trail_bound(pipe, raster);
    if (n * 4 > MAX_PUSH) return gk_fail("push constants of %zu bytes, at most %d fit", n * 4, MAX_PUSH) != 0;
    if (g.bound[raster] != p) {
        vk.CmdBindPipeline(cmd, raster ? VK_PIPELINE_BIND_POINT_GRAPHICS : VK_PIPELINE_BIND_POINT_COMPUTE, p);
        g.bound[raster] = p;
    }
    if (n) vk.CmdPushConstants(cmd, g.layout, PUSH_STAGES, 0, (uint32_t)n * 4, push);
    return true;
}

static VkCommandBuffer compute(uint32_t pipe, const uint32_t *push, size_t n) {
    if (g.in_pass) { gk_fail("dispatch inside of a pass"); return NULL; }
    VkCommandBuffer cmd = gk_work();
    if (!cmd || !set(cmd, pipe, false, push, n)) return NULL;
    g.dirty = true;
    return cmd;
}

void qvk_dispatch(uint32_t pipe, uint32_t x, uint32_t y, uint32_t z, const uint32_t *push, size_t n) {
    const uint32_t *m = g.lim.maxComputeWorkGroupCount;
    if (g.up && (x > m[0] || y > m[1] || z > m[2])) { gk_fail("dispatch of %u x %u x %u groups is too large", x, y, z); return; }
    VkCommandBuffer cmd = compute(pipe, push, n);
    if (cmd) vk.CmdDispatch(cmd, x, y, z);
}

void qvk_dispatch_indirect(uint32_t pipe, uint32_t buf, uint64_t at, const uint32_t *push, size_t n) {
    Buf *b = gk_buf(buf);
    if (!b) return;
    if ((at & 3) || at + 12 > b->b.size) { gk_fail("dispatch_indirect: bad offset %llu", (unsigned long long)at); return; }
    VkCommandBuffer cmd = compute(pipe, push, n);
    if (cmd) vk.CmdDispatchIndirect(cmd, b->b.h, at);
}

void qvk_viewport(float x, float y, float w, float h, float near, float far) {
    if (!g.in_pass) { gk_fail("viewport outside of a pass"); return; }
    VkViewport v = { x, y, w, h, near, far };
    vk.CmdSetViewport(g.slot[g.cur].cmd, 0, 1, &v);
}

void qvk_scissor(uint32_t x, uint32_t y, uint32_t w, uint32_t h) {
    if (!g.in_pass) { gk_fail("scissor outside of a pass"); return; }
    if (x > g.pass_w) x = g.pass_w;
    if (y > g.pass_h) y = g.pass_h;
    if (w > g.pass_w - x) w = g.pass_w - x;
    if (h > g.pass_h - y) h = g.pass_h - y;
    VkRect2D r = { { (int32_t)x, (int32_t)y }, { w, h } };
    vk.CmdSetScissor(g.slot[g.cur].cmd, 0, 1, &r);
}

uint32_t qvk_pass_begin(const PassDesc *d) {
    if (g.in_pass) { gk_fail("pass_begin inside of a pass"); return 1; }
    if (d->ncolors > MAX_COLORS || (!d->ncolors && !d->depth)) { gk_fail("a pass needs 1 to %d colours or depth", MAX_COLORS); return 1; }
    VkRenderingAttachmentInfo a[MAX_COLORS + 1];
    memset(a, 0, sizeof a);
    uint32_t w = 0, h = 0;
    for (uint32_t i = 0; i <= d->ncolors; i++) {
        bool depth = i == d->ncolors;
        if (depth && !d->depth) break;
        Img *m = gk_img(depth ? d->depth : d->colors[i]);
        if (!m) return 1;
        if (!m->target || (m->d.format == FMT_D32F) != depth) { gk_fail("image %u is no %s target", depth ? d->depth : d->colors[i], depth ? "depth" : "colour"); return 1; }
        uint32_t mw = m->d.w >> m->mip, mh = m->d.h >> m->mip;
        mw += !mw, mh += !mh;
        if (!w) w = mw, h = mh;
        if (mw != w || mh != h) { gk_fail("the targets of the pass differ in size: %ux%u and %ux%u", w, h, mw, mh); return 1; }
        bool clear = d->clear & (depth ? CLEAR_DEPTH : 1u << i);
        a[i] = (VkRenderingAttachmentInfo){ VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO, .imageView = m->target, .imageLayout = VK_IMAGE_LAYOUT_GENERAL,
                                            .loadOp = clear ? VK_ATTACHMENT_LOAD_OP_CLEAR : VK_ATTACHMENT_LOAD_OP_LOAD, .storeOp = VK_ATTACHMENT_STORE_OP_STORE };
        if (depth) a[i].clearValue.depthStencil.depth = d->clear_depth;
        else if (m->d.format == FMT_R32U || m->d.format == FMT_RG32U || m->d.format == FMT_R16U)
            for (int k = 0; k < 4; k++) a[i].clearValue.color.uint32[k] = (uint32_t)d->clear_color[i * 4 + k];
        else memcpy(a[i].clearValue.color.float32, d->clear_color + i * 4, 16);
    }
    uint32_t aw = d->w ? d->w : w, ah = d->w ? d->h : h, x = d->w ? d->x : 0, y = d->w ? d->y : 0;
    if (!ah || x > w || y > h || aw > w - x || ah > h - y) { gk_fail("the area of the pass is outside of its targets"); return 1; }
    VkCommandBuffer cmd = gk_work();
    if (!cmd) return 1;
    if (g.dirty) gk_full_barrier(cmd);
    VkRenderingInfo ri = { VK_STRUCTURE_TYPE_RENDERING_INFO, .renderArea = { { (int32_t)x, (int32_t)y }, { aw, ah } }, .layerCount = 1,
                           .colorAttachmentCount = d->ncolors, .pColorAttachments = a, .pDepthAttachment = d->depth ? &a[d->ncolors] : NULL };
    vk.CmdBeginRendering(cmd, &ri);
    g.in_pass = true, g.pass_w = w, g.pass_h = h;
    qvk_viewport((float)x, (float)y, (float)aw, (float)ah, 0, 1);
    qvk_scissor(x, y, aw, ah);
    return 0;
}

void qvk_pass_end(void) {
    if (!g.in_pass) { gk_fail("pass_end without pass_begin"); return; }
    vk.CmdEndRendering(g.slot[g.cur].cmd);
    g.in_pass = false, g.dirty = g.drew = true;
}

static VkCommandBuffer drawing(uint32_t pipe, const uint32_t *push, size_t n) {
    if (!g.in_pass) { gk_fail("draw outside of a pass"); return NULL; }
    VkCommandBuffer cmd = g.slot[g.cur].cmd;
    return set(cmd, pipe, true, push, n) ? cmd : NULL;
}

void qvk_draw(uint32_t pipe, const uint32_t *push, size_t n, uint32_t count, uint32_t instances, uint32_t first, uint32_t first_instance) {
    VkCommandBuffer cmd = drawing(pipe, push, n);
    if (cmd) vk.CmdDraw(cmd, count, instances, first, first_instance);
}

void qvk_draw_indexed(uint32_t pipe, const uint32_t *push, size_t n, uint32_t index_buf, uint64_t index_at, uint32_t count, uint32_t instances,
                      uint32_t first_index, int32_t vertex_offset, uint32_t first_instance) {
    Buf *b = gk_buf(index_buf);
    if (!b) return;
    if ((index_at & 3) || index_at + ((uint64_t)first_index + count) * 4 > b->b.size) { gk_fail("draw_indexed: the indices are outside of their buffer"); return; }
    VkCommandBuffer cmd = drawing(pipe, push, n);
    if (!cmd) return;
    vk.CmdBindIndexBuffer(cmd, b->b.h, index_at, VK_INDEX_TYPE_UINT32);
    vk.CmdDrawIndexed(cmd, count, instances, first_index, vertex_offset, first_instance);
}

void qvk_draw_indexed_indirect(uint32_t pipe, const uint32_t *push, size_t n, uint32_t index_buf, uint32_t args_buf, uint64_t args_at, uint32_t count, uint32_t stride) {
    Buf *b = gk_buf(index_buf), *a = b ? gk_buf(args_buf) : NULL;
    if (!a || !count) return;
    if ((args_at & 3) || (stride & 3) || stride < 20 || args_at + (uint64_t)stride * (count - 1) + 20 > a->b.size) { gk_fail("draw_indexed_indirect: the arguments are outside of their buffer"); return; }
    VkCommandBuffer cmd = drawing(pipe, push, n);
    if (!cmd) return;
    vk.CmdBindIndexBuffer(cmd, b->b.h, 0, VK_INDEX_TYPE_UINT32);
    vk.CmdDrawIndexedIndirect(cmd, a->b.h, args_at, count, stride);
}

void qvk_label(const uint8_t *name, size_t n) {
    if (trail_label(name, n)) return;
    if (!g.debug_utils || !vk.CmdInsertDebugUtilsLabelEXT) return;
    VkCommandBuffer cmd = gk_cmd();
    if (!cmd) return;
    char text[128];
    snprintf(text, sizeof text, "%.*s", (int)(n < 127 ? n : 127), (const char *)name);
    VkDebugUtilsLabelEXT l = { VK_STRUCTURE_TYPE_DEBUG_UTILS_LABEL_EXT, .pLabelName = text };
    vk.CmdInsertDebugUtilsLabelEXT(cmd, &l);
}
