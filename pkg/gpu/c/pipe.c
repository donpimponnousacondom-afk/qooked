/* Descriptor set, samplers, pipelines and their cache. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#else
#include <pthread.h>
#include <unistd.h>
#endif
#include "qvk.h"

static Pipe *pipes;
static uint32_t npipes, pipes_cap;

/* Helper threads translate the shaders: a driver takes a tenth of a second and more for one, and there are 60. A pipeline has
 * its number at once, and whoever uses it waits until it is there. `mu` guards the list, the jobs and what the helpers write. */
typedef struct Job {
    struct Job *next;
    uint32_t pipe;
    bool raster;
    RasterDesc d;
    VkFormat cf[MAX_COLORS];
    VkShaderModule m[2];
} Job;
#define MAX_HELPERS 16
static Job *first;
static uint32_t open_jobs, nhelpers;
static bool ending;
/* Only the main thread looks at these: jobs may still be open; the file lacks something. */
static bool busy, unsaved;
static char cache_file[1000];
static bool read_cache(const char *name), write_cache(const char *name);

#ifdef _WIN32
static SRWLOCK mu = SRWLOCK_INIT;
static CONDITION_VARIABLE cv = CONDITION_VARIABLE_INIT;
static HANDLE helpers[MAX_HELPERS];
static void mu_lock(void) { AcquireSRWLockExclusive(&mu); }
static void mu_unlock(void) { ReleaseSRWLockExclusive(&mu); }
static void mu_wait(void) { SleepConditionVariableSRW(&cv, &mu, INFINITE, 0); }
static void mu_wake(void) { WakeAllConditionVariable(&cv); }
static uint32_t cores(void) { SYSTEM_INFO i; GetSystemInfo(&i); return i.dwNumberOfProcessors; }
#else
static pthread_mutex_t mu = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t cv = PTHREAD_COND_INITIALIZER;
static pthread_t helpers[MAX_HELPERS];
static void mu_lock(void) { pthread_mutex_lock(&mu); }
static void mu_unlock(void) { pthread_mutex_unlock(&mu); }
static void mu_wait(void) { pthread_cond_wait(&cv, &mu); }
static void mu_wake(void) { pthread_cond_broadcast(&cv); }
static uint32_t cores(void) { long n = sysconf(_SC_NPROCESSORS_ONLN); return n > 0 ? (uint32_t)n : 1; }
#endif

static bool make_samplers(void) {
    const VkSamplerAddressMode rep = VK_SAMPLER_ADDRESS_MODE_REPEAT, clamp = VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE, mirror = VK_SAMPLER_ADDRESS_MODE_MIRRORED_REPEAT;
    const struct { VkFilter f; VkSamplerAddressMode a; bool aniso, compare; } s[7] = {
        { VK_FILTER_LINEAR, rep, false, false }, { VK_FILTER_LINEAR, clamp, false, false }, { VK_FILTER_NEAREST, rep, false, false }, { VK_FILTER_NEAREST, clamp, false, false },
        { VK_FILTER_LINEAR, rep, true, false }, { VK_FILTER_LINEAR, mirror, false, false }, { VK_FILTER_LINEAR, clamp, false, true } };
    VkPhysicalDeviceFeatures2 f = { .sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2 };
    vk.GetPhysicalDeviceFeatures2(g.phys, &f);
    float most = g.lim.maxSamplerAnisotropy < 16 ? g.lim.maxSamplerAnisotropy : 16;
    for (int i = 0; i < 7; i++) {
        VkSamplerCreateInfo si = { VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO, .magFilter = s[i].f, .minFilter = s[i].f,
                                   .mipmapMode = s[i].f == VK_FILTER_LINEAR ? VK_SAMPLER_MIPMAP_MODE_LINEAR : VK_SAMPLER_MIPMAP_MODE_NEAREST,
                                   .addressModeU = s[i].a, .addressModeV = s[i].a, .addressModeW = s[i].a,
                                   .anisotropyEnable = s[i].aniso && f.features.samplerAnisotropy, .maxAnisotropy = most,
                                   .compareEnable = s[i].compare, .compareOp = VK_COMPARE_OP_LESS_OR_EQUAL, .maxLod = VK_LOD_CLAMP_NONE };
        if (!gk_ok(vk.CreateSampler(g.dev, &si, NULL, &g.samplers[i]), "vkCreateSampler")) return false;
    }
    return true;
}

