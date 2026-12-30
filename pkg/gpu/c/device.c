/* Opens Vulkan: library, instance, validation, device. */
#define _POSIX_C_SOURCE 200809L
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#else
#include <dlfcn.h>
#endif
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "qvk.h"

struct Funcs vk;
struct Gpu g;

uint32_t gk_fail(const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(g.error, sizeof g.error, fmt, ap);
    va_end(ap);
    g.errors++;
    /* That the card is lost stands in the log already. */
    if (g.hooks.fault && !g.lost) g.hooks.fault(g.error);
    return 0;
}

const char *gk_result(VkResult r) {
    switch (r) {
    case VK_ERROR_OUT_OF_HOST_MEMORY: return "out of memory";
    case VK_ERROR_OUT_OF_DEVICE_MEMORY: return "out of graphics memory";
    case VK_ERROR_DEVICE_LOST: return "the graphics device was lost";
    case VK_ERROR_INITIALIZATION_FAILED: return "initialization failed";
    case VK_ERROR_LAYER_NOT_PRESENT: return "layer not present";
    case VK_ERROR_EXTENSION_NOT_PRESENT: return "extension not present";
    case VK_ERROR_FEATURE_NOT_PRESENT: return "feature not present";
    case VK_ERROR_INCOMPATIBLE_DRIVER: return "no compatible driver";
    case VK_ERROR_SURFACE_LOST_KHR: return "surface lost";
    case VK_ERROR_OUT_OF_DATE_KHR: return "swapchain out of date";
    case VK_ERROR_NATIVE_WINDOW_IN_USE_KHR: return "window already in use";
    case VK_ERROR_INVALID_SHADER_NV: return "invalid shader";
    case VK_ERROR_INVALID_EXTERNAL_HANDLE: return "the driver has no card (Config.dry is made for that)";
    default: return NULL;
    }
}

bool gk_ok(VkResult r, const char *what) {
    if (r == VK_SUCCESS) return true;
    const char *t = gk_result(r);
    if (r == VK_ERROR_DEVICE_LOST) gk_lost(what, r);
    if (t) gk_fail("%s: %s (VkResult %d)", what, t, (int)r);
    else gk_fail("%s: VkResult %d", what, (int)r);
    return false;
}

bool gk_grow(void *list, uint32_t *cap, uint32_t need, size_t size) {
    if (need <= *cap) return true;
    uint32_t n = *cap ? *cap * 2 : 64;
    while (n < need) n *= 2;
    void **p = list, *q = realloc(*p, n * size);
    if (!q) return gk_fail("out of memory") != 0;
    memset((char *)q + *cap * size, 0, (n - *cap) * size);
    *p = q;
    *cap = n;
    return true;
}

const char *qvk_error(void) { return g.error; }
const char *qvk_validation(void) { return g.first_message; }

static VKAPI_ATTR VkBool32 VKAPI_CALL on_message(VkDebugUtilsMessageSeverityFlagBitsEXT sev, VkDebugUtilsMessageTypeFlagsEXT type,
                                                 const VkDebugUtilsMessengerCallbackDataEXT *d, void *user) {
    (void)sev, (void)type, (void)user;
    if (!d->pMessage) return VK_FALSE;
    if (!g.messages++) snprintf(g.first_message, sizeof g.first_message, "%s", d->pMessage);
    if (g.messages <= 20) fprintf(stderr, "vulkan: %s\n", d->pMessage);
    return VK_FALSE;
}

PFN_vkGetInstanceProcAddr gk_loader(void) {
#ifdef _WIN32
    HMODULE m = LoadLibraryExA("vulkan-1.dll", NULL, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!m) { gk_fail("Vulkan is not installed (vulkan-1.dll): update the graphics driver"); return NULL; }
    g.lib = (void *)m;
    return (PFN_vkGetInstanceProcAddr)(void (*)(void))GetProcAddress(m, "vkGetInstanceProcAddr");
#else
    g.lib = dlopen("libvulkan.so.1", RTLD_NOW | RTLD_LOCAL);
    if (!g.lib) { gk_fail("Vulkan is not installed: %s", dlerror()); return NULL; }
    PFN_vkGetInstanceProcAddr f;
    *(void **)&f = dlsym(g.lib, "vkGetInstanceProcAddr");
    return f;
#endif
}

static void close_library(void) {
    if (!g.lib) return;
#ifdef _WIN32
    FreeLibrary((HMODULE)g.lib);
#else
    dlclose(g.lib);
#endif
    g.lib = NULL;
}

