/* When the card gives up: a shader ran for too long, or the system has stopped the driver and starts it again. What is known about it, an end
 * that waits for nobody, and the question whether there is a card again.
 *
 * Any call into a driver in that state may take seconds or never return. So the end and the question each have a thread of their own, and the
 * main thread goes on answering the desktop. */
#define _POSIX_C_SOURCE 200809L
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#else
#include <pthread.h>
#include <time.h>
#endif
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "qvk.h"

void gk_note(const char *fmt, ...) {
    char t[600];
    va_list ap;
    if (!g.hooks.note) return;
    va_start(ap, fmt);
    vsnprintf(t, sizeof t, fmt, ap);
    va_end(ap);
    g.hooks.note(t);
}

double gk_now_ms(void) {
#ifdef _WIN32
    LARGE_INTEGER f, t;
    QueryPerformanceFrequency(&f), QueryPerformanceCounter(&t);
    return (double)t.QuadPart * 1000.0 / (double)f.QuadPart;
#else
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec * 1e3 + (double)t.tv_nsec * 1e-6;
#endif
}

/* What is known ------------------------------------------------------------------------------------ */

static Loss loss;

/* The time stamps tell which sections of the pictures under way the card has finished. Never waits. Many drivers answer after a loss as well. */
static void how_far(void) {
    uint64_t done = 0;
    if (vk.GetSemaphoreCounterValue(g.dev, g.timeline, &done) == VK_SUCCESS && done <= g.sent) loss.told = 1, loss.done = (uint32_t)done;
    else done = 0;
    for (uint64_t after = done;;) { /* the oldest picture first */
        const Slot *s = NULL;
        for (uint32_t i = 0; i < g.nslots; i++)
            if (g.slot[i].value > after && (!s || g.slot[i].value < s->value)) s = &g.slot[i];
        if (!s) return;
        after = s->value;
        if (!s->timed) continue;
        uint64_t t[MAX_MARKS + 1][2];
        memset(t, 0, sizeof t);
        VkResult r = vk.GetQueryPoolResults(g.dev, s->queries, 0, s->nmarks + 1, sizeof t, t, sizeof t[0], VK_QUERY_RESULT_64_BIT | VK_QUERY_RESULT_WITH_AVAILABILITY_BIT);
        if (r != VK_SUCCESS && r != VK_NOT_READY) return;
        uint32_t n = 0;
        while (n <= s->nmarks && t[n][1]) n++;
        loss.timed = 1;
        loss.finished = n > 1 ? s->names[n - 2] : 0;
        loss.begun = n && n <= s->nmarks ? s->names[n - 1] : 0;
        if (n <= s->nmarks) return;
    }
}

/* The first call that hears of it says the most: everything after it fails only because of that. */
void gk_lost(const char *what, VkResult r) {
    if (g.lost) return;
    g.lost = true;
    loss = (Loss){ .sent = (uint32_t)g.sent };
    snprintf((char *)loss.said, sizeof loss.said, "%s: %s (VkResult %d)", what, r == VK_TIMEOUT ? "no answer for 20 seconds" : gk_result(r), (int)r);
    gk_note("The graphics card is lost: %s", (const char *)loss.said);
    if (g.timeline) how_far(), gk_trail_dump(); /* the making of the device may say it too, and then there is nobody to ask */
}

void qvk_loss(Loss *out) { *out = g.lost ? loss : (Loss){ 0 }; }

/* The end ------------------------------------------------------------------------------------------ */

#ifdef _WIN32
#define WORK static DWORD WINAPI
typedef DWORD(WINAPI *Work)(void *);
static bool start(Work f, void *x) {
    HANDLE t = CreateThread(NULL, 0, f, x, 0, NULL);
    if (t) CloseHandle(t);
    return t != NULL;
}
#else
#define WORK static void *
typedef void *(*Work)(void *);
static bool start(Work f, void *x) {
    pthread_t t;
    if (pthread_create(&t, NULL, f, x)) return false;
    pthread_detach(t);
    return true;
}
#endif

static uint32_t ending;

WORK end(void *nothing) {
    if (!g.lost) qvk_wait_idle();
    qvk_quit();
    __atomic_store_n(&ending, 0, __ATOMIC_RELEASE);
    (void)nothing;
    return 0;
}

void qvk_quit_apart(void) {
    __atomic_store_n(&ending, 1, __ATOMIC_RELEASE);
    if (!start(end, NULL)) (void)end(NULL);
}
uint32_t qvk_quitting(void) { return __atomic_load_n(&ending, __ATOMIC_ACQUIRE); }

/* The question ------------------------------------------------------------------------------------- */

