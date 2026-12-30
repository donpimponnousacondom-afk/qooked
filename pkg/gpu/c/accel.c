/* Acceleration structures for ray queries. */
#include <stdlib.h>
#include <string.h>
#include "qvk.h"

static Blas *blases;
static uint32_t nblas, blas_cap;
static Tlas tlases[MAX_TLAS];
static bool taken[MAX_TLAS];

static bool ready(void) {
    if (!g.up) return gk_fail("no device") != 0;
    return g.rt || gk_fail("this graphics card has no ray queries") != 0;
}

static Blas *find(uint32_t h) {
    if (h && h <= nblas && blases[h - 1].live) return &blases[h - 1];
    gk_fail("there is no bottom-level structure %u", h);
    return NULL;
}

static Tlas *find_tlas(uint32_t h) {
    if (h && h < MAX_TLAS && tlases[h].live) return &tlases[h];
    gk_fail("there is no top-level structure %u", h);
    return NULL;
}

static bool make(uint64_t size, VkAccelerationStructureTypeKHR type, GBuf *b, VkAccelerationStructureKHR *h, uint64_t *addr) {
    if (!gk_gbuf(size, KIND_GPU, VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_STORAGE_BIT_KHR, b)) return false;
    VkAccelerationStructureCreateInfoKHR ci = { VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_KHR, .buffer = b->h, .size = size, .type = type };
    if (!gk_ok(vk.CreateAccelerationStructureKHR(g.dev, &ci, NULL, h), "vkCreateAccelerationStructureKHR")) { gk_trash_buf(b); *h = VK_NULL_HANDLE; return false; }
    VkAccelerationStructureDeviceAddressInfoKHR ai = { VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR, .accelerationStructure = *h };
    if (addr) *addr = vk.GetAccelerationStructureDeviceAddressKHR(g.dev, &ai);
    g.made++;
    return true;
}

static VkBuildAccelerationStructureFlagsKHR build_flags(uint32_t f) {
    return (f & BLAS_FAST_BUILD ? VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_BUILD_BIT_KHR : VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_TRACE_BIT_KHR) |
           (f & BLAS_UPDATABLE ? VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_UPDATE_BIT_KHR : 0) | (f & BLAS_COMPACT ? VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_COMPACTION_BIT_KHR : 0) |
           ((f & BLAS_POSITIONS) && g.posfetch ? VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_DATA_ACCESS_KHR : 0);
}

static void translate(const Geom *in, size_t n, VkAccelerationStructureGeometryKHR *out) {
    for (size_t i = 0; i < n; i++) {
        out[i] = (VkAccelerationStructureGeometryKHR){ VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_KHR, .geometryType = VK_GEOMETRY_TYPE_TRIANGLES_KHR,
                                                       .flags = in[i].is_opaque ? VK_GEOMETRY_OPAQUE_BIT_KHR : 0 };
        VkAccelerationStructureGeometryTrianglesDataKHR *t = &out[i].geometry.triangles;
        t->sType = VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR, t->pNext = NULL;
        t->vertexFormat = VK_FORMAT_R32G32B32_SFLOAT;
        t->vertexData.deviceAddress = in[i].vertex_addr;
        t->vertexStride = in[i].stride;
        t->maxVertex = in[i].vertices ? in[i].vertices - 1 : 0;
        t->indexType = in[i].index_addr ? VK_INDEX_TYPE_UINT32 : VK_INDEX_TYPE_NONE_KHR;
        t->indexData.deviceAddress = in[i].index_addr;
        t->transformData.deviceAddress = 0;
    }
}

static bool sound(const Geom *q, size_t n, const char *what) {
    if (!n || n > 0xffff) return gk_fail("%s: %zu geometries", what, n) != 0;
    for (size_t i = 0; i < n; i++)
        if (q[i].stride < 12 || (q[i].stride & 3) || (q[i].triangles && !q[i].vertices) || (!q[i].index_addr && q[i].vertices / 3 < q[i].triangles && q[i].vertex_addr))
            return gk_fail("%s: geometry %zu has %u triangles, %u vertices, stride %u", what, i, q[i].triangles, q[i].vertices, q[i].stride) != 0;
    return true;
}

