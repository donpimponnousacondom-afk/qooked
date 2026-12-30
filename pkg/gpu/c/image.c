/* Images. All of them live in the GENERAL layout, and their handle is their place in the descriptor set. */
#include <math.h>
#include <stdlib.h>
#include <string.h>
#include "qvk.h"

/* bytes of a texel (or of a 4x4 block), 4 for compressed, number of half floats, integer or not */
typedef struct { VkFormat f; uint8_t bytes, block, half, whole; } Fmt;
static const Fmt fmts[FMT_COUNT] = {
    [FMT_R8] = { VK_FORMAT_R8_UNORM, 1, 1, 0, 0 },
    [FMT_RG8] = { VK_FORMAT_R8G8_UNORM, 2, 1, 0, 0 },
    [FMT_RGBA8] = { VK_FORMAT_R8G8B8A8_UNORM, 4, 1, 0, 0 },
    [FMT_RGBA8_SRGB] = { VK_FORMAT_R8G8B8A8_SRGB, 4, 1, 0, 0 },
    [FMT_BGRA8] = { VK_FORMAT_B8G8R8A8_UNORM, 4, 1, 0, 0 },
    [FMT_R16F] = { VK_FORMAT_R16_SFLOAT, 2, 1, 1, 0 },
    [FMT_RG16F] = { VK_FORMAT_R16G16_SFLOAT, 4, 1, 2, 0 },
    [FMT_RGBA16F] = { VK_FORMAT_R16G16B16A16_SFLOAT, 8, 1, 4, 0 },
    [FMT_R32F] = { VK_FORMAT_R32_SFLOAT, 4, 1, 0, 0 },
    [FMT_RG32F] = { VK_FORMAT_R32G32_SFLOAT, 8, 1, 0, 0 },
    [FMT_RGBA32F] = { VK_FORMAT_R32G32B32A32_SFLOAT, 16, 1, 0, 0 },
    [FMT_R32U] = { VK_FORMAT_R32_UINT, 4, 1, 0, 1 },
    [FMT_RG32U] = { VK_FORMAT_R32G32_UINT, 8, 1, 0, 1 },
    [FMT_RGB10A2] = { VK_FORMAT_A2B10G10R10_UNORM_PACK32, 4, 1, 0, 0 },
    [FMT_RG11B10F] = { VK_FORMAT_B10G11R11_UFLOAT_PACK32, 4, 1, 0, 0 },
    [FMT_R16U] = { VK_FORMAT_R16_UINT, 2, 1, 0, 1 },
    [FMT_D32F] = { VK_FORMAT_D32_SFLOAT, 4, 1, 0, 0 },
    [FMT_BC1] = { VK_FORMAT_BC1_RGBA_UNORM_BLOCK, 8, 4, 0, 0 },
    [FMT_BC1_SRGB] = { VK_FORMAT_BC1_RGBA_SRGB_BLOCK, 8, 4, 0, 0 },
    [FMT_BC3] = { VK_FORMAT_BC3_UNORM_BLOCK, 16, 4, 0, 0 },
    [FMT_BC3_SRGB] = { VK_FORMAT_BC3_SRGB_BLOCK, 16, 4, 0, 0 },
    [FMT_BC4] = { VK_FORMAT_BC4_UNORM_BLOCK, 8, 4, 0, 0 },
    [FMT_BC5] = { VK_FORMAT_BC5_UNORM_BLOCK, 16, 4, 0, 0 },
    [FMT_BC6H] = { VK_FORMAT_BC6H_UFLOAT_BLOCK, 16, 4, 0, 0 },
    [FMT_BC7] = { VK_FORMAT_BC7_UNORM_BLOCK, 16, 4, 0, 0 },
    [FMT_BC7_SRGB] = { VK_FORMAT_BC7_SRGB_BLOCK, 16, 4, 0, 0 },
};

static Img imgs[MAX_IMAGES];
static bool taken[MAX_IMAGES]; /* the handle, which stays taken until no frame in flight can use it */
static uint32_t first_free, nlive;
static uint32_t *fresh; /* images that are still in the UNDEFINED layout */
static uint32_t nfresh, fresh_cap;

