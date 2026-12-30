/* Memory blocks, buffers, staging, and things that wait to be freed. */
#include <stdlib.h>
#include <string.h>
#include "qvk.h"

#define BLOCK_SIZE (64ull << 20)
#define HOST_BLOCK (16ull << 20)
#define NEAR_MOST (8ull << 20)

typedef struct { uint64_t at, size; } Range;
typedef struct {
    VkDeviceMemory mem;
    char *map;
    uint64_t size;
    uint32_t type, nfree, cap;
    bool linear;
    Range *free; /* sorted, never touching each other */
} Block;

static Block *blocks;
static uint32_t nblocks, blocks_cap;
static Buf *bufs;
static uint32_t nbufs, bufs_cap;
static Garbage *trash;
static uint32_t ntrash, trash_cap;
static uint64_t used, peak; /* bytes that are handed out, and the most of them since somebody asked */

static uint64_t up(uint64_t x, uint64_t align) { return align ? (x + align - 1) / align * align : x; }

/* The best memory type at or after rank `skip`: it has what is needed, and little that is not. */
static uint32_t pick_type(uint32_t bits, uint32_t kind, uint32_t skip) {
    const uint32_t local = VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT, vis = VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT,
                   coh = VK_MEMORY_PROPERTY_HOST_COHERENT_BIT, cached = VK_MEMORY_PROPERTY_HOST_CACHED_BIT,
                   straight = VK_MEMORY_PROPERTY_DEVICE_COHERENT_BIT_AMD | VK_MEMORY_PROPERTY_DEVICE_UNCACHED_BIT_AMD,
                   odd = (kind == KIND_MARKS && g.trail & TRAIL_STRAIGHT ? 0 : straight) | VK_MEMORY_PROPERTY_PROTECTED_BIT | VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT;
    uint32_t done = 0;
    for (;;) {
        int best = -1;
        uint32_t at = UINT32_MAX;
        for (uint32_t i = 0; i < g.mem.memoryTypeCount; i++) {
            uint32_t f = g.mem.memoryTypes[i].propertyFlags;
            if (!(bits >> i & 1) || (done >> i & 1) || (f & odd)) continue;
            if (kind != KIND_GPU && (f & (vis | coh)) != (vis | coh)) continue;
            int s = kind == KIND_GPU      ? (f & local ? 8 : 0) + (f & vis ? 0 : 2)
                    : kind == KIND_UPLOAD ? (f & local ? 0 : 4) + (f & cached ? 0 : 1)
                    : kind == KIND_NEAR   ? (f & local ? 8 : 0) + (f & cached ? 0 : 1)
                    : kind == KIND_MARKS  ? (f & straight ? 16 : 0) + (f & VK_MEMORY_PROPERTY_DEVICE_UNCACHED_BIT_AMD ? 8 : 0) + (f & local ? 0 : 2)
                                          : (f & cached ? 8 : 0) + (f & local ? 0 : 2);
            if (s > best) best = s, at = i;
        }
        if (at == UINT32_MAX || !skip--) return at;
        done |= 1u << at;
    }
}

static bool take(uint32_t b, uint64_t size, uint64_t align, Mem *out) {
    Block *k = &blocks[b];
    for (uint32_t i = 0; i < k->nfree; i++) {
        Range r = k->free[i];
        uint64_t at = up(r.at, align), pad = at - r.at;
        if (r.size < pad || r.size - pad < size) continue;
        uint64_t rest = r.size - pad - size;
        if (pad && rest) {
            if (!gk_grow(&k->free, &k->cap, k->nfree + 1, sizeof(Range))) return false;
            memmove(k->free + i + 1, k->free + i, (k->nfree - i) * sizeof(Range));
            k->nfree++;
            k->free[i].size = pad;
            k->free[i + 1] = (Range){ at + size, rest };
        } else if (pad) k->free[i].size = pad;
        else if (rest) k->free[i] = (Range){ at + size, rest };
        else memmove(k->free + i, k->free + i + 1, (--k->nfree - i) * sizeof(Range));
        *out = (Mem){ b, at, size, k->mem, k->map ? k->map + at : NULL };
        used += size;
        if (used > peak) peak = used;
        return true;
    }
    return false;
}