static bool has_ext(const VkExtensionProperties *e, uint32_t n, const char *name) {
    for (uint32_t i = 0; i < n; i++)
        if (!strcmp(e[i].extensionName, name)) return true;
    return false;
}

static bool make_instance(const Config *c, PFN_vkGetInstanceProcAddr gipa) {
#define X(n) vk.n = (PFN_vk##n)gipa(NULL, "vk" #n); if (!vk.n) return gk_fail("the Vulkan loader has no vk" #n) != 0;
    QVK_GLOBAL(X)
#undef X
    uint32_t n = 0, nlayer = 0, next = 0, nwin = 0;
    vk.EnumerateInstanceExtensionProperties(NULL, &n, NULL);
    VkExtensionProperties *have = calloc(n + 1, sizeof *have);
    if (!have) return gk_fail("out of memory") != 0;
    vk.EnumerateInstanceExtensionProperties(NULL, &n, have);
    const char *ext[40], *layer = "VK_LAYER_KHRONOS_validation";
    if (g.window && g.hooks.instance_extensions) {
        const char *const *w = g.hooks.instance_extensions(&nwin);
        for (uint32_t i = 0; w && i < nwin && next < 30; i++) ext[next++] = w[i];
    } else if (c->hooks == 1) {
        ext[next++] = VK_KHR_SURFACE_EXTENSION_NAME;
        ext[next++] = VK_EXT_HEADLESS_SURFACE_EXTENSION_NAME;
    }
    if (g.window && has_ext(have, n, VK_EXT_SWAPCHAIN_COLOR_SPACE_EXTENSION_NAME))
        ext[next++] = VK_EXT_SWAPCHAIN_COLOR_SPACE_EXTENSION_NAME;
    g.debug_utils = has_ext(have, n, VK_EXT_DEBUG_UTILS_EXTENSION_NAME);
    free(have);
    if (c->validate) {
        VkLayerProperties *l;
        vk.EnumerateInstanceLayerProperties(&nlayer, NULL);
        l = calloc(nlayer + 1, sizeof *l);
        if (!l) return gk_fail("out of memory") != 0;
        vk.EnumerateInstanceLayerProperties(&nlayer, l);
        for (uint32_t i = 0; i < nlayer; i++) g.validating |= !strcmp(l[i].layerName, layer);
        free(l);
        if (g.validating) {
            uint32_t k = 0;
            g.debug_utils = true; /* the layer brings it along */
            vk.EnumerateInstanceExtensionProperties(layer, &k, NULL);
            ext[next++] = VK_EXT_VALIDATION_FEATURES_EXTENSION_NAME;
        }
    }
    if (g.debug_utils) ext[next++] = VK_EXT_DEBUG_UTILS_EXTENSION_NAME;

    VkValidationFeatureEnableEXT on[] = { VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT };
    VkValidationFeaturesEXT features = { VK_STRUCTURE_TYPE_VALIDATION_FEATURES_EXT, .enabledValidationFeatureCount = 1,
                                         .pEnabledValidationFeatures = on };
    VkDebugUtilsMessengerCreateInfoEXT mi = {
        VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT, .pNext = &features,
        .messageSeverity = VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT,
        .messageType = VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT, .pfnUserCallback = on_message };
    VkApplicationInfo app = { VK_STRUCTURE_TYPE_APPLICATION_INFO, .pApplicationName = "Qooked", .pEngineName = "Qooked",
                              .apiVersion = VK_API_VERSION_1_3 };
    VkInstanceCreateInfo ii = { VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO, .pNext = g.validating ? &mi : NULL, .pApplicationInfo = &app,
                                .enabledLayerCount = g.validating, .ppEnabledLayerNames = &layer,
                                .enabledExtensionCount = next, .ppEnabledExtensionNames = ext };
    if (!gk_ok(vk.CreateInstance(&ii, NULL, &g.inst), "vkCreateInstance")) return false;
#define X(n) vk.n = (PFN_vk##n)gipa(g.inst, "vk" #n); if (!vk.n) return gk_fail("the Vulkan loader has no vk" #n) != 0;
    QVK_INSTANCE(X)
#undef X
#define X(n) vk.n = (PFN_vk##n)gipa(g.inst, "vk" #n);
    QVK_INSTANCE_OPT(X)
#undef X
    mi.pNext = NULL;
    if (g.validating && vk.CreateDebugUtilsMessengerEXT) vk.CreateDebugUtilsMessengerEXT(g.inst, &mi, NULL, &g.messenger);
    return true;
}