VkFormat gk_format(uint32_t f) { return f < FMT_COUNT ? fmts[f].f : VK_FORMAT_UNDEFINED; }
uint32_t gk_image_count(void) { return nlive; }

Img *gk_img(uint32_t h) {
    if (h && h < MAX_IMAGES && imgs[h].live) return &imgs[h];
    gk_fail("there is no image %u", h);
    return NULL;
}

static uint32_t new_handle(void) {
    for (uint32_t n = 1; n < MAX_IMAGES; n++) {
        uint32_t h = 1 + (first_free + n - 1) % (MAX_IMAGES - 1);
        if (!taken[h]) { taken[h] = true; first_free = h; return h; }
    }
    return gk_fail("more than %d images", MAX_IMAGES - 1);
}

static VkImageAspectFlags aspect(const Img *m) { return m->d.format == FMT_D32F ? VK_IMAGE_ASPECT_DEPTH_BIT : VK_IMAGE_ASPECT_COLOR_BIT; }
static uint32_t size_at(uint32_t x, uint32_t mip) { x >>= mip; return x ? x : 1; }

/* The storage view of an sRGB image has the plain format, because sRGB images cannot be written. */
static bool make_view(const Img *m, VkImageViewType type, VkFormat f, VkImageUsageFlags use, uint32_t mip, uint32_t mips, uint32_t layers, VkImageView *out) {
    VkImageViewUsageCreateInfo ui = { VK_STRUCTURE_TYPE_IMAGE_VIEW_USAGE_CREATE_INFO, .usage = use };
    VkImageViewCreateInfo vi = { VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO, .pNext = &ui, .image = m->h, .viewType = type, .format = f,
                                 .subresourceRange = { aspect(m), mip, mips, 0, layers } };
    return gk_ok(vk.CreateImageView(g.dev, &vi, NULL, out), "vkCreateImageView");
}

static bool make_views(Img *m, uint32_t mip, uint32_t mips) {
    const ImageDesc *d = &m->d;
    bool is3d = d->d > 1, arr = d->layers > 1 || d->array;
    VkImageViewType flat = is3d ? VK_IMAGE_VIEW_TYPE_3D : arr ? VK_IMAGE_VIEW_TYPE_2D_ARRAY : VK_IMAGE_VIEW_TYPE_2D;
    VkImageViewType seen = !d->cube ? flat : d->layers > 6 ? VK_IMAGE_VIEW_TYPE_CUBE_ARRAY : VK_IMAGE_VIEW_TYPE_CUBE;
    VkFormat plain = m->f == VK_FORMAT_R8G8B8A8_SRGB ? VK_FORMAT_R8G8B8A8_UNORM : m->f;
    if ((d->usage & USE_SAMPLED) && !make_view(m, seen, m->f, VK_IMAGE_USAGE_SAMPLED_BIT, mip, mips, d->layers, &m->sampled)) return false;
    if ((d->usage & USE_STORAGE) && !make_view(m, flat, plain, VK_IMAGE_USAGE_STORAGE_BIT, mip, 1, d->layers, &m->storage)) return false;
    VkImageUsageFlags tu = d->format == FMT_D32F ? VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT : VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT;
    return !(d->usage & USE_TARGET) || is3d || make_view(m, VK_IMAGE_VIEW_TYPE_2D, m->f, tu, mip, 1, 1, &m->target);
}

/* What a shader finds at handle h: the picture of m. */
static void point(uint32_t h, const Img *m) {
    VkDescriptorImageInfo a = { .imageView = m->sampled, .imageLayout = VK_IMAGE_LAYOUT_GENERAL }, b = { .imageView = m->storage, .imageLayout = VK_IMAGE_LAYOUT_GENERAL };
    VkWriteDescriptorSet w[2];
    uint32_t n = 0;
    if (m->sampled) w[n++] = (VkWriteDescriptorSet){ VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET, .dstSet = g.set, .dstBinding = 0, .dstArrayElement = h, .descriptorCount = 1, .descriptorType = VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE, .pImageInfo = &a };
    if (m->storage) w[n++] = (VkWriteDescriptorSet){ VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET, .dstSet = g.set, .dstBinding = 1, .dstArrayElement = h, .descriptorCount = 1, .descriptorType = VK_DESCRIPTOR_TYPE_STORAGE_IMAGE, .pImageInfo = &b };
    if (n) vk.UpdateDescriptorSets(g.dev, n, w, 0, NULL);
}
static void describe(uint32_t h) { point(h, &imgs[h]); }