bool gk_alloc(VkMemoryRequirements r, uint32_t kind, bool linear, Mem *out) {
    uint64_t want = kind == KIND_GPU ? BLOCK_SIZE : HOST_BLOCK;
    if (r.size > want / 2) want = r.size;
    VkResult last = VK_ERROR_OUT_OF_DEVICE_MEMORY;
    for (uint32_t rank = 0;; rank++) {
        uint32_t type = pick_type(r.memoryTypeBits, kind, rank);
        if (type == UINT32_MAX) break;
        /* On some devices all memory is of one type, but only some blocks are mapped. */
        for (uint32_t i = 0; i < nblocks; i++)
            if (blocks[i].mem && blocks[i].type == type && blocks[i].linear == linear && !blocks[i].map == (kind == KIND_GPU) && take(i, r.size, r.alignment, out)) return true;
        uint32_t b = 0;
        while (b < nblocks && blocks[b].mem) b++;
        if (b == nblocks) {
            if (!gk_grow(&blocks, &blocks_cap, nblocks + 1, sizeof(Block))) return false;
            nblocks++;
        }
        VkMemoryAllocateFlagsInfo fi = { VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO, .flags = VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT };
        VkMemoryAllocateInfo ai = { VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO, .pNext = linear ? &fi : NULL, .memoryTypeIndex = type };
        VkDeviceMemory m = VK_NULL_HANDLE;
        /* A nearly full card may still have room for a small block. */
        for (uint64_t size = want;; size = size > 1u << 20 ? size / 2 : 0) {
            ai.allocationSize = size < r.size ? r.size : size;
            last = vk.AllocateMemory(g.dev, &ai, NULL, &m);
            if (last == VK_SUCCESS || ai.allocationSize == r.size) break;
        }
        if (last != VK_SUCCESS) continue;
        g.made++;
        void *map = NULL;
        if (kind != KIND_GPU && !gk_ok(vk.MapMemory(g.dev, m, 0, VK_WHOLE_SIZE, 0, &map), "vkMapMemory")) {
            vk.FreeMemory(g.dev, m, NULL);
            return false;
        }
        Block *k = &blocks[b];
        if (!gk_grow(&k->free, &k->cap, 1, sizeof(Range))) { vk.FreeMemory(g.dev, m, NULL); return false; }
        k->mem = m, k->map = map, k->size = ai.allocationSize, k->type = type, k->linear = linear;
        k->nfree = 1, k->free[0] = (Range){ 0, ai.allocationSize };
        return take(b, r.size, r.alignment, out);
    }
    return gk_fail("no memory for %llu KB: %s", (unsigned long long)(r.size >> 10), gk_result(last)) != 0;
}

void gk_mem_free(Mem *m) {
    if (!m->mem) return;
    used -= m->size;
    Block *k = &blocks[m->block];
    uint32_t i = 0;
    while (i < k->nfree && k->free[i].at < m->at) i++;
    bool left = i && k->free[i - 1].at + k->free[i - 1].size == m->at, right = i < k->nfree && m->at + m->size == k->free[i].at;
    if (left && right) {
        k->free[i - 1].size += m->size + k->free[i].size;
        memmove(k->free + i, k->free + i + 1, (--k->nfree - i) * sizeof(Range));
    } else if (left) k->free[i - 1].size += m->size;
    else if (right) k->free[i].at = m->at, k->free[i].size += m->size;
    else if (gk_grow(&k->free, &k->cap, k->nfree + 1, sizeof(Range))) {
        memmove(k->free + i + 1, k->free + i, (k->nfree++ - i) * sizeof(Range));
        k->free[i] = (Range){ m->at, m->size };
    }
    /* Give empty blocks back, except one of the usual size of each sort. */
    if (k->nfree == 1 && k->free[0].size == k->size) {
        bool spare = k->size > BLOCK_SIZE;
        for (uint32_t b = 0; b < nblocks && !spare; b++) {
            Block *o = &blocks[b];
            spare = o != k && o->mem && o->type == k->type && o->linear == k->linear && !o->map == !k->map && o->nfree == 1 && o->free[0].size == o->size;
        }
        if (spare) {
            vk.FreeMemory(g.dev, k->mem, NULL);
            k->mem = VK_NULL_HANDLE, k->map = NULL, k->nfree = 0;
        }
    }
    m->mem = VK_NULL_HANDLE;
}