/* Everything asked of a device, with what it offers. */
typedef struct {
    VkPhysicalDeviceFeatures2 f;
    VkPhysicalDeviceVulkan11Features v11;
    VkPhysicalDeviceVulkan12Features v12;
    VkPhysicalDeviceVulkan13Features v13;
    VkPhysicalDeviceAccelerationStructureFeaturesKHR as;
    VkPhysicalDeviceRayQueryFeaturesKHR rq;
    VkPhysicalDeviceRayTracingPositionFetchFeaturesKHR pf;
    bool ext_as, ext_pf, ext_swap, ext_hdr, ext_stats, ext_marks, ext_straight, ext_points, ext_faults;
    uint32_t family;
    int score;
    char missing[160], name[VK_MAX_PHYSICAL_DEVICE_NAME_SIZE];
} Probe;

static void chain(Probe *p, bool as, bool pf) {
    p->f.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2;
    p->v11.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES;
    p->v12.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES;
    p->v13.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES;
    p->as.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR;
    p->rq.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR;
    p->pf.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_POSITION_FETCH_FEATURES_KHR;
    p->f.pNext = &p->v11, p->v11.pNext = &p->v12, p->v12.pNext = &p->v13;
    p->v13.pNext = as ? &p->as : NULL;
    p->as.pNext = &p->rq;
    p->rq.pNext = pf ? &p->pf : NULL;
}