uint32_t qvk_blas_new(const Geom *q, size_t n, uint32_t flags) {
    if (!ready() || !sound(q, n, "blas_new")) return 0;
    if ((flags & BLAS_UPDATABLE) && (flags & BLAS_COMPACT)) return gk_fail("blas_new: UPDATABLE and COMPACT do not go together");
    VkAccelerationStructureGeometryKHR *vg = calloc(n, sizeof *vg);
    uint32_t *tris = calloc(n, 2 * sizeof *tris), h = 0; /* the most triangles, then those of the last build */
    if (!vg || !tris) { free(vg), free(tris); return gk_fail("out of memory"); }
    translate(q, n, vg);
    for (size_t i = 0; i < n; i++) tris[i] = q[i].triangles;
    VkAccelerationStructureBuildGeometryInfoKHR bi = { VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR, .type = VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR,
                                                       .flags = build_flags(flags), .geometryCount = (uint32_t)n, .pGeometries = vg };
    VkAccelerationStructureBuildSizesInfoKHR s = { .sType = VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR };
    vk.GetAccelerationStructureBuildSizesKHR(g.dev, VK_ACCELERATION_STRUCTURE_BUILD_TYPE_DEVICE_KHR, &bi, tris, &s);
    free(vg);
    while (h < nblas && blases[h].live) h++;
    Blas b = { .scratch_build = s.buildScratchSize, .scratch_update = s.updateScratchSize, .flags = flags, .ngeom = (uint32_t)n, .tris = tris, .live = true };
    if (!gk_grow(&blases, &blas_cap, h + 1, sizeof(Blas)) || !make(s.accelerationStructureSize, VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR, &b.b, &b.h, &b.addr)) { free(tris); return 0; }
    if (h == nblas) nblas++;
    blases[h] = b;
    return h + 1;
}

static bool scratch(uint64_t size, uint64_t *addr) {
    uint64_t at;
    if (!gk_open_slot()) return false;
    Ring *r = &g.slot[g.cur].scratch;
    /* Buffers start at 256 bytes, but a card may want more for the address. */
    if (!gk_ring(r, KIND_GPU, size + g.scratch_align, 256, &at)) return false;
    *addr = (r->b.addr + at + g.scratch_align - 1) / g.scratch_align * g.scratch_align;
    return true;
}

uint32_t qvk_blas_build(uint32_t blas, const Geom *q, size_t n, uint32_t update) {
    Blas *b = ready() ? find(blas) : NULL;
    if (!b || !sound(q, n, "blas_build")) return 1;
    if (g.in_pass) { gk_fail("blas_build inside of a pass"); return 1; }
    if (n != b->ngeom) { gk_fail("blas_build: %zu geometries, but blas_new had %u", n, b->ngeom); return 1; }
    if (update && (!(b->flags & BLAS_UPDATABLE) || !b->built)) { gk_fail("blas_build: %s", b->built ? "blas_new was not told BLAS_UPDATABLE" : "update before the first build"); return 1; }
    if (b->compact) { gk_fail("blas_build: structure %u was compacted", blas); return 1; }
    for (size_t i = 0; i < n; i++)
        if (q[i].triangles > b->tris[i] || (q[i].triangles && !q[i].vertex_addr)) { gk_fail("blas_build: geometry %zu has %u triangles, room for %u", i, q[i].triangles, b->tris[i]); return 1; }
    for (size_t i = 0; update && i < n; i++)
        if (q[i].triangles != b->tris[n + i]) { gk_fail("blas_build: an update of geometry %zu with %u triangles, it was built with %u", i, q[i].triangles, b->tris[n + i]); return 1; }
    VkAccelerationStructureGeometryKHR *vg = calloc(n, sizeof *vg);
    VkAccelerationStructureBuildRangeInfoKHR *vr = calloc(n, sizeof *vr);
    uint64_t sc = 0;
    VkCommandBuffer cmd = vg && vr && scratch(update ? b->scratch_update : b->scratch_build, &sc) ? gk_cmd() : NULL;
    if (cmd) {
        gk_layouts(cmd);
        /* Builds side by side need no barrier, building the same one twice does. */
        if (g.dirty || g.nxfer || (g.nbuilds && b->batch == g.batch)) gk_full_barrier(cmd);
        translate(q, n, vg);
        for (size_t i = 0; i < n; i++) vr[i].primitiveCount = b->tris[n + i] = q[i].triangles;
        VkAccelerationStructureBuildGeometryInfoKHR bi = {
            VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR, .type = VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR, .flags = build_flags(b->flags),
            .mode = update ? VK_BUILD_ACCELERATION_STRUCTURE_MODE_UPDATE_KHR : VK_BUILD_ACCELERATION_STRUCTURE_MODE_BUILD_KHR, .srcAccelerationStructure = update ? b->h : VK_NULL_HANDLE,
            .dstAccelerationStructure = b->h, .geometryCount = (uint32_t)n, .pGeometries = vg, .scratchData.deviceAddress = sc };
        const VkAccelerationStructureBuildRangeInfoKHR *rp = vr;
        vk.CmdBuildAccelerationStructuresKHR(cmd, 1, &bi, &rp);
        b->built = true, b->batch = g.batch;
        g.nbuilds++;
    }
    free(vg), free(vr);
    return !cmd;
}

