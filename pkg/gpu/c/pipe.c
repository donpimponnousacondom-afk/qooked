/* Descriptor set, samplers, pipelines and their cache. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#endif
#include "qvk.h"

static Pipe *pipes;
static uint32_t npipes, pipes_cap;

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
    return gk_ok(vk.CreatePipelineCache(g.dev, &ci, NULL, &g.cache), "vkCreatePipelineCache");
}

void gk_pipes_quit(void) {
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
    if (h && h <= npipes && pipes[h - 1].live) return pipes[h - 1].h;
    gk_fail("there is no pipeline %u", h);
    return VK_NULL_HANDLE;
}

VkPipeline gk_pipe(uint32_t h, bool raster) {
    if (!h || h > npipes || !pipes[h - 1].live) { gk_fail("there is no pipeline %u", h); return VK_NULL_HANDLE; }
    if (pipes[h - 1].raster != raster) { gk_fail(raster ? "pipeline %u is for dispatch, not for draw" : "pipeline %u is for draw, not for dispatch", h); return VK_NULL_HANDLE; }
    return pipes[h - 1].h;
}

static uint32_t keep(VkPipeline p, bool raster) {
    uint32_t i = 0;
    while (i < npipes && pipes[i].live) i++;
    if (!gk_grow(&pipes, &pipes_cap, i + 1, sizeof(Pipe))) { vk.DestroyPipeline(g.dev, p, NULL); return 0; }
    if (i == npipes) npipes++;
    pipes[i] = (Pipe){ p, raster, true };
    return i + 1;
}

static bool module(const uint32_t *code, size_t n, VkShaderModule *out) {
    if (!g.up) return gk_fail("no device") != 0;
    if (n < 5 || code[0] != 0x07230203) return gk_fail("this is no SPIR-V (%zu words)", n) != 0;
    VkShaderModuleCreateInfo mi = { VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO, .codeSize = n * 4, .pCode = code };
    return gk_ok(vk.CreateShaderModule(g.dev, &mi, NULL, out), "vkCreateShaderModule");
}

static VkPipelineCreateFlags extra_flags(void) { return g.stats ? VK_PIPELINE_CREATE_CAPTURE_STATISTICS_BIT_KHR : 0; }

uint32_t qvk_compute_new(const uint32_t *code, size_t n) {
    VkShaderModule m;
    if (!module(code, n, &m)) return 0;
    VkComputePipelineCreateInfo ci = { VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO, .layout = g.layout, .flags = extra_flags(),
        .stage = { VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .stage = VK_SHADER_STAGE_COMPUTE_BIT, .module = m, .pName = "main" } };
    VkPipeline p = VK_NULL_HANDLE;
    bool ok = gk_ok(vk.CreateComputePipelines(g.dev, g.cache, 1, &ci, NULL, &p), "vkCreateComputePipelines");
    vk.DestroyShaderModule(g.dev, m, NULL);
    return ok ? keep(p, false) : 0;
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

uint32_t gk_raster(const RasterDesc *d, const VkFormat *cf, const uint32_t *vs, size_t nvs, const uint32_t *fs, size_t nfs) {
    static const VkPrimitiveTopology topo[] = { VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST, VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP, VK_PRIMITIVE_TOPOLOGY_LINE_LIST, VK_PRIMITIVE_TOPOLOGY_POINT_LIST };
    static const VkCullModeFlags cull[] = { VK_CULL_MODE_NONE, VK_CULL_MODE_BACK_BIT, VK_CULL_MODE_FRONT_BIT };
    VkPipelineColorBlendAttachmentState cb[MAX_COLORS];
    for (uint32_t i = 0; i < d->colors; i++) cb[i] = blend(d->blend[i]);
    VkShaderModule m[2];
    if (!module(vs, nvs, &m[0])) return 0;
    if (!module(fs, nfs, &m[1])) { vk.DestroyShaderModule(g.dev, m[0], NULL); return 0; }
    VkPipelineShaderStageCreateInfo st[2] = { { VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .stage = VK_SHADER_STAGE_VERTEX_BIT, .module = m[0], .pName = "main" },
                                              { VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .stage = VK_SHADER_STAGE_FRAGMENT_BIT, .module = m[1], .pName = "main" } };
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
    VkPipelineRenderingCreateInfo ri = { VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO, .colorAttachmentCount = d->colors, .pColorAttachmentFormats = cf, .depthAttachmentFormat = gk_format(d->depth_format) };
    VkGraphicsPipelineCreateInfo ci = { VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO, .pNext = &ri, .flags = extra_flags(), .stageCount = 2, .pStages = st, .pVertexInputState = &vi, .pInputAssemblyState = &ia,
                                        .pViewportState = &vp, .pRasterizationState = &rs, .pMultisampleState = &ms, .pDepthStencilState = &ds, .pColorBlendState = &bs, .pDynamicState = &dy, .layout = g.layout };
    VkPipeline p = VK_NULL_HANDLE;
    bool ok = gk_ok(vk.CreateGraphicsPipelines(g.dev, g.cache, 1, &ci, NULL, &p), "vkCreateGraphicsPipelines");
    vk.DestroyShaderModule(g.dev, m[0], NULL);
    vk.DestroyShaderModule(g.dev, m[1], NULL);
    return ok ? keep(p, true) : 0;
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
    if (h > npipes || !pipes[h - 1].live) { gk_fail("there is no pipeline %u", h); return; }
    gk_trash(G_PIPE, (uint64_t)pipes[h - 1].h, NULL);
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

uint32_t qvk_cache_load(const uint8_t *path, size_t n) {
    char name[1000];
    if (!g.up || n >= sizeof name) { gk_fail("cache_load: no device, or the path is too long"); return 1; }
    memcpy(name, path, n), name[n] = 0;
    FILE *f = open_file(name, false);
    if (!f) return 0;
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
    return !ok;
}

uint32_t qvk_cache_save(const uint8_t *path, size_t n) {
    char name[1000], tmp[1010];
    if (!g.up || n >= sizeof name) { gk_fail("cache_save: no device, or the path is too long"); return 1; }
    memcpy(name, path, n), name[n] = 0;
    snprintf(tmp, sizeof tmp, "%s.new", name);
    size_t size = 0;
    if (!gk_ok(vk.GetPipelineCacheData(g.dev, g.cache, &size, NULL), "vkGetPipelineCacheData")) return 1;
    void *data = malloc(size ? size : 1);
    bool ok = data && vk.GetPipelineCacheData(g.dev, g.cache, &size, data) == VK_SUCCESS;
    FILE *f = ok ? open_file(tmp, true) : NULL;
    ok = f && fwrite(data, 1, size, f) == size;
    if (f && fclose(f)) ok = false;
    free(data);
    if (!ok || !replace_file(tmp, name)) { gk_fail("cannot write the pipeline cache to %s", name); return 1; }
    return 0;
}