static void probe(VkPhysicalDevice d, Probe *p) {
    memset(p, 0, sizeof *p);
    VkPhysicalDeviceProperties2 pr = { .sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2 };
    vk.GetPhysicalDeviceProperties2(d, &pr);
    snprintf(p->name, sizeof p->name, "%s", pr.properties.deviceName);
    if (pr.properties.apiVersion < VK_API_VERSION_1_3) {
        snprintf(p->missing, sizeof p->missing, "Vulkan 1.3 (it has %u.%u)", VK_API_VERSION_MAJOR(pr.properties.apiVersion),
                 VK_API_VERSION_MINOR(pr.properties.apiVersion));
        return;
    }
    uint32_t n = 0;
    vk.EnumerateDeviceExtensionProperties(d, NULL, &n, NULL);
    VkExtensionProperties *e = calloc(n + 1, sizeof *e);
    if (!e) return;
    vk.EnumerateDeviceExtensionProperties(d, NULL, &n, e);
    p->ext_swap = has_ext(e, n, VK_KHR_SWAPCHAIN_EXTENSION_NAME);
    p->ext_hdr = has_ext(e, n, VK_EXT_HDR_METADATA_EXTENSION_NAME);
    p->ext_as = has_ext(e, n, VK_KHR_ACCELERATION_STRUCTURE_EXTENSION_NAME) && has_ext(e, n, VK_KHR_RAY_QUERY_EXTENSION_NAME) &&
                has_ext(e, n, VK_KHR_DEFERRED_HOST_OPERATIONS_EXTENSION_NAME);
    p->ext_stats = has_ext(e, n, VK_KHR_PIPELINE_EXECUTABLE_PROPERTIES_EXTENSION_NAME);
    p->ext_pf = p->ext_as && has_ext(e, n, VK_KHR_RAY_TRACING_POSITION_FETCH_EXTENSION_NAME);
    p->ext_marks = has_ext(e, n, VK_AMD_BUFFER_MARKER_EXTENSION_NAME);
    p->ext_straight = has_ext(e, n, VK_AMD_DEVICE_COHERENT_MEMORY_EXTENSION_NAME);
    p->ext_points = has_ext(e, n, VK_NV_DEVICE_DIAGNOSTIC_CHECKPOINTS_EXTENSION_NAME);
    p->ext_faults = has_ext(e, n, VK_EXT_DEVICE_FAULT_EXTENSION_NAME);
    free(e);
    chain(p, p->ext_as, p->ext_pf);
    vk.GetPhysicalDeviceFeatures2(d, &p->f);

#define NEED(s, name) if (!p->s.name) { snprintf(p->missing, sizeof p->missing, #name); return; }
    NEED(v12, bufferDeviceAddress) NEED(v12, scalarBlockLayout) NEED(v12, timelineSemaphore) NEED(v12, hostQueryReset)
    NEED(v12, runtimeDescriptorArray) NEED(v12, descriptorBindingPartiallyBound) NEED(v12, descriptorBindingSampledImageUpdateAfterBind)
    NEED(v12, descriptorBindingStorageImageUpdateAfterBind) NEED(v12, descriptorBindingUpdateUnusedWhilePending)
    NEED(v12, shaderSampledImageArrayNonUniformIndexing) NEED(v13, dynamicRendering) NEED(v13, synchronization2)
    /* Reading without a format is not on the list: Intel's integrated Xe graphics cannot do it. */
    NEED(f.features, shaderStorageImageWriteWithoutFormat) NEED(f.features, shaderStorageImageExtendedFormats)
    NEED(f.features, shaderInt64) NEED(f.features, independentBlend)
    NEED(f.features, shaderSampledImageArrayDynamicIndexing) NEED(f.features, shaderStorageImageArrayDynamicIndexing)
#undef NEED
    VkPhysicalDeviceVulkan12Properties v12 = { .sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_PROPERTIES };
    pr.pNext = &v12;
    vk.GetPhysicalDeviceProperties2(d, &pr);
    if (v12.maxPerStageDescriptorUpdateAfterBindSampledImages < MAX_IMAGES || v12.maxPerStageDescriptorUpdateAfterBindStorageImages < MAX_IMAGES ||
        v12.maxDescriptorSetUpdateAfterBindSampledImages < MAX_IMAGES || v12.maxDescriptorSetUpdateAfterBindStorageImages < MAX_IMAGES ||
        v12.maxPerStageUpdateAfterBindResources < 2 * MAX_IMAGES + MAX_TLAS + 7) {
        snprintf(p->missing, sizeof p->missing, "room for %d images", 2 * MAX_IMAGES);
        return;
    }
    if (pr.properties.limits.maxColorAttachments < MAX_COLORS) { snprintf(p->missing, sizeof p->missing, "%d colour targets", MAX_COLORS); return; }
    if (g.window && !p->ext_swap) { snprintf(p->missing, sizeof p->missing, "VK_KHR_swapchain"); return; }

    VkQueueFamilyProperties q[32];
    n = 32;
    vk.GetPhysicalDeviceQueueFamilyProperties(d, &n, q);
    p->family = UINT32_MAX;
    for (uint32_t i = 0; i < n && p->family == UINT32_MAX; i++) {
        VkBool32 shows = VK_TRUE;
        if (g.surface) vk.GetPhysicalDeviceSurfaceSupportKHR(d, i, g.surface, &shows);
        if ((q[i].queueFlags & VK_QUEUE_GRAPHICS_BIT) && (q[i].queueFlags & VK_QUEUE_COMPUTE_BIT) && shows) p->family = i;
    }
    if (p->family == UINT32_MAX) { snprintf(p->missing, sizeof p->missing, "a queue that can draw to this window"); return; }

    switch (pr.properties.deviceType) {
    case VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU: p->score = 4000; break;
    case VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU: p->score = 3000; break;
    case VK_PHYSICAL_DEVICE_TYPE_VIRTUAL_GPU: p->score = 2000; break;
    default: p->score = 1;
    }
    /* NVIDIA's driver offers rays on GeForce GTX cards too, but calculates them in shaders: a picture would take seconds. */
    if (pr.properties.vendorID == 0x10de && strstr(p->name, "GTX")) p->rq.rayQuery = VK_FALSE;
    /* Of two cards of a kind the one with rays, then the one with more memory (in GB, up to 99). */
    if (p->score == 1) return;
    if (p->ext_as && p->as.accelerationStructure && p->rq.rayQuery) p->score += 100;
    VkPhysicalDeviceMemoryProperties mp;
    vk.GetPhysicalDeviceMemoryProperties(d, &mp);
    uint64_t gb = 0;
    for (uint32_t i = 0; i < mp.memoryHeapCount; i++)
        if ((mp.memoryHeaps[i].flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT) && mp.memoryHeaps[i].size >> 30 > gb) gb = mp.memoryHeaps[i].size >> 30;
    p->score += gb > 99 ? 99 : (int)gb;
}