/* A handle that somebody kept by mistake leads to black, not to a view that is gone. */
void gk_image_slot_free(uint32_t h) {
    point(h, &imgs[0]);
    taken[h] = false;
    if (h - 1 < first_free) first_free = h - 1;
}

static void destroy(Img *m) {
    if (m->sampled) gk_trash(G_VIEW, (uint64_t)m->sampled, NULL);
    if (m->storage) gk_trash(G_VIEW, (uint64_t)m->storage, NULL);
    if (m->target) gk_trash(G_VIEW, (uint64_t)m->target, NULL);
    if (m->h && !m->parent) gk_trash(G_IMAGE, (uint64_t)m->h, &m->m);
    memset(m, 0, sizeof *m);
}

/* Handle, or 0. `none`: the picture behind handle 0. */
static uint32_t make(const ImageDesc *want, bool none) {
    ImageDesc d = *want;
    if (!d.d) d.d = 1;
    if (!d.layers) d.layers = 1;
    if (d.cube && d.layers < 6) d.layers = 6;
    if (!d.w || !d.h || d.format == FMT_NONE || d.format >= FMT_COUNT) return gk_fail("img_new: bad size or format (%ux%u, format %u)", d.w, d.h, d.format);
    if (d.d > 1 && d.layers > 1) return gk_fail("img_new: a 3D image has no layers");
    if (d.cube && (d.w != d.h || d.layers % 6)) return gk_fail("img_new: a cube is square and has 6 layers");
    uint32_t most = d.w > d.h ? d.w : d.h, full = 1;
    if (d.d > most) most = d.d;
    while (most >> full) full++;
    if (!d.mips || d.mips > full) d.mips = full;
    const Fmt *f = &fmts[d.format];
    bool srgb_store = d.format == FMT_RGBA8_SRGB && (d.usage & USE_STORAGE), depth = d.format == FMT_D32F;
    if (depth && (d.usage & USE_STORAGE)) return gk_fail("img_new: a depth image cannot be a storage image");
    VkImageCreateInfo ii = {
        VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO,
        .flags = (d.cube ? VK_IMAGE_CREATE_CUBE_COMPATIBLE_BIT : 0) | (srgb_store ? VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT | VK_IMAGE_CREATE_EXTENDED_USAGE_BIT : 0),
        .imageType = d.d > 1 ? VK_IMAGE_TYPE_3D : VK_IMAGE_TYPE_2D, .format = f->f, .extent = { d.w, d.h, d.d }, .mipLevels = d.mips, .arrayLayers = d.layers,
        .samples = VK_SAMPLE_COUNT_1_BIT, .tiling = VK_IMAGE_TILING_OPTIMAL,
        .usage = VK_IMAGE_USAGE_TRANSFER_SRC_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT | (d.usage & USE_SAMPLED ? VK_IMAGE_USAGE_SAMPLED_BIT : 0) |
                 (d.usage & USE_STORAGE ? VK_IMAGE_USAGE_STORAGE_BIT : 0) |
                 (d.usage & USE_TARGET ? depth ? VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT : VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT : 0) };
    VkImageFormatProperties p;
    VkResult r = vk.GetPhysicalDeviceImageFormatProperties(g.phys, ii.format, ii.imageType, ii.tiling, ii.usage, ii.flags, &p);
    if (r != VK_SUCCESS) return gk_fail("img_new: this graphics card cannot use format %u this way (usage %u)", d.format, d.usage);
    if (d.w > p.maxExtent.width || d.h > p.maxExtent.height || d.d > p.maxExtent.depth || d.layers > p.maxArrayLayers || d.mips > p.maxMipLevels)
        return gk_fail("img_new: %ux%ux%u with %u layers is too large for this graphics card", d.w, d.h, d.d, d.layers);
    if (!gk_grow(&fresh, &fresh_cap, nfresh + 1, sizeof *fresh)) return 0;
    uint32_t h = none ? 0 : new_handle();
    if (!h && !none) return 0;
    Img *m = &imgs[h];
    *m = (Img){ .d = d, .f = f->f, .bytes = f->bytes, .block = f->block };
    bool ok = gk_ok(vk.CreateImage(g.dev, &ii, NULL, &m->h), "vkCreateImage");
    if (ok) {
        VkMemoryRequirements q;
        vk.GetImageMemoryRequirements(g.dev, m->h, &q);
        ok = gk_alloc(q, KIND_GPU, false, &m->m) && gk_ok(vk.BindImageMemory(g.dev, m->h, m->m.mem, m->m.at), "vkBindImageMemory") && make_views(m, 0, d.mips);
    }
    if (!ok) {
        destroy(m);
        taken[h] = false;
        return 0;
    }
    m->live = true;
    g.made++;
    nlive += !none;
    fresh[nfresh++] = h;
    describe(h);
    return h;
}