/* The card that the game draws with. Where there is a second one, perhaps in the processor, that answers all the time. So the question is for ours,
 * and only when it has not come back after so many of them for any. */
#define PATIENCE 20
static uint32_t vendor, device, asked;
void gk_ours(uint32_t v, uint32_t d) { vendor = v, device = d, asked = 0; }

/* It has nothing to do with `g`. If the driver never answers, the thread keeps this for itself. */
typedef struct {
    PFN_vkGetInstanceProcAddr find;
    void (*fault)(const char *text);
    uint32_t vendor, device;
    bool any;
    uint32_t answer;
} Question;
static Question *question;

/* Goes as far as a device, for a driver that is just coming back has an instance first and says no to the rest. */
static bool answers(const Question *q) {
    VkApplicationInfo app = { VK_STRUCTURE_TYPE_APPLICATION_INFO, .pApplicationName = "Qooked", .pEngineName = "Qooked", .apiVersion = VK_API_VERSION_1_3 };
    VkInstanceCreateInfo ii = { VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO, .pApplicationInfo = &app };
    VkInstance inst = VK_NULL_HANDLE;
    VkPhysicalDevice card[16];
    uint32_t n = 16;
    const char *what = "vkCreateInstance";
    PFN_vkCreateInstance create = (PFN_vkCreateInstance)q->find(NULL, what);
    VkResult r = create ? create(&ii, NULL, &inst) : VK_ERROR_INCOMPATIBLE_DRIVER;
    if (r == VK_SUCCESS) {
#define F(name) PFN_vk##name name = (PFN_vk##name)q->find(inst, "vk" #name)
        F(DestroyInstance);
        F(EnumeratePhysicalDevices);
        F(GetPhysicalDeviceProperties);
        F(CreateDevice);
        F(GetDeviceProcAddr);
#undef F
        what = "vkEnumeratePhysicalDevices";
        r = EnumeratePhysicalDevices(inst, &n, card);
        if (r != VK_SUCCESS && r != VK_INCOMPLETE) n = 0;
        else r = VK_ERROR_INCOMPATIBLE_DRIVER; /* until one of them works */
        for (uint32_t i = 0; r != VK_SUCCESS && i < n; i++) {
            VkPhysicalDeviceProperties p;
            GetPhysicalDeviceProperties(card[i], &p);
            if (!q->any && (p.vendorID != q->vendor || p.deviceID != q->device)) continue;
            float first = 1;
            VkDeviceQueueCreateInfo qi = { VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO, .queueCount = 1, .pQueuePriorities = &first };
            VkDeviceCreateInfo di = { VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO, .queueCreateInfoCount = 1, .pQueueCreateInfos = &qi };
            VkDevice d = VK_NULL_HANDLE;
            what = "vkCreateDevice";
            r = CreateDevice(card[i], &di, NULL, &d);
            if (r == VK_SUCCESS) ((PFN_vkDestroyDevice)GetDeviceProcAddr(d, "vkDestroyDevice"))(d, NULL);
        }
        DestroyInstance(inst, NULL);
    }
    if (r == VK_SUCCESS) return true;
    if (q->fault) {
        char t[200];
        const char *says = gk_result(r);
        snprintf(t, sizeof t, "The driver is not back yet: %s: %s (VkResult %d)", what, says ? says : "it refuses", (int)r);
        q->fault(t);
    }
    return false;
}

WORK ask(void *x) {
    Question *q = x;
    __atomic_store_n(&q->answer, answers(q) ? 1u : 2u, __ATOMIC_RELEASE);
    return 0;
}

/* Is there a card again? `hooks` as in Config; it needs a loader of Vulkan, so without a window there is no answer. */
void qvk_ask(uint64_t hooks) {
    struct QvkHooks h = { 0 };
    if (hooks > 1) memcpy(&h, (const void *)(uintptr_t)hooks, sizeof h);
    question = calloc(1, sizeof *question);
    if (!question) return;
    if (h.get_instance_proc_addr) memcpy(&question->find, &h.get_instance_proc_addr, sizeof question->find);
    else question->find = gk_loader();
    question->fault = h.fault, question->vendor = vendor, question->device = device, question->any = ++asked > PATIENCE;
    question->find = gk_test_driver(question->find);
    if (!question->find || !start(ask, question)) question->answer = 2;
}

uint32_t qvk_answer(void) {
    if (!question) return 2;
    uint32_t a = __atomic_load_n(&question->answer, __ATOMIC_ACQUIRE);
    if (a) free(question), question = NULL;
    return a;
}

uint32_t qvk_stuck(void) { return qvk_quitting() || (question && !__atomic_load_n(&question->answer, __ATOMIC_ACQUIRE)); }