static bool make_device(const Config *c) {
    VkPhysicalDevice d[16];
    uint32_t n = 16;
    VkResult r = vk.EnumeratePhysicalDevices(g.inst, &n, d);
    if (r != VK_SUCCESS && r != VK_INCOMPLETE) return gk_ok(r, "vkEnumeratePhysicalDevices");
    g.info.devices = n;
    if (!n) return gk_fail("no graphics card with a Vulkan driver") != 0;
    Probe best = { 0 }, p;
    uint32_t pick = n;
    for (uint32_t i = 0; i < n; i++) {
        if (c->device >= 0 && (uint32_t)c->device != i) continue;
        probe(d[i], &p);
        if (p.score > best.score) best = p, pick = i;
        else if (!best.score && p.missing[0] && !best.missing[0]) memcpy(best.missing, p.missing, sizeof best.missing), memcpy(best.name, p.name, sizeof best.name);
    }
    if (pick == n && best.missing[0]) return gk_fail("%s or its driver lacks %s", best.name, best.missing) != 0;
    if (pick == n) return gk_fail("there is no graphics card %d, this computer has %u", c->device + 1, n) != 0;
    p = best;
    g.phys = d[pick];
    g.family = p.family;
    g.rt = p.ext_as && p.as.accelerationStructure && p.rq.rayQuery && p.as.descriptorBindingAccelerationStructureUpdateAfterBind;
    g.posfetch = g.rt && p.ext_pf && p.pf.rayTracingPositionFetch;
    g.hdr_meta = g.window && p.ext_hdr;
    g.bc = p.f.features.textureCompressionBC;

    /* Turn on what is wanted and there, not everything: robustBufferAccess, for one, costs speed. */
    Probe w = { 0 };
    chain(&w, g.rt, g.posfetch);
#define WANT(s, name) w.s.name = p.s.name;
    WANT(f.features, shaderInt64) WANT(f.features, shaderInt16) WANT(f.features, shaderFloat64) WANT(f.features, independentBlend)
    WANT(f.features, samplerAnisotropy) WANT(f.features, multiDrawIndirect) WANT(f.features, drawIndirectFirstInstance)
    WANT(f.features, fillModeNonSolid) WANT(f.features, textureCompressionBC) WANT(f.features, imageCubeArray)
    WANT(f.features, shaderStorageImageExtendedFormats) WANT(f.features, shaderStorageImageWriteWithoutFormat)
    WANT(f.features, vertexPipelineStoresAndAtomics)
    WANT(f.features, fragmentStoresAndAtomics) WANT(f.features, shaderImageGatherExtended)
    WANT(f.features, shaderSampledImageArrayDynamicIndexing) WANT(f.features, shaderStorageImageArrayDynamicIndexing)
    WANT(v11, storageBuffer16BitAccess) WANT(v11, shaderDrawParameters)
    WANT(v12, bufferDeviceAddress) WANT(v12, scalarBlockLayout) WANT(v12, timelineSemaphore) WANT(v12, hostQueryReset)
    WANT(v12, runtimeDescriptorArray) WANT(v12, descriptorIndexing) WANT(v12, descriptorBindingPartiallyBound)
    WANT(v12, descriptorBindingSampledImageUpdateAfterBind) WANT(v12, descriptorBindingStorageImageUpdateAfterBind)
    WANT(v12, descriptorBindingUpdateUnusedWhilePending) WANT(v12, shaderSampledImageArrayNonUniformIndexing)
    WANT(v12, shaderStorageImageArrayNonUniformIndexing) WANT(v12, storageBuffer8BitAccess) WANT(v12, shaderInt8)
    WANT(v12, shaderFloat16) WANT(v12, shaderSubgroupExtendedTypes) WANT(v12, vulkanMemoryModel)
    WANT(v12, vulkanMemoryModelDeviceScope) WANT(v12, shaderBufferInt64Atomics) WANT(v12, drawIndirectCount)
    WANT(v13, dynamicRendering) WANT(v13, synchronization2) WANT(v13, maintenance4) WANT(v13, shaderDemoteToHelperInvocation)
    WANT(v13, shaderZeroInitializeWorkgroupMemory) WANT(v13, subgroupSizeControl) WANT(v13, computeFullSubgroups)
#undef WANT
    w.as.accelerationStructure = w.as.descriptorBindingAccelerationStructureUpdateAfterBind = VK_TRUE;
    w.rq.rayQuery = w.pf.rayTracingPositionFetch = VK_TRUE;

    const char *ext[16];
    uint32_t next = 0;
    if (g.window) ext[next++] = VK_KHR_SWAPCHAIN_EXTENSION_NAME;
    if (g.hdr_meta) ext[next++] = VK_EXT_HDR_METADATA_EXTENSION_NAME;
    if (g.rt) {
        ext[next++] = VK_KHR_DEFERRED_HOST_OPERATIONS_EXTENSION_NAME;
        ext[next++] = VK_KHR_ACCELERATION_STRUCTURE_EXTENSION_NAME;
        ext[next++] = VK_KHR_RAY_QUERY_EXTENSION_NAME;
    }
    if (g.posfetch) ext[next++] = VK_KHR_RAY_TRACING_POSITION_FETCH_EXTENSION_NAME;
    VkPhysicalDevicePipelineExecutablePropertiesFeaturesKHR pe = { VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_EXECUTABLE_PROPERTIES_FEATURES_KHR,
                                                                   .pNext = &w.f, .pipelineExecutableInfo = VK_TRUE };
    g.stats = c->dry && p.ext_stats;
    if (g.stats) ext[next++] = VK_KHR_PIPELINE_EXECUTABLE_PROPERTIES_EXTENSION_NAME;
    const void *asked = g.stats ? (const void *)&pe : &w.f;
    VkPhysicalDeviceFaultFeaturesEXT df = { VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FAULT_FEATURES_EXT, .pNext = (void *)(uintptr_t)asked, .deviceFault = VK_TRUE };
    VkPhysicalDeviceCoherentMemoryFeaturesAMD cm = { .sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COHERENT_MEMORY_FEATURES_AMD };
    if (c->trail) {
        g.trail = TRAIL_ON | (p.ext_marks ? TRAIL_MARKS : p.ext_points ? TRAIL_POINTS : 0) | (p.ext_faults ? TRAIL_FAULTS : 0);
        if (g.trail & TRAIL_MARKS) ext[next++] = VK_AMD_BUFFER_MARKER_EXTENSION_NAME;
        if (g.trail & TRAIL_POINTS) ext[next++] = VK_NV_DEVICE_DIAGNOSTIC_CHECKPOINTS_EXTENSION_NAME;
        if (g.trail & TRAIL_FAULTS) ext[next++] = VK_EXT_DEVICE_FAULT_EXTENSION_NAME, asked = &df;
        if ((g.trail & TRAIL_MARKS) && p.ext_straight) {
            VkPhysicalDeviceFeatures2 has = { VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2, .pNext = &cm };
            vk.GetPhysicalDeviceFeatures2(g.phys, &has);
            cm.pNext = (void *)(uintptr_t)asked;
            if (cm.deviceCoherentMemory) ext[next++] = VK_AMD_DEVICE_COHERENT_MEMORY_EXTENSION_NAME, asked = &cm, g.trail |= TRAIL_STRAIGHT;
        }
    }
    float prio = 1;
    VkDeviceQueueCreateInfo qi = { VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO, .queueFamilyIndex = g.family, .queueCount = 1, .pQueuePriorities = &prio };
    VkDeviceCreateInfo di = { VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO, .pNext = asked, .queueCreateInfoCount = 1, .pQueueCreateInfos = &qi,
                              .enabledExtensionCount = next, .ppEnabledExtensionNames = ext };
    if (!gk_ok(vk.CreateDevice(g.phys, &di, NULL, &g.dev), "vkCreateDevice")) return false;
#define X(n) vk.n = (PFN_vk##n)vk.GetDeviceProcAddr(g.dev, "vk" #n); if (!vk.n) return gk_fail("the driver has no vk" #n) != 0;
    QVK_DEVICE(X)
#undef X
#define X(n) vk.n = (PFN_vk##n)vk.GetDeviceProcAddr(g.dev, "vk" #n);
    QVK_DEVICE_OPT(X)
#undef X
    if (g.dry) gk_dry();
    gk_test_device();
    vk.GetDeviceQueue(g.dev, g.family, 0, &g.queue);
    return true;
}