uint32_t qvk_img_new(const ImageDesc *want) { return g.up ? make(want, false) : gk_fail("no device"); }

/* 0 stands for "no image". A shader that looks it up all the same shall find black, not a descriptor that nobody wrote: some cards
 * hang on that. */
bool gk_image_init(void) {
    ImageDesc d = { 1, 1, 1, 1, 1, FMT_RGBA8, USE_SAMPLED | USE_STORAGE, 0, 0 };
    make(&d, true);
    return imgs[0].live;
}

uint32_t qvk_img_view(uint32_t img, uint32_t mip) {
    Img *p = gk_img(img);
    if (!p) return 0;
    if (p->parent) return gk_fail("img_view: %u is a view itself", img);
    if (mip >= p->d.mips) return gk_fail("img_view: image %u has only %u mips", img, p->d.mips);
    uint32_t h = new_handle();
    if (!h) return 0;
    Img *m = &imgs[h];
    *m = *p;
    m->m = (Mem){ 0 };
    m->sampled = m->storage = m->target = VK_NULL_HANDLE;
    m->parent = img, m->mip = mip;
    if (!make_views(m, mip, 1)) { destroy(m); taken[h] = false; return 0; }
    g.made++;
    nlive++;
    describe(h);
    return h;
}

void qvk_img_free(uint32_t h) {
    if (!h) return;
    Img *m = gk_img(h);
    if (!m) return;
    for (uint32_t i = 0; i < nfresh; i++)
        if (fresh[i] == h) { fresh[i] = fresh[--nfresh]; break; }
    gk_trash(G_IMG_SLOT, h, NULL);
    destroy(m);
    nlive--;
}

void gk_image_quit(void) {
    nfresh = 0;
    for (uint32_t h = 0; h < MAX_IMAGES; h++)
        if (imgs[h].h) destroy(&imgs[h]);
    free(fresh);
    fresh = NULL, fresh_cap = 0;
    memset(taken, 0, sizeof taken);
    first_free = nlive = 0;
}

/* A new image holds whatever was in that memory: old pictures, NaN, or a broken state of the card's compression. Shaders that
 * mix with the past would keep it for ever, so what they can write starts as 0. */
static void blank(VkCommandBuffer cmd, const Img *m) {
    VkImageSubresourceRange r = { aspect(m), 0, VK_REMAINING_MIP_LEVELS, 0, VK_REMAINING_ARRAY_LAYERS };
    if (m->d.format == FMT_D32F) {
        VkClearDepthStencilValue v = { 0, 0 };
        vk.CmdClearDepthStencilImage(cmd, m->h, VK_IMAGE_LAYOUT_GENERAL, &v, 1, &r);
    } else {
        VkClearColorValue v = { { 0, 0, 0, 0 } };
        vk.CmdClearColorImage(cmd, m->h, VK_IMAGE_LAYOUT_GENERAL, &v, 1, &r);
    }
}