bool gk_gbuf(uint64_t size, uint32_t kind, VkBufferUsageFlags extra, GBuf *out) {
    memset(out, 0, sizeof *out);
    if (size > g.max_buffer) return gk_fail("a buffer of %llu MB is too large for this graphics card", (unsigned long long)(size >> 20)) != 0;
    VkBufferCreateInfo bi = {
        VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO, .size = up(size ? size : 4, 4),
        .usage = VK_BUFFER_USAGE_TRANSFER_SRC_BIT | VK_BUFFER_USAGE_TRANSFER_DST_BIT | VK_BUFFER_USAGE_STORAGE_BUFFER_BIT |
                 VK_BUFFER_USAGE_INDEX_BUFFER_BIT | VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT | VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT |
                 (g.rt ? VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT_KHR : 0) | extra };
    if (!gk_ok(vk.CreateBuffer(g.dev, &bi, NULL, &out->h), "vkCreateBuffer")) return false;
    VkMemoryRequirements r;
    vk.GetBufferMemoryRequirements(g.dev, out->h, &r);
    if (r.alignment < 256) r.alignment = 256;
    if (!gk_alloc(r, kind, true, &out->m) || !gk_ok(vk.BindBufferMemory(g.dev, out->h, out->m.mem, out->m.at), "vkBindBufferMemory")) {
        vk.DestroyBuffer(g.dev, out->h, NULL);
        gk_mem_free(&out->m);
        out->h = VK_NULL_HANDLE;
        return false;
    }
    VkBufferDeviceAddressInfo ai = { VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO, .buffer = out->h };
    out->addr = vk.GetBufferDeviceAddress(g.dev, &ai);
    out->size = bi.size;
    g.made++;
    return true;
}

/* Things freed now may still be used by what was sent or is being recorded, so they wait for the next submission to finish. */
void gk_trash(GarbageKind kind, uint64_t h, const Mem *m) {
    if (!gk_grow(&trash, &trash_cap, ntrash + 1, sizeof(Garbage))) return;
    trash[ntrash++] = (Garbage){ kind, g.sent + 1, h, m ? *m : (Mem){ 0 } };
}

void gk_trash_buf(GBuf *b) {
    if (b->h) gk_trash(G_BUF, (uint64_t)b->h, &b->m);
    memset(b, 0, sizeof *b);
}

void gk_collect(bool all) {
    if (!ntrash) return;
    uint64_t done = UINT64_MAX;
    if (!all && vk.GetSemaphoreCounterValue(g.dev, g.timeline, &done) != VK_SUCCESS) return;
    uint32_t keep = 0;
    for (uint32_t i = 0; i < ntrash; i++) {
        Garbage t = trash[i];
        if (t.when > done) { trash[keep++] = t; continue; }
        switch (t.kind) {
        case G_BUF: vk.DestroyBuffer(g.dev, (VkBuffer)t.h, NULL); break;
        case G_IMAGE: vk.DestroyImage(g.dev, (VkImage)t.h, NULL); break;
        case G_VIEW: vk.DestroyImageView(g.dev, (VkImageView)t.h, NULL); break;
        case G_PIPE: vk.DestroyPipeline(g.dev, (VkPipeline)t.h, NULL); break;
        case G_ACCEL: vk.DestroyAccelerationStructureKHR(g.dev, (VkAccelerationStructureKHR)t.h, NULL); break;
        case G_IMG_SLOT: gk_image_slot_free((uint32_t)t.h); break;
        case G_TLAS_SLOT: gk_tlas_slot_free((uint32_t)t.h); break;
        }
        gk_mem_free(&t.m);
    }
    ntrash = keep;
}

bool gk_ring(Ring *r, uint32_t kind, uint64_t size, uint64_t align, uint64_t *at) {
    const uint64_t most = 32ull << 20;
    uint64_t a = up(r->at, align);
    if (!r->b.h || a + size > r->b.size) {
        uint64_t n = r->b.size ? r->b.size * 2 : 4ull << 20;
        if (n > most) n = most;
        if (n < size) n = size;
        r->spilled += r->b.size;
        gk_trash_buf(&r->b);
        if (!gk_gbuf(n, kind, 0, &r->b)) return false;
        a = 0;
    }
    r->at = a + size;
    *at = a;
    return true;
}