bool gk_pipes_init(void) {
    if (!make_samplers()) return false;
    const VkDescriptorBindingFlags late = VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT | VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT | VK_DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING_BIT;
    VkDescriptorSetLayoutBinding b[4] = { { 0, VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE, MAX_IMAGES, PUSH_STAGES, NULL },
                                          { 1, VK_DESCRIPTOR_TYPE_STORAGE_IMAGE, MAX_IMAGES, PUSH_STAGES, NULL },
                                          { 2, VK_DESCRIPTOR_TYPE_SAMPLER, 7, PUSH_STAGES, g.samplers },
                                          { 3, VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR, MAX_TLAS, PUSH_STAGES, NULL } };
    VkDescriptorBindingFlags bf[4] = { late, late, 0, late };
    uint32_t n = g.rt ? 4 : 3;
    VkDescriptorSetLayoutBindingFlagsCreateInfo fi = { VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO, .bindingCount = n, .pBindingFlags = bf };
    VkDescriptorSetLayoutCreateInfo li = { VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO, .pNext = &fi, .flags = VK_DESCRIPTOR_SET_LAYOUT_CREATE_UPDATE_AFTER_BIND_POOL_BIT, .bindingCount = n, .pBindings = b };
    if (!gk_ok(vk.CreateDescriptorSetLayout(g.dev, &li, NULL, &g.set_layout), "vkCreateDescriptorSetLayout")) return false;
    VkDescriptorPoolSize ps[4];
    for (uint32_t i = 0; i < n; i++) ps[i] = (VkDescriptorPoolSize){ b[i].descriptorType, b[i].descriptorCount };
    VkDescriptorPoolCreateInfo pi = { VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO, .flags = VK_DESCRIPTOR_POOL_CREATE_UPDATE_AFTER_BIND_BIT, .maxSets = 1, .poolSizeCount = n, .pPoolSizes = ps };
    if (!gk_ok(vk.CreateDescriptorPool(g.dev, &pi, NULL, &g.set_pool), "vkCreateDescriptorPool")) return false;
    VkDescriptorSetAllocateInfo ai = { VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO, .descriptorPool = g.set_pool, .descriptorSetCount = 1, .pSetLayouts = &g.set_layout };
    if (!gk_ok(vk.AllocateDescriptorSets(g.dev, &ai, &g.set), "vkAllocateDescriptorSets")) return false;
    VkPushConstantRange pr = { PUSH_STAGES, 0, MAX_PUSH };
    VkPipelineLayoutCreateInfo pl = { VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO, .setLayoutCount = 1, .pSetLayouts = &g.set_layout, .pushConstantRangeCount = 1, .pPushConstantRanges = &pr };
    if (!gk_ok(vk.CreatePipelineLayout(g.dev, &pl, NULL, &g.layout), "vkCreatePipelineLayout")) return false;
    VkPipelineCacheCreateInfo ci = { .sType = VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO };
    if (!gk_ok(vk.CreatePipelineCache(g.dev, &ci, NULL, &g.cache), "vkCreatePipelineCache")) return false;
    if (cache_file[0]) read_cache(cache_file);
    return true;
}

static void drop_modules(const Job *j) {
    for (int i = 0; i < 2; i++)
        if (j->m[i]) vk.DestroyShaderModule(g.dev, j->m[i], NULL);
}

static void stop_helpers(void) {
    mu_lock();
    while (first) { /* nobody needs what has not begun */
        Job *j = first;
        first = j->next;
        pipes[j->pipe - 1].waits = false;
        drop_modules(j);
        free(j);
    }
    ending = true;
    mu_wake();
    mu_unlock();
    for (uint32_t i = 0; i < nhelpers; i++) {
#ifdef _WIN32
        WaitForSingleObject(helpers[i], INFINITE);
        CloseHandle(helpers[i]);
#else
        pthread_join(helpers[i], NULL);
#endif
    }
    nhelpers = open_jobs = 0, ending = busy = false;
}

/* Waits until every pipeline is there. */
static void settle(void) {
    mu_lock();
    while (open_jobs) mu_wait();
    mu_unlock();
    busy = false;
}