void gk_layouts(VkCommandBuffer cmd) {
    VkImageMemoryBarrier2 b[32];
    const Img *im[32];
    bool cleared = false;
    while (nfresh) {
        uint32_t n = 0;
        while (nfresh && n < 32) {
            const Img *m = im[n] = &imgs[fresh[--nfresh]];
            b[n++] = (VkImageMemoryBarrier2){ VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2, .dstStageMask = VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT,
                .dstAccessMask = VK_ACCESS_2_MEMORY_READ_BIT | VK_ACCESS_2_MEMORY_WRITE_BIT, .oldLayout = VK_IMAGE_LAYOUT_UNDEFINED, .newLayout = VK_IMAGE_LAYOUT_GENERAL,
                .srcQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED, .dstQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED, .image = m->h,
                .subresourceRange = { aspect(m), 0, VK_REMAINING_MIP_LEVELS, 0, VK_REMAINING_ARRAY_LAYERS } };
        }
        VkDependencyInfo di = { VK_STRUCTURE_TYPE_DEPENDENCY_INFO, .imageMemoryBarrierCount = n, .pImageMemoryBarriers = b };
        vk.CmdPipelineBarrier2(cmd, &di);
        for (uint32_t i = 0; i < n; i++)
            if (im[i]->d.usage & (USE_STORAGE | USE_TARGET)) blank(cmd, im[i]), cleared = true;
    }
    if (!cleared) return;
    VkMemoryBarrier2 mb = { VK_STRUCTURE_TYPE_MEMORY_BARRIER_2, .srcStageMask = VK_PIPELINE_STAGE_2_CLEAR_BIT, .srcAccessMask = VK_ACCESS_2_TRANSFER_WRITE_BIT,
                            .dstStageMask = VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT, .dstAccessMask = VK_ACCESS_2_MEMORY_READ_BIT | VK_ACCESS_2_MEMORY_WRITE_BIT };
    VkDependencyInfo di = { VK_STRUCTURE_TYPE_DEPENDENCY_INFO, .memoryBarrierCount = 1, .pMemoryBarriers = &mb };
    vk.CmdPipelineBarrier2(cmd, &di);
}

/* Copies go by the whole image: its mips and layers as one range, layers inside of mips. */
static uint64_t part(uint32_t mip, uint32_t layer) { return (uint64_t)mip << 32 | layer; }
static uint32_t owner(uint32_t h) { return imgs[h].parent ? imgs[h].parent : h; }
static VkCommandBuffer whole(uint32_t h, bool write) { return gk_xfer(ID_IMG(owner(h)), 0, UINT64_MAX, write, 0, 0, 0, false); }

static uint16_t to_half(float v) {
    union { float f; uint32_t u; } x = { v };
    uint32_t s = x.u >> 16 & 0x8000, a = x.u & 0x7fffffff;
    if (a > 0x7f800000) return (uint16_t)(s | 0x7e00);
    if (a >= 0x477ff000) return (uint16_t)(s | 0x7c00); /* rounds to infinity */
    if (a < 0x38800000) return (uint16_t)(s | (uint32_t)lrintf(fabsf(v) * 16777216.0f));
    uint32_t h = (a >> 13) - (112u << 10), rest = a & 0x1fff;
    return (uint16_t)(s | (h + (rest > 0x1000 || (rest == 0x1000 && (h & 1)))));
}

static float from_half(uint16_t h) {
    uint32_t e = h >> 10 & 31, m = h & 1023;
    float v = !e ? (float)m / 16777216.0f : e == 31 ? (m ? NAN : INFINITY) : ldexpf((float)(m | 1024), (int)e - 25);
    return h & 0x8000 ? -v : v;
}

/* Bytes of one mip of one layer, and where it lies. A view stands for its one mip. */
static uint64_t region(const Img *m, uint32_t *mip, uint32_t layer, VkBufferImageCopy *c) {
    if (m->parent && *mip == 0) *mip = m->mip;
    if (*mip >= m->d.mips || layer >= m->d.layers) return gk_fail("the image has no mip %u of layer %u", *mip, layer);
    uint32_t w = size_at(m->d.w, *mip), h = size_at(m->d.h, *mip), d = size_at(m->d.d, *mip);
    *c = (VkBufferImageCopy){ .imageSubresource = { aspect(m), *mip, layer, 1 }, .imageExtent = { w, h, d } };
    return (uint64_t)((w + m->block - 1) / m->block) * ((h + m->block - 1) / m->block) * d * m->bytes;
}