static void describe(void) {
    VkPhysicalDeviceAccelerationStructurePropertiesKHR as = { .sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_PROPERTIES_KHR };
    VkPhysicalDeviceVulkan13Properties v13 = { VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_PROPERTIES, .pNext = g.rt ? &as : NULL };
    VkPhysicalDeviceVulkan12Properties v12 = { VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_PROPERTIES, .pNext = &v13 };
    VkPhysicalDeviceVulkan11Properties v11 = { VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_PROPERTIES, .pNext = &v12 };
    VkPhysicalDeviceProperties2 pr = { VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2, .pNext = &v11 };
    vk.GetPhysicalDeviceProperties2(g.phys, &pr);
    vk.GetPhysicalDeviceMemoryProperties(g.phys, &g.mem);
    if (g.dry) gk_dry_memory();
    g.lim = pr.properties.limits;
    memcpy(g.pipe_uuid, pr.properties.pipelineCacheUUID, VK_UUID_SIZE);
    g.scratch_align = as.minAccelerationStructureScratchOffsetAlignment;
    if (g.scratch_align < 256) g.scratch_align = 256;
    g.max_buffer = v13.maxBufferSize < v11.maxMemoryAllocationSize ? v13.maxBufferSize : v11.maxMemoryAllocationSize;
    VkQueueFamilyProperties q[32];
    uint32_t n = 32;
    vk.GetPhysicalDeviceQueueFamilyProperties(g.phys, &n, q);
    g.ts_bits = q[g.family].timestampValidBits;

    Info *i = &g.info;
    snprintf((char *)i->name, sizeof i->name, "%s", pr.properties.deviceName);
    snprintf((char *)i->driver, sizeof i->driver, "%.100s %.150s", v12.driverName, v12.driverInfo);
    i->vendor = pr.properties.vendorID;
    gk_ours(pr.properties.vendorID, pr.properties.deviceID);
    i->device_type = pr.properties.deviceType;
    i->driver_version = pr.properties.driverVersion;
    i->api_version = pr.properties.apiVersion;
    i->ray_query = g.rt;
    i->position_fetch = g.posfetch;
    i->bc = g.bc;
    i->subgroup = v11.subgroupSize;
    i->timestamps = g.ts_bits > 0 && g.lim.timestampPeriod > 0;
    i->validation = g.validating;
    /* A card in the processor calls only a small part its own, but all the memory of the computer is as fast for it. */
    bool shared = pr.properties.deviceType == VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU;
    uint64_t best = 0;
    for (uint32_t h = 0; h < g.mem.memoryHeapCount; h++)
        if ((shared || (g.mem.memoryHeaps[h].flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT)) && g.mem.memoryHeaps[h].size > best) best = g.mem.memoryHeaps[h].size;
    i->memory_mb = (uint32_t)(best >> 20);
}