void gk_pipes_quit(void) {
    stop_helpers();
    if (cache_file[0] && unsaved && g.cache && !g.lost) write_cache(cache_file);
    unsaved = false;
    for (uint32_t i = 0; i < npipes; i++)
        if (pipes[i].live) vk.DestroyPipeline(g.dev, pipes[i].h, NULL);
    free(pipes);
    pipes = NULL, npipes = pipes_cap = 0;
    if (g.cache) vk.DestroyPipelineCache(g.dev, g.cache, NULL);
    if (g.layout) vk.DestroyPipelineLayout(g.dev, g.layout, NULL);
    if (g.set_pool) vk.DestroyDescriptorPool(g.dev, g.set_pool, NULL);
    if (g.set_layout) vk.DestroyDescriptorSetLayout(g.dev, g.set_layout, NULL);
    for (int i = 0; i < 7; i++)
        if (g.samplers[i]) vk.DestroySampler(g.dev, g.samplers[i], NULL);
}

uint32_t gk_pipe_count(void) {
    uint32_t n = 0;
    for (uint32_t i = 0; i < npipes; i++) n += pipes[i].live;
    return n;
}

VkPipeline gk_pipe_any(uint32_t h) {
    if (!h || h > npipes || !pipes[h - 1].live) { gk_fail("there is no pipeline %u", h); return VK_NULL_HANDLE; }
    if (busy) {
        mu_lock();
        while (pipes[h - 1].waits) mu_wait();
        busy = open_jobs > 0;
        mu_unlock();
        if (!busy && cache_file[0]) { write_cache(cache_file); unsaved = false; }
    }
    return gk_ok(pipes[h - 1].made, "the driver cannot translate a shader") ? pipes[h - 1].h : VK_NULL_HANDLE;
}

uint32_t gk_pipe_number(VkPipeline p) {
    for (uint32_t i = 0; i < npipes; i++)
        if (pipes[i].live && !pipes[i].waits && pipes[i].h == p) return i + 1;
    return 0;
}

VkPipeline gk_pipe(uint32_t h, bool raster) {
    if (h && h <= npipes && pipes[h - 1].live && pipes[h - 1].raster != raster) {
        gk_fail(raster ? "pipeline %u is for dispatch, not for draw" : "pipeline %u is for draw, not for dispatch", h);
        return VK_NULL_HANDLE;
    }
    return gk_pipe_any(h);
}

static bool module(const uint32_t *code, size_t n, VkShaderModule *out) {
    if (!g.up) return gk_fail("no device") != 0;
    if (n < 5 || code[0] != 0x07230203) return gk_fail("this is no SPIR-V (%zu words)", n) != 0;
    VkShaderModuleCreateInfo mi = { VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO, .codeSize = n * 4, .pCode = code };
    return gk_ok(vk.CreateShaderModule(g.dev, &mi, NULL, out), "vkCreateShaderModule");
}

static VkPipelineCreateFlags extra_flags(void) { return g.stats ? VK_PIPELINE_CREATE_CAPTURE_STATISTICS_BIT_KHR : 0; }

static VkResult make_compute(const Job *j, VkPipeline *p) {
    VkComputePipelineCreateInfo ci = { VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO, .layout = g.layout, .flags = extra_flags(),
        .stage = { VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .stage = VK_SHADER_STAGE_COMPUTE_BIT, .module = j->m[0], .pName = "main" } };
    return vk.CreateComputePipelines(g.dev, g.cache, 1, &ci, NULL, p);
}

static VkPipelineColorBlendAttachmentState blend(uint32_t mode) {
    VkPipelineColorBlendAttachmentState b = { .colorWriteMask = 15, .blendEnable = mode != 0, .srcColorBlendFactor = VK_BLEND_FACTOR_ONE, .srcAlphaBlendFactor = VK_BLEND_FACTOR_ONE,
                                              .dstColorBlendFactor = VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA, .dstAlphaBlendFactor = VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA };
    if (mode == 1) b.srcColorBlendFactor = VK_BLEND_FACTOR_SRC_ALPHA;
    if (mode == 3) b.dstColorBlendFactor = b.dstAlphaBlendFactor = VK_BLEND_FACTOR_ONE;
    if (mode == 4) {
        b.srcColorBlendFactor = VK_BLEND_FACTOR_DST_COLOR, b.dstColorBlendFactor = VK_BLEND_FACTOR_ZERO;
        b.srcAlphaBlendFactor = VK_BLEND_FACTOR_DST_ALPHA, b.dstAlphaBlendFactor = VK_BLEND_FACTOR_ZERO;
    }
    return b;
}