uint64_t qvk_blas_addr(uint32_t blas) { Blas *b = find(blas); return b ? b->addr : 0; }

static void drop(Blas *b) {
    if (b->h) gk_trash(G_ACCEL, (uint64_t)b->h, NULL);
    gk_trash_buf(&b->b);
    free(b->tris);
    memset(b, 0, sizeof *b);
}

void qvk_blas_free(uint32_t blas) {
    if (!blas) return;
    Blas *b = find(blas);
    if (b) drop(b);
}

uint32_t qvk_blas_compact(void) {
    if (!ready()) return 1;
    uint32_t n = 0;
    for (uint32_t i = 0; i < nblas; i++) n += blases[i].live && blases[i].built && !blases[i].compact && (blases[i].flags & BLAS_COMPACT);
    if (!n) return 0;
    if (g.in_pass) { gk_fail("blas_compact inside of a pass"); return 1; }
    uint32_t *which = malloc(n * sizeof *which), k = 0;
    uint64_t *size = calloc(n, sizeof *size);
    VkAccelerationStructureKHR *hs = malloc(n * sizeof *hs);
    VkQueryPool qp = VK_NULL_HANDLE;
    VkQueryPoolCreateInfo qi = { VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO, .queryType = VK_QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR, .queryCount = n };
    VkCommandBuffer cmd = which && size && hs && gk_ok(vk.CreateQueryPool(g.dev, &qi, NULL, &qp), "vkCreateQueryPool") ? gk_cmd() : NULL;
    bool ok = cmd != NULL;
    if (ok) {
        for (uint32_t i = 0; i < nblas; i++)
            if (blases[i].live && blases[i].built && !blases[i].compact && (blases[i].flags & BLAS_COMPACT)) which[k] = i, hs[k++] = blases[i].h;
        gk_full_barrier(cmd);
        vk.ResetQueryPool(g.dev, qp, 0, n);
        vk.CmdWriteAccelerationStructuresPropertiesKHR(cmd, n, hs, VK_QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR, qp, 0);
        ok = gk_flush() && gk_ok(vk.GetQueryPoolResults(g.dev, qp, 0, n, n * 8, size, 8, VK_QUERY_RESULT_64_BIT | VK_QUERY_RESULT_WAIT_BIT), "vkGetQueryPoolResults");
    }
    cmd = ok ? gk_cmd() : NULL;
    for (uint32_t i = 0; cmd && i < n; i++) {
        Blas *b = &blases[which[i]];
        GBuf nb;
        VkAccelerationStructureKHR nh;
        uint64_t addr;
        b->compact = true;
        if (size[i] >= b->b.size) continue;
        if (!make(size[i], VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR, &nb, &nh, &addr)) { b->compact = false; ok = false; break; }
        VkCopyAccelerationStructureInfoKHR ci = { VK_STRUCTURE_TYPE_COPY_ACCELERATION_STRUCTURE_INFO_KHR, .src = b->h, .dst = nh, .mode = VK_COPY_ACCELERATION_STRUCTURE_MODE_COMPACT_KHR };
        vk.CmdCopyAccelerationStructureKHR(cmd, &ci);
        g.nbuilds++;
        gk_trash(G_ACCEL, (uint64_t)b->h, NULL);
        gk_trash_buf(&b->b);
        b->h = nh, b->b = nb, b->addr = addr, b->batch = g.batch;
    }
    if (cmd) ok = gk_flush() && ok;
    if (qp) vk.DestroyQueryPool(g.dev, qp, NULL);
    free(which), free(size), free(hs);
    return !ok;
}

static void tlas_sizes(uint32_t max, VkAccelerationStructureBuildSizesInfoKHR *s, VkAccelerationStructureGeometryKHR *geo, VkAccelerationStructureBuildGeometryInfoKHR *bi) {
    *geo = (VkAccelerationStructureGeometryKHR){ VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_KHR, .geometryType = VK_GEOMETRY_TYPE_INSTANCES_KHR };
    geo->geometry.instances = (VkAccelerationStructureGeometryInstancesDataKHR){ .sType = VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR };
    *bi = (VkAccelerationStructureBuildGeometryInfoKHR){ VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR, .type = VK_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR,
                                                         .flags = VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_TRACE_BIT_KHR, .geometryCount = 1, .pGeometries = geo };
    *s = (VkAccelerationStructureBuildSizesInfoKHR){ .sType = VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR };
    vk.GetAccelerationStructureBuildSizesKHR(g.dev, VK_ACCELERATION_STRUCTURE_BUILD_TYPE_DEVICE_KHR, bi, &max, s);
}