typedef struct { uint32_t x, y, w, h; } Rect;

static uint32_t put(uint32_t img, uint32_t mip, uint32_t layer, const Rect *r, const void *data, uint64_t size, bool floats) {
    Img *m = gk_img(img);
    if (!m) return 1;
    VkBufferImageCopy c;
    uint64_t want = region(m, &mip, layer, &c);
    if (!want) return 1;
    if (r) {
        if (m->d.d > 1 || m->block > 1 || !r->w || !r->h || r->x > c.imageExtent.width || r->y > c.imageExtent.height || r->w > c.imageExtent.width - r->x ||
            r->h > c.imageExtent.height - r->y) { gk_fail("img_put_rect: %ux%u at %u,%u does not fit into mip %u of image %u", r->w, r->h, r->x, r->y, mip, img); return 1; }
        c.imageOffset = (VkOffset3D){ (int32_t)r->x, (int32_t)r->y, 0 };
        c.imageExtent = (VkExtent3D){ r->w, r->h, 1 };
        want = (uint64_t)r->w * r->h * m->bytes;
    }
    bool half = floats && fmts[m->d.format].half;
    if (size != want * (half ? 2 : 1)) {
        gk_fail("img_put: this part of mip %u of image %u has %llu bytes, not %llu", mip, img, (unsigned long long)want * (half ? 2 : 1), (unsigned long long)size);
        return 1;
    }
    if (g.in_pass) { gk_fail("img_put inside of a pass"); return 1; }
    VkBuffer src;
    char *map;
    if (!gk_staging(want, 256, &src, &c.bufferOffset, &map)) return 1;
    if (half) for (uint64_t i = 0; i < want / 2; i++) ((uint16_t *)(void *)map)[i] = to_half(((const float *)data)[i]);
    else memcpy(map, data, want);
    VkCommandBuffer cmd = gk_xfer(ID_IMG(owner(img)), part(mip, layer), part(mip, layer) + 1, true, 0, 0, 0, false);
    if (!cmd) return 1;
    vk.CmdCopyBufferToImage(cmd, src, m->h, VK_IMAGE_LAYOUT_GENERAL, 1, &c);
    return 0;
}
uint32_t qvk_img_put_u8(uint32_t i, uint32_t mip, uint32_t layer, const uint8_t *p, size_t n) { return put(i, mip, layer, NULL, p, n, false); }
uint32_t qvk_img_put_rect_u8(uint32_t i, uint32_t mip, uint32_t layer, uint32_t x, uint32_t y, uint32_t w, uint32_t h, const uint8_t *p, size_t n) { return put(i, mip, layer, &(Rect){ x, y, w, h }, p, n, false); }
uint32_t qvk_img_put_u32(uint32_t i, uint32_t mip, uint32_t layer, const uint32_t *p, size_t n) { return put(i, mip, layer, NULL, p, n * 4, false); }
uint32_t qvk_img_put_rect_u32(uint32_t i, uint32_t mip, uint32_t layer, uint32_t x, uint32_t y, uint32_t w, uint32_t h, const uint32_t *p, size_t n) { return put(i, mip, layer, &(Rect){ x, y, w, h }, p, n * 4, false); }
uint32_t qvk_img_put_f32(uint32_t i, uint32_t mip, uint32_t layer, const float *p, size_t n) { return put(i, mip, layer, NULL, p, n * 4, true); }
uint32_t qvk_img_put_rect_f32(uint32_t i, uint32_t mip, uint32_t layer, uint32_t x, uint32_t y, uint32_t w, uint32_t h, const float *p, size_t n) { return put(i, mip, layer, &(Rect){ x, y, w, h }, p, n * 4, true); }