static VkResult make_raster(const Job *j, VkPipeline *p) {
    const RasterDesc *d = &j->d;
    static const VkPrimitiveTopology topo[] = { VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST, VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP, VK_PRIMITIVE_TOPOLOGY_LINE_LIST, VK_PRIMITIVE_TOPOLOGY_POINT_LIST };
    static const VkCullModeFlags cull[] = { VK_CULL_MODE_NONE, VK_CULL_MODE_BACK_BIT, VK_CULL_MODE_FRONT_BIT };
    VkPipelineColorBlendAttachmentState cb[MAX_COLORS];
    for (uint32_t i = 0; i < d->colors; i++) cb[i] = blend(d->blend[i]);
    VkPipelineShaderStageCreateInfo st[2] = { { VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .stage = VK_SHADER_STAGE_VERTEX_BIT, .module = j->m[0], .pName = "main" },
                                              { VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .stage = VK_SHADER_STAGE_FRAGMENT_BIT, .module = j->m[1], .pName = "main" } };
    VkPipelineVertexInputStateCreateInfo vi = { .sType = VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO };
    VkPipelineInputAssemblyStateCreateInfo ia = { VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO, .topology = topo[d->topology] };
    VkPipelineViewportStateCreateInfo vp = { VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO, .viewportCount = 1, .scissorCount = 1 };
    VkPhysicalDeviceFeatures2 f = { .sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2 };
    vk.GetPhysicalDeviceFeatures2(g.phys, &f);
    VkPipelineRasterizationStateCreateInfo rs = {
        VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO, .polygonMode = d->wire && f.features.fillModeNonSolid ? VK_POLYGON_MODE_LINE : VK_POLYGON_MODE_FILL,
        .cullMode = cull[d->cull], .frontFace = d->front_cw ? VK_FRONT_FACE_CLOCKWISE : VK_FRONT_FACE_COUNTER_CLOCKWISE,
        .depthBiasEnable = d->depth_bias != 0 || d->depth_bias_slope != 0, .depthBiasConstantFactor = d->depth_bias, .depthBiasSlopeFactor = d->depth_bias_slope, .lineWidth = 1 };
    VkPipelineMultisampleStateCreateInfo ms = { VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO, .rasterizationSamples = VK_SAMPLE_COUNT_1_BIT };
    VkPipelineDepthStencilStateCreateInfo ds = { VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO, .depthTestEnable = d->depth_test || d->depth_write, .depthWriteEnable = d->depth_write != 0,
                                                 .depthCompareOp = d->depth_test ? (VkCompareOp)d->depth_compare : VK_COMPARE_OP_ALWAYS };
    VkPipelineColorBlendStateCreateInfo bs = { VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO, .attachmentCount = d->colors, .pAttachments = cb };
    VkDynamicState dyn[] = { VK_DYNAMIC_STATE_VIEWPORT, VK_DYNAMIC_STATE_SCISSOR };
    VkPipelineDynamicStateCreateInfo dy = { VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO, .dynamicStateCount = 2, .pDynamicStates = dyn };
    VkPipelineRenderingCreateInfo ri = { VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO, .colorAttachmentCount = d->colors, .pColorAttachmentFormats = j->cf, .depthAttachmentFormat = gk_format(d->depth_format) };
    VkGraphicsPipelineCreateInfo ci = { VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO, .pNext = &ri, .flags = extra_flags(), .stageCount = 2, .pStages = st, .pVertexInputState = &vi, .pInputAssemblyState = &ia,
                                        .pViewportState = &vp, .pRasterizationState = &rs, .pMultisampleState = &ms, .pDepthStencilState = &ds, .pColorBlendState = &bs, .pDynamicState = &dy, .layout = g.layout };
    return vk.CreateGraphicsPipelines(g.dev, g.cache, 1, &ci, NULL, p);
}