uint32_t qvk_tlas_new(uint32_t max) {
    if (!ready()) return 0;
    uint32_t h = 1;
    while (h < MAX_TLAS && taken[h]) h++;
    if (h == MAX_TLAS) return gk_fail("more than %d top-level structures", MAX_TLAS - 1);
    VkAccelerationStructureBuildSizesInfoKHR s;
    VkAccelerationStructureGeometryKHR geo;
    VkAccelerationStructureBuildGeometryInfoKHR bi;
    if (!max) max = 1;
    tlas_sizes(max, &s, &geo, &bi);
    Tlas t = { .scratch = s.buildScratchSize, .max = max, .live = true };
    if (!make(s.accelerationStructureSize, VK_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR, &t.b, &t.h, NULL)) return 0;
    tlases[h] = t, taken[h] = true;
    VkWriteDescriptorSetAccelerationStructureKHR wa = { VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR, .accelerationStructureCount = 1, .pAccelerationStructures = &tlases[h].h };
    VkWriteDescriptorSet w = { VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET, .pNext = &wa, .dstSet = g.set, .dstBinding = 3, .dstArrayElement = h, .descriptorCount = 1, .descriptorType = VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR };
    vk.UpdateDescriptorSets(g.dev, 1, &w, 0, NULL);
    return h;
}

uint32_t qvk_tlas_build(uint32_t tlas, const Instance *in, size_t n) {
    Tlas *t = ready() ? find_tlas(tlas) : NULL;
    if (!t) return 1;
    if (n > t->max) { gk_fail("tlas_build: %zu instances, room for %u", n, t->max); return 1; }
    if (g.in_pass) { gk_fail("tlas_build inside of a pass"); return 1; }
    VkBuffer buf;
    uint64_t at, sc;
    char *map;
    /* The build reads the instances straight from the staging memory. */
    if (!gk_staging(n ? n * sizeof *in : 64, 256, &buf, &at, &map)) return 1;
    if (n) memcpy(map, in, n * sizeof *in);
    uint64_t addr = g.slot[g.cur].up.b.addr + at;
    if (!scratch(t->scratch, &sc)) return 1;
    VkCommandBuffer cmd = gk_cmd();
    if (!cmd) return 1;
    gk_layouts(cmd);
    if (g.dirty || g.nxfer || g.nbuilds) gk_full_barrier(cmd);
    VkAccelerationStructureBuildSizesInfoKHR s;
    VkAccelerationStructureGeometryKHR geo;
    VkAccelerationStructureBuildGeometryInfoKHR bi;
    tlas_sizes(t->max, &s, &geo, &bi);
    geo.geometry.instances.data.deviceAddress = addr;
    bi.dstAccelerationStructure = t->h, bi.scratchData.deviceAddress = sc;
    VkAccelerationStructureBuildRangeInfoKHR r = { .primitiveCount = (uint32_t)n };
    const VkAccelerationStructureBuildRangeInfoKHR *rp = &r;
    vk.CmdBuildAccelerationStructuresKHR(cmd, 1, &bi, &rp);
    g.nbuilds++;
    gk_full_barrier(cmd);
    return 0;
}

void qvk_tlas_free(uint32_t tlas) {
    if (!tlas) return;
    Tlas *t = find_tlas(tlas);
    if (!t) return;
    gk_trash(G_ACCEL, (uint64_t)t->h, NULL);
    gk_trash_buf(&t->b);
    gk_trash(G_TLAS_SLOT, tlas, NULL);
    memset(t, 0, sizeof *t);
}

void gk_tlas_slot_free(uint32_t h) { taken[h] = false; }

void gk_accel_count(uint32_t *b, uint32_t *t) {
    *b = *t = 0;
    for (uint32_t i = 0; i < nblas; i++) *b += blases[i].live;
    for (uint32_t i = 0; i < MAX_TLAS; i++) *t += tlases[i].live;
}

void gk_accel_quit(void) {
    for (uint32_t i = 0; i < nblas; i++)
        if (blases[i].live) drop(&blases[i]);
    free(blases);
    blases = NULL, nblas = blas_cap = 0;
    for (uint32_t i = 1; i < MAX_TLAS; i++)
        if (tlases[i].live) qvk_tlas_free(i);
    gk_collect(true);
    memset(taken, 0, sizeof taken);
}