/* What a report has to say about the card and Info does not: some lines for the log. Returns how many bytes they are. */
uint32_t qvk_about(uint8_t *out, size_t n) {
    static const char *kinds[] = { "of another kind", "in the processor", "a card of its own", "of a virtual computer", "the processor itself" };
    static const char *flags[] = { "own", "visible", "coherent", "cached", "lazy", "protected", "AMD coherent", "AMD uncached" };
    size_t at = 0;
    const Info *i = &g.info;
    VkPhysicalDeviceProperties2 p = { .sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2 };
    if (!g.up) return 0;
#define PUT(...) do { int len = snprintf((char *)out + at, n - at, __VA_ARGS__); if (len < 0 || (size_t)len >= n - at) return (uint32_t)at; at += (size_t)len; } while (0)
    vk.GetPhysicalDeviceProperties2(g.phys, &p);
    PUT("Card %04x:%04x, %s, driver version %08x, Vulkan %u.%u.%u, subgroups of %u, corners of hit triangles %s, compressed images %s, time stamps %s, allocations up to %llu MB\n",
        i->vendor, p.properties.deviceID, i->device_type < 5 ? kinds[i->device_type] : kinds[0], i->driver_version, VK_API_VERSION_MAJOR(i->api_version),
        VK_API_VERSION_MINOR(i->api_version), VK_API_VERSION_PATCH(i->api_version), i->subgroup, i->position_fetch ? "yes" : "no", i->bc ? "yes" : "no",
        i->timestamps ? "yes" : "no", (unsigned long long)(g.max_buffer >> 20));
    for (uint32_t h = 0; h < g.mem.memoryHeapCount; h++) {
        PUT("Memory %u: %llu MB%s;", h, (unsigned long long)(g.mem.memoryHeaps[h].size >> 20), g.mem.memoryHeaps[h].flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT ? " of the card" : "");
        for (uint32_t t = 0; t < g.mem.memoryTypeCount; t++) {
            if (g.mem.memoryTypes[t].heapIndex != h) continue;
            PUT(" type %u", t);
            for (uint32_t f = 0; f < 8; f++) if (g.mem.memoryTypes[t].propertyFlags >> f & 1) PUT(" %s", flags[f]);
            PUT(",");
        }
        out[at - 1] = '\n';
    }
#undef PUT
    return (uint32_t)at;
}