bool gk_staging(uint64_t size, uint64_t align, VkBuffer *buf, uint64_t *at, char **map) {
    if (!gk_open_slot()) return false;
    /* Loading a map may stage hundreds of megabytes: send them in parts. */
    if (g.slot[g.cur].up.spilled > 192ull << 20 && !g.in_pass && !gk_flush()) return false;
    if (!gk_open_slot()) return false;
    Ring *r = &g.slot[g.cur].up;
    if (!gk_ring(r, KIND_UPLOAD, size, align, at)) return false;
    *buf = r->b.h;
    *map = r->b.m.map + *at;
    return true;
}

Buf *gk_buf(uint32_t h) {
    if (h && h <= nbufs && bufs[h - 1].live) return &bufs[h - 1];
    gk_fail("there is no buffer %u", h);
    return NULL;
}

uint32_t qvk_buf_new(uint64_t size, uint32_t kind) {
    if (!g.up) return gk_fail("no device");
    if (kind > KIND_READBACK) return gk_fail("buf_new: unknown kind %u", kind);
    uint32_t h = 0;
    while (h < nbufs && bufs[h].live) h++;
    /* Tables of the frame are read by every pixel: over the bus that would cost more than the shader itself. Only 256 MB of a
     * card may be open to the CPU, so large ones stay in its own memory. */
    uint32_t where = kind == KIND_UPLOAD && size <= NEAR_MOST ? KIND_NEAR : kind;
    if (!gk_grow(&bufs, &bufs_cap, h + 1, sizeof(Buf)) || !gk_gbuf(size, where, 0, &bufs[h].b)) return 0;
    if (h == nbufs) nbufs++;
    bufs[h].kind = kind, bufs[h].live = true;
    /* A card gives memory with whatever was in it. Nobody shall depend on that. */
    if (kind != KIND_GPU) memset(bufs[h].b.m.map, 0, bufs[h].b.size);
    else if (!g.in_pass) qvk_buf_fill(h + 1, 0, bufs[h].b.size, 0);
    return h + 1;
}

void qvk_buf_free(uint32_t h) {
    if (!h) return;
    Buf *b = gk_buf(h);
    if (!b) return;
    gk_trash_buf(&b->b);
    b->live = false;
}

uint64_t qvk_buf_addr(uint32_t h) { Buf *b = gk_buf(h); return b ? b->b.addr : 0; }

static bool inside(const Buf *b, uint64_t at, uint64_t size, const char *what) {
    if (size <= b->b.size && at <= b->b.size - size) return true;
    return gk_fail("%s: %llu bytes at %llu are outside of a buffer of %llu", what, (unsigned long long)size, (unsigned long long)at,
                   (unsigned long long)b->b.size) != 0;
}

static uint32_t put(uint32_t h, uint64_t at, const void *data, uint64_t size) {
    Buf *b = gk_buf(h);
    if (!b || !inside(b, at, size, "buf_put")) return 1;
    if (!size) return 0;
    if (b->kind != KIND_GPU) { memcpy(b->b.m.map + at, data, size); return 0; }
    if (g.in_pass) { gk_fail("buf_put to a GPU buffer inside of a pass"); return 1; }
    VkBuffer src;
    uint64_t from;
    char *map;
    if (!gk_staging(size, 16, &src, &from, &map)) return 1;
    memcpy(map, data, size);
    VkCommandBuffer cmd = gk_xfer(ID_BUF(h), at, at + size, true, 0, 0, 0, false);
    if (!cmd) return 1;
    VkBufferCopy c = { from, at, size };
    vk.CmdCopyBuffer(cmd, src, b->b.h, 1, &c);
    return 0;
}
uint32_t qvk_buf_put_u8(uint32_t h, uint64_t at, const uint8_t *p, size_t n) { return put(h, at, p, n); }
uint32_t qvk_buf_put_u32(uint32_t h, uint64_t at, const uint32_t *p, size_t n) { return put(h, at, p, n * 4); }
uint32_t qvk_buf_put_f32(uint32_t h, uint64_t at, const float *p, size_t n) { return put(h, at, p, n * 4); }