static uint32_t get(uint32_t img, uint32_t mip, uint32_t layer, void *out, uint64_t size, bool floats) {
    Img *m = gk_img(img);
    if (!m) return 1;
    VkBufferImageCopy c;
    uint64_t want = region(m, &mip, layer, &c);
    if (!want) return 1;
    bool half = floats && fmts[m->d.format].half;
    if (size != want * (half ? 2 : 1)) {
        gk_fail("img_get: mip %u of image %u has %llu bytes, not %llu", mip, img, (unsigned long long)want * (half ? 2 : 1), (unsigned long long)size);
        return 1;
    }
    if (g.in_pass) { gk_fail("img_get inside of a pass"); return 1; }
    GBuf t;
    if (!gk_gbuf(want, KIND_READBACK, 0, &t)) return 1;
    VkCommandBuffer cmd = gk_xfer(ID_IMG(owner(img)), part(mip, layer), part(mip, layer) + 1, false, 0, 0, 0, false);
    bool ok = cmd != NULL;
    if (ok) {
        vk.CmdCopyImageToBuffer(cmd, m->h, VK_IMAGE_LAYOUT_GENERAL, t.h, 1, &c);
        ok = gk_flush();
    }
    if (ok && half) for (uint64_t i = 0; i < want / 2; i++) ((float *)out)[i] = from_half(((const uint16_t *)(const void *)t.m.map)[i]);
    else if (ok) memcpy(out, t.m.map, want);
    gk_trash_buf(&t);
    return !ok;
}
uint32_t qvk_img_get_u8(uint32_t i, uint32_t mip, uint32_t layer, uint8_t *p, size_t n) { return get(i, mip, layer, p, n, false); }
uint32_t qvk_img_get_u32(uint32_t i, uint32_t mip, uint32_t layer, uint32_t *p, size_t n) { return get(i, mip, layer, p, n * 4, false); }
uint32_t qvk_img_get_f32(uint32_t i, uint32_t mip, uint32_t layer, float *p, size_t n) { return get(i, mip, layer, p, n * 4, true); }

static VkFormatFeatureFlags features(const Img *m) {
    VkFormatProperties p;
    vk.GetPhysicalDeviceFormatProperties(g.phys, m->f, &p);
    return p.optimalTilingFeatures;
}

void qvk_img_mips(uint32_t img) {
    Img *m = gk_img(img);
    if (!m) return;
    VkFormatFeatureFlags f = features(m), both = VK_FORMAT_FEATURE_BLIT_SRC_BIT | VK_FORMAT_FEATURE_BLIT_DST_BIT;
    if ((f & both) != both || m->parent) { gk_fail("img_mips: not possible for image %u", img); return; }
    bool smooth = f & VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_LINEAR_BIT;
    for (uint32_t i = 1; i < m->d.mips; i++) {
        /* The copy list sees that each step reads what the one before wrote. */
        VkCommandBuffer cmd = gk_xfer(ID_IMG(img), part(i - 1, 0), part(i, 0), false, ID_IMG(img), part(i, 0), part(i + 1, 0), true);
        if (!cmd) return;
        VkImageBlit b = { { aspect(m), i - 1, 0, m->d.layers }, { { 0, 0, 0 }, { (int32_t)size_at(m->d.w, i - 1), (int32_t)size_at(m->d.h, i - 1), (int32_t)size_at(m->d.d, i - 1) } },
                          { aspect(m), i, 0, m->d.layers }, { { 0, 0, 0 }, { (int32_t)size_at(m->d.w, i), (int32_t)size_at(m->d.h, i), (int32_t)size_at(m->d.d, i) } } };
        vk.CmdBlitImage(cmd, m->h, VK_IMAGE_LAYOUT_GENERAL, m->h, VK_IMAGE_LAYOUT_GENERAL, 1, &b, smooth ? VK_FILTER_LINEAR : VK_FILTER_NEAREST);
    }
}