/* VK_ADD_LAYER_PATH adds to the places where the loader looks, it replaces none. */
void qvk_layer_path(const uint8_t *folder, size_t n) {
    char path[1000];
    if (n >= sizeof path) return;
    memcpy(path, folder, n), path[n] = 0;
#ifdef _WIN32
    SetEnvironmentVariableA("VK_ADD_LAYER_PATH", path);
#else
    setenv("VK_ADD_LAYER_PATH", path, 1);
#endif
}

void qvk_quit(void) {
    if (g.dev) {
        /* Nothing runs on a card that is lost, and a driver may never come back from this then. */
        if (!g.lost) vk.DeviceWaitIdle(g.dev);
        else gk_test_settle();
        gk_trail_end();
        gk_accel_quit();
        gk_image_quit();
        gk_frames_quit();
        gk_pipes_quit();
        gk_memory_quit();
        vk.DestroyDevice(g.dev, NULL);
    }
    if (g.surface) vk.DestroySurfaceKHR(g.inst, g.surface, NULL);
    if (g.messenger) vk.DestroyDebugUtilsMessengerEXT(g.inst, g.messenger, NULL);
    if (g.inst && vk.DestroyInstance) vk.DestroyInstance(g.inst, NULL);
    close_library();
    /* The texts and counts stay, so that a test can still see what the layer said at the end. */
    struct Gpu old = g;
    memset(&g, 0, sizeof g);
    memcpy(g.error, old.error, sizeof g.error);
    memcpy(g.first_message, old.first_message, sizeof g.first_message);
    g.errors = old.errors, g.messages = old.messages;
}

uint32_t qvk_init(const Config *c, Info *info) {
    if (g.up) { gk_fail("init was called twice"); return 1; }
    memset(&g, 0, sizeof g);
    if (c->hooks > 1) memcpy(&g.hooks, (const void *)(uintptr_t)c->hooks, sizeof g.hooks);
    g.window = c->hooks != 0;
    g.nslots = c->frames < 1 ? 1 : c->frames > MAX_SLOTS ? MAX_SLOTS : c->frames;
    g.vsync = c->vsync, g.hdr = c->hdr, g.careful = c->careful, g.dry = c->dry;
    PFN_vkGetInstanceProcAddr gipa;
    if (g.hooks.get_instance_proc_addr) {
        void *(*f)(void *, const char *) = g.hooks.get_instance_proc_addr;
        memcpy(&gipa, &f, sizeof gipa);
    } else gipa = gk_loader();
    gipa = gk_test_driver(gipa);
    bool ok = gipa && make_instance(c, gipa);
    if (ok && c->hooks == 1) {
        VkHeadlessSurfaceCreateInfoEXT hi = { .sType = VK_STRUCTURE_TYPE_HEADLESS_SURFACE_CREATE_INFO_EXT };
        ok = vk.CreateHeadlessSurfaceEXT ? gk_ok(vk.CreateHeadlessSurfaceEXT(g.inst, &hi, NULL, &g.surface), "headless surface")
                                         : gk_fail("no headless surface") != 0;
    } else if (ok && g.window) {
        uint64_t s = 0;
        if (!g.hooks.create_surface || g.hooks.create_surface(g.inst, &s) || !s) ok = gk_fail("the window gives no Vulkan surface") != 0;
        else memcpy(&g.surface, &s, sizeof g.surface);
    }
    ok = ok && make_device(c);
    if (ok) describe(), gk_trail_begin();
    ok = ok && gk_pipes_init() && gk_frames_init() && gk_image_init();
    g.up = ok; /* a swapchain may need images and pipelines */
    if (ok && g.window) ok = gk_swap_make(c->width, c->height);
    if (!ok) { qvk_quit(); return 1; }
    *info = g.info;
    return 0;
}

uint32_t qvk_resize(uint32_t w, uint32_t h, uint32_t vsync, uint32_t hdr, Info *info) {
    if (!g.up) { gk_fail("resize before init"); return 1; }
    g.vsync = vsync, g.hdr = hdr;
    bool ok = !g.window || gk_swap_make(w, h);
    *info = g.info;
    return !ok;
}

void qvk_stats(Stats *s) {
    memset(s, 0, sizeof *s);
    gk_memory_stats(s);
    s->images = gk_image_count();
    s->pipes = gk_pipe_count();
    gk_accel_count(&s->blases, &s->tlases);
    s->validation = g.messages;
    s->errors = g.errors;
    s->made = g.made;
}