static uint32_t get(uint32_t h, uint64_t at, void *out, uint64_t size) {
    Buf *b = gk_buf(h);
    if (!b || !inside(b, at, size, "buf_get")) return 1;
    if (!size) return 0;
    if (g.in_pass) { gk_fail("buf_get inside of a pass"); return 1; }
    if (b->kind != KIND_GPU) {
        if (!gk_flush()) return 1;
        memcpy(out, b->b.m.map + at, size);
        return 0;
    }
    GBuf t;
    if (!gk_gbuf(size, KIND_READBACK, 0, &t)) return 1;
    VkCommandBuffer cmd = gk_xfer(ID_BUF(h), at, at + size, false, 0, 0, 0, false);
    bool ok = cmd != NULL;
    if (ok) {
        VkBufferCopy c = { at, 0, size };
        vk.CmdCopyBuffer(cmd, b->b.h, t.h, 1, &c);
        ok = gk_flush();
        if (ok) memcpy(out, t.m.map, size);
    }
    gk_trash_buf(&t);
    return !ok;
}
uint32_t qvk_buf_get_u8(uint32_t h, uint64_t at, uint8_t *p, size_t n) { return get(h, at, p, n); }
uint32_t qvk_buf_get_u32(uint32_t h, uint64_t at, uint32_t *p, size_t n) { return get(h, at, p, n * 4); }
uint32_t qvk_buf_get_f32(uint32_t h, uint64_t at, float *p, size_t n) { return get(h, at, p, n * 4); }

static uint32_t peek(uint32_t h, uint64_t at, void *out, uint64_t size) {
    Buf *b = gk_buf(h);
    if (!b || !inside(b, at, size, "buf_peek")) return 1;
    if (b->kind == KIND_GPU) { gk_fail("buf_peek: the CPU cannot see a GPU buffer"); return 1; }
    memcpy(out, b->b.m.map + at, size);
    return 0;
}
uint32_t qvk_buf_peek_u32(uint32_t h, uint64_t at, uint32_t *p, size_t n) { return peek(h, at, p, n * 4); }
uint32_t qvk_buf_peek_f32(uint32_t h, uint64_t at, float *p, size_t n) { return peek(h, at, p, n * 4); }

void qvk_buf_fill(uint32_t h, uint64_t at, uint64_t size, uint32_t value) {
    Buf *b = gk_buf(h);
    if (!b || !size || !inside(b, at, size, "buf_fill")) return;
    if ((at | size) & 3) { gk_fail("buf_fill: offset and size must be multiples of 4"); return; }
    VkCommandBuffer cmd = gk_xfer(ID_BUF(h), at, at + size, true, 0, 0, 0, false);
    if (cmd) vk.CmdFillBuffer(cmd, b->b.h, at, size, value);
}

void qvk_buf_copy(uint32_t src, uint64_t src_at, uint32_t dst, uint64_t dst_at, uint64_t size) {
    Buf *s = gk_buf(src), *d = s ? gk_buf(dst) : NULL;
    if (!d || !size || !inside(s, src_at, size, "buf_copy") || !inside(d, dst_at, size, "buf_copy")) return;
    if (src == dst && src_at < dst_at + size && dst_at < src_at + size) { gk_fail("buf_copy: the parts overlap"); return; }
    VkCommandBuffer cmd = gk_xfer(ID_BUF(src), src_at, src_at + size, false, ID_BUF(dst), dst_at, dst_at + size, true);
    VkBufferCopy c = { src_at, dst_at, size };
    if (cmd) vk.CmdCopyBuffer(cmd, s->b.h, d->b.h, 1, &c);
}

void gk_memory_quit(void) {
    for (uint32_t i = 0; i < nbufs; i++)
        if (bufs[i].live) gk_trash_buf(&bufs[i].b);
    gk_collect(true);
    for (uint32_t i = 0; i < nblocks; i++) {
        if (blocks[i].mem) vk.FreeMemory(g.dev, blocks[i].mem, NULL);
        free(blocks[i].free);
    }
    free(blocks), free(bufs), free(trash);
    blocks = NULL, bufs = NULL, trash = NULL;
    nblocks = blocks_cap = nbufs = bufs_cap = ntrash = trash_cap = 0;
    used = peak = 0;
}

void gk_memory_stats(Stats *s) {
    for (uint32_t i = 0; i < nblocks; i++) {
        if (!blocks[i].mem) continue;
        s->allocations++;
        s->memory += blocks[i].size;
        for (uint32_t k = 0; k < blocks[i].nfree; k++) s->memory -= blocks[i].free[k].size;
    }
    for (uint32_t i = 0; i < nbufs; i++) s->buffers += bufs[i].live;
    s->garbage = ntrash;
    s->peak = peak;
    peak = used;
}