void qvk_img_clear(uint32_t img, const float *color, size_t n) {
    Img *m = gk_img(img);
    if (!m) return;
    if (m->block > 1) { gk_fail("img_clear: image %u is compressed", img); return; }
    float c[4] = { 0 };
    for (size_t i = 0; i < n && i < 4; i++) c[i] = color[i];
    VkCommandBuffer cmd = whole(img, true);
    if (!cmd) return;
    VkImageSubresourceRange r = { aspect(m), m->mip, m->parent ? 1 : VK_REMAINING_MIP_LEVELS, 0, VK_REMAINING_ARRAY_LAYERS };
    if (m->d.format == FMT_D32F) {
        VkClearDepthStencilValue v = { c[0], 0 };
        vk.CmdClearDepthStencilImage(cmd, m->h, VK_IMAGE_LAYOUT_GENERAL, &v, 1, &r);
        return;
    }
    VkClearColorValue v;
    for (int i = 0; i < 4; i++)
        if (fmts[m->d.format].whole) v.uint32[i] = (uint32_t)c[i];
        else v.float32[i] = c[i];
    vk.CmdClearColorImage(cmd, m->h, VK_IMAGE_LAYOUT_GENERAL, &v, 1, &r);
}

static VkCommandBuffer pair(uint32_t src, uint32_t dst) {
    if (owner(src) == owner(dst)) { gk_fail("copy of image %u to itself", src); return NULL; }
    return gk_xfer(ID_IMG(owner(src)), 0, UINT64_MAX, false, ID_IMG(owner(dst)), 0, UINT64_MAX, true);
}

void qvk_img_copy(uint32_t src, uint32_t dst) {
    Img *s = gk_img(src), *d = s ? gk_img(dst) : NULL;
    if (!d) return;
    if (s->parent || d->parent || s->f != d->f || s->d.w != d->d.w || s->d.h != d->d.h || s->d.d != d->d.d) { gk_fail("img_copy: images %u and %u differ in size or format", src, dst); return; }
    VkCommandBuffer cmd = pair(src, dst);
    if (!cmd) return;
    uint32_t mips = s->d.mips < d->d.mips ? s->d.mips : d->d.mips, layers = s->d.layers < d->d.layers ? s->d.layers : d->d.layers;
    VkImageCopy c[16];
    for (uint32_t i = 0; i < mips && i < 16; i++)
        c[i] = (VkImageCopy){ { aspect(s), i, 0, layers }, { 0, 0, 0 }, { aspect(d), i, 0, layers }, { 0, 0, 0 }, { size_at(s->d.w, i), size_at(s->d.h, i), size_at(s->d.d, i) } };
    vk.CmdCopyImage(cmd, s->h, VK_IMAGE_LAYOUT_GENERAL, d->h, VK_IMAGE_LAYOUT_GENERAL, mips < 16 ? mips : 16, c);
}

void qvk_img_blit(uint32_t src, uint32_t dst) {
    Img *s = gk_img(src), *d = s ? gk_img(dst) : NULL;
    if (!d) return;
    bool depth = s->d.format == FMT_D32F;
    if (!(features(s) & VK_FORMAT_FEATURE_BLIT_SRC_BIT) || !(features(d) & VK_FORMAT_FEATURE_BLIT_DST_BIT) || depth != (d->d.format == FMT_D32F) ||
        fmts[s->d.format].whole != fmts[d->d.format].whole) { gk_fail("img_blit: not possible from image %u to %u", src, dst); return; }
    bool smooth = !depth && !fmts[s->d.format].whole && (features(s) & VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_LINEAR_BIT);
    VkCommandBuffer cmd = pair(src, dst);
    if (!cmd) return;
    uint32_t layers = s->d.layers < d->d.layers ? s->d.layers : d->d.layers;
    VkImageBlit b = { { aspect(s), s->mip, 0, layers }, { { 0, 0, 0 }, { (int32_t)size_at(s->d.w, s->mip), (int32_t)size_at(s->d.h, s->mip), (int32_t)size_at(s->d.d, s->mip) } },
                      { aspect(d), d->mip, 0, layers }, { { 0, 0, 0 }, { (int32_t)size_at(d->d.w, d->mip), (int32_t)size_at(d->d.h, d->mip), (int32_t)size_at(d->d.d, d->mip) } } };
    vk.CmdBlitImage(cmd, s->h, VK_IMAGE_LAYOUT_GENERAL, d->h, VK_IMAGE_LAYOUT_GENERAL, 1, &b, smooth ? VK_FILTER_LINEAR : VK_FILTER_NEAREST);
}
