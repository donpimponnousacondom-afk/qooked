/* What a window system gives to pkg/gpu. pkg/plat fills one of these and passes its address in Config.hooks.
 * It must live until qvk_quit has returned. Kept apart from the rest so that plat can include it alone. */
#ifndef QVK_HOOKS_H
#define QVK_HOOKS_H
#include <stdint.h>

struct QvkHooks {
    /* vkGetInstanceProcAddr. NULL as a member: the layer opens the Vulkan loader itself. */
    void *(*get_instance_proc_addr)(void *instance, const char *name);
    const char *const *(*instance_extensions)(uint32_t *count);
    /* Returns 0 when it worked. The layer destroys the surface itself, before the instance. */
    int (*create_surface)(void *instance, uint64_t *surface);
    /* Size of the window in pixels, 0 while it is minimised. */
    void (*drawable_size)(uint32_t *w, uint32_t *h);
    /* A line for the log, which is on the disk when this returns. */
    void (*note)(const char *text);
    /* The same for a fault. It may happen again and again: the log writes it once and counts. */
    void (*fault)(const char *text);
};
#endif