/* `mu` is held, and is free while the driver works. */
static void do_job(Job *j) {
    mu_unlock();
    VkPipeline p = VK_NULL_HANDLE;
    VkResult r = j->raster ? make_raster(j, &p) : make_compute(j, &p);
    drop_modules(j);
    mu_lock();
    Pipe *to = &pipes[j->pipe - 1];
    to->h = p, to->made = r, to->waits = false;
    open_jobs--;
    free(j);
    mu_wake();
}

#ifdef _WIN32
static DWORD WINAPI help(void *x) {
#else
static void *help(void *x) {
#endif
    mu_lock();
    while (first || !ending) {
        Job *j = first;
        if (!j) { mu_wait(); continue; }
        first = j->next;
        do_job(j);
    }
    mu_unlock();
    (void)x;
    return 0;
}

/* The validation layer calls back from the thread that made the mistake, so with it everything stays in the main thread. */
static void start_helpers(void) {
    uint32_t n = cores();
    if (g.messenger || n < 2) return;
    if (n > MAX_HELPERS) n = MAX_HELPERS;
    while (nhelpers < n) {
#ifdef _WIN32
        if (!(helpers[nhelpers] = CreateThread(NULL, 0, help, NULL, 0, NULL))) return;
#else
        if (pthread_create(&helpers[nhelpers], NULL, help, NULL)) return;
#endif
        nhelpers++;
    }
}

static uint32_t add_job(const Job *from) {
    Job *j = malloc(sizeof *j);
    if (!j) { drop_modules(from); return gk_fail("out of memory"); }
    *j = *from;
    if (!nhelpers) start_helpers();
    mu_lock();
    uint32_t i = 0;
    while (i < npipes && pipes[i].live) i++;
    if (!gk_grow(&pipes, &pipes_cap, i + 1, sizeof(Pipe))) { mu_unlock(); drop_modules(j); free(j); return 0; }
    if (i == npipes) npipes++;
    pipes[i] = (Pipe){ .raster = j->raster, .live = true, .waits = true };
    j->pipe = i + 1;
    open_jobs++;
    g.made++;
    if (nhelpers) {
        Job **at = &first;
        while (*at) at = &(*at)->next;
        *at = j;
        busy = true;
        mu_wake();
    } else do_job(j);
    mu_unlock();
    unsaved = true;
    if (nhelpers || gk_ok(pipes[i].made, "the driver cannot translate a shader")) return i + 1;
    pipes[i].live = false;
    return 0;
}

uint32_t qvk_compute_new(const uint32_t *code, size_t n) {
    Job j = { .raster = false };
    return module(code, n, &j.m[0]) ? add_job(&j) : 0;
}

uint32_t gk_raster(const RasterDesc *d, const VkFormat *cf, const uint32_t *vs, size_t nvs, const uint32_t *fs, size_t nfs) {
    Job j = { .raster = true, .d = *d };
    memcpy(j.cf, cf, d->colors * sizeof *cf);
    if (!module(vs, nvs, &j.m[0])) return 0;
    if (!module(fs, nfs, &j.m[1])) { drop_modules(&j); return 0; }
    return add_job(&j);
}

uint32_t qvk_raster_new(const RasterDesc *d, const uint32_t *vs, size_t nvs, const uint32_t *fs, size_t nfs) {
    if (d->colors > MAX_COLORS || d->topology > 3 || d->cull > 2 || d->depth_compare > 7) return gk_fail("raster_new: a number in the description is out of range");
    if (d->depth_format && d->depth_format != FMT_D32F) return gk_fail("raster_new: the depth format must be FMT_D32F");
    if ((d->depth_test || d->depth_write) && !d->depth_format) return gk_fail("raster_new: depth test without a depth format");
    VkFormat cf[MAX_COLORS];
    for (uint32_t i = 0; i < d->colors; i++) {
        cf[i] = gk_format(d->color_formats[i]);
        if (cf[i] == VK_FORMAT_UNDEFINED || d->color_formats[i] == FMT_D32F || d->blend[i] > 4) return gk_fail("raster_new: bad format or blend mode of colour %u", i);
    }
    return gk_raster(d, cf, vs, nvs, fs, nfs);
}

void qvk_pipe_free(uint32_t h) {
    if (!h) return;
    VkPipeline p = gk_pipe_any(h);
    if (h > npipes || !pipes[h - 1].live) return;
    if (p) gk_trash(G_PIPE, (uint64_t)p, NULL);
    pipes[h - 1].live = false;
}

/* The pipeline cache. The file belongs to one device and driver, whose identity stands in its first 32 bytes. */

static FILE *open_file(const char *path, bool write) {
#ifdef _WIN32
    wchar_t w[1024];
    return MultiByteToWideChar(CP_UTF8, 0, path, -1, w, 1024) ? _wfopen(w, write ? L"wb" : L"rb") : NULL;
#else
    return fopen(path, write ? "wb" : "rb");
#endif
}

static bool replace_file(const char *from, const char *to) {
#ifdef _WIN32
    wchar_t a[1024], b[1024];
    return MultiByteToWideChar(CP_UTF8, 0, from, -1, a, 1024) && MultiByteToWideChar(CP_UTF8, 0, to, -1, b, 1024) && MoveFileExW(a, b, MOVEFILE_REPLACE_EXISTING);
#else
    return !rename(from, to);
#endif
}

/* A file that is missing or belongs to another card or driver is no fault. */
static bool read_cache(const char *name) {
    FILE *f = open_file(name, false);
    if (!f) return true;
    const size_t most = 64u << 20;
    uint8_t *data = malloc(most);
    size_t size = data ? fread(data, 1, most, f) : 0;
    fclose(f);
    VkPhysicalDeviceProperties2 p = { .sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2 };
    vk.GetPhysicalDeviceProperties2(g.phys, &p);
    uint32_t head[4];
    bool ours = size >= 32 && size < most;
    if (ours) {
        memcpy(head, data, 16);
        ours = head[0] == 32 && head[1] == VK_PIPELINE_CACHE_HEADER_VERSION_ONE && head[2] == p.properties.vendorID && head[3] == p.properties.deviceID && !memcmp(data + 16, g.pipe_uuid, VK_UUID_SIZE);
    }
    bool ok = true;
    if (ours) {
        VkPipelineCacheCreateInfo ci = { VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO, .initialDataSize = size, .pInitialData = data };
        VkPipelineCache c = VK_NULL_HANDLE;
        ok = gk_ok(vk.CreatePipelineCache(g.dev, &ci, NULL, &c), "vkCreatePipelineCache");
        if (ok) { vk.DestroyPipelineCache(g.dev, g.cache, NULL); g.cache = c; }
    }
    free(data);
    return ok;
}

static bool write_cache(const char *name) {
    char tmp[1010];
    snprintf(tmp, sizeof tmp, "%s.new", name);
    size_t size = 0;
    if (!gk_ok(vk.GetPipelineCacheData(g.dev, g.cache, &size, NULL), "vkGetPipelineCacheData")) return false;
    void *data = malloc(size ? size : 1);
    bool ok = data && vk.GetPipelineCacheData(g.dev, g.cache, &size, data) == VK_SUCCESS;
    FILE *f = ok ? open_file(tmp, true) : NULL;
    ok = f && fwrite(data, 1, size, f) == size;
    if (f && fclose(f)) ok = false;
    free(data);
    if (!ok || !replace_file(tmp, name)) return gk_fail("cannot write the pipeline cache to %s", name) != 0;
    return true;
}

uint32_t qvk_cache_load(const uint8_t *path, size_t n) {
    char name[1000];
    if (!g.up || n >= sizeof name) { gk_fail("cache_load: no device, or the path is too long"); return 1; }
    memcpy(name, path, n), name[n] = 0;
    settle();
    return !read_cache(name);
}

uint32_t qvk_cache_save(const uint8_t *path, size_t n) {
    char name[1000];
    if (!g.up || n >= sizeof name) { gk_fail("cache_save: no device, or the path is too long"); return 1; }
    memcpy(name, path, n), name[n] = 0;
    settle();
    return !write_cache(name);
}

void qvk_cache_file(const uint8_t *path, size_t n) {
    if (n >= sizeof cache_file) n = 0;
    memcpy(cache_file, path, n), cache_file[n] = 0;
}
