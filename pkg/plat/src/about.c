/* What a report has to say about the moment and the computer, for the head of the log: date and time, the system with its build number, the
 * processor, the memory, and where the program lies in it. */
#define _GNU_SOURCE /* dl_iterate_phdr */
#include <SDL3/SDL.h>
#if defined(__x86_64__)
#include <cpuid.h>
#endif
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#else
#include <link.h>
#include <stdio.h>
#include <sys/utsname.h>
#endif
#include "plat.h"

/* "AMD Ryzen 7 7840U w/ Radeon 780M Graphics", as the processor calls itself. */
static void processor(char out[64]) {
    SDL_strlcpy(out, "unknown processor", 64);
#if defined(__x86_64__)
    unsigned r[4], text[13] = {0};
    for (unsigned i = 0; i < 3; i++) {
        if (!__get_cpuid(0x80000002u + i, &r[0], &r[1], &r[2], &r[3])) return;
        SDL_memcpy(text + i * 4, r, sizeof r);
    }
    /* Some have spaces in front, and many at the end. */
    const char *from = (const char *)text;
    while (*from == ' ') from++;
    if (!*from) return;
    SDL_strlcpy(out, from, 64);
    for (size_t n = SDL_strlen(out); n && out[n - 1] == ' '; n--) out[n - 1] = 0;
#endif
}

#ifdef _WIN32
typedef void (*Any)(void);
static Any in_dll(const char *dll, const char *what) {
    HMODULE m = GetModuleHandleA(dll);
    return m ? (Any)GetProcAddress(m, what) : NULL;
}

/* A value that Windows keeps about itself. */
static bool told(const char *what, DWORD kind, void *out, DWORD cap) {
    return !RegGetValueA(HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", what, kind, NULL, out, &cap);
}

/* "Windows 11 24H2, build 10.0.26100.2605". GetVersionEx would make something up: it tells every program that names no newer system in its
 * manifest that this is Windows 8. */
static void os(char *out, size_t cap) {
    LONG(WINAPI * version)(OSVERSIONINFOW *) = (LONG(WINAPI *)(OSVERSIONINFOW *))in_dll("ntdll.dll", "RtlGetVersion");
    BOOL(WINAPI * machine)(HANDLE, USHORT *, USHORT *) = (BOOL(WINAPI *)(HANDLE, USHORT *, USHORT *))in_dll("kernel32.dll", "IsWow64Process2");
    const char *(CDECL * wine)(void) = (const char *(CDECL *)(void))in_dll("ntdll.dll", "wine_get_version");
    OSVERSIONINFOW v = {.dwOSVersionInfoSize = sizeof v};
    DWORD update = 0;
    char release[32];
    USHORT ours, its = 0;
    if (version) version(&v);
    told("UBR", RRF_RT_REG_DWORD, &update, sizeof update);
    if (!told("DisplayVersion", RRF_RT_REG_SZ, release, sizeof release)) release[0] = 0;
    if (machine) machine(GetCurrentProcess(), &ours, &its);
    /* Windows 11 still calls itself 10.0. */
    SDL_snprintf(out, cap, "Windows %s%s%s, build %lu.%lu.%lu.%lu%s%s%s", v.dwBuildNumber >= 22000 ? "11" : "10", release[0] ? " " : "", release,
                 (unsigned long)v.dwMajorVersion, (unsigned long)v.dwMinorVersion, (unsigned long)v.dwBuildNumber, (unsigned long)update,
                 its == IMAGE_FILE_MACHINE_ARM64 ? ", on an ARM processor" : "", wine ? ", played by Wine " : "", wine ? wine() : "");
}
#else
/* "Debian GNU/Linux 13 (trixie), Linux 6.12.38+deb13-amd64" */
static void os(char *out, size_t cap) {
    char line[300], name[200] = "";
    struct utsname u;
    FILE *f = fopen("/etc/os-release", "r");
    while (f && !name[0] && fgets(line, sizeof line, f))
        if (!SDL_strncmp(line, "PRETTY_NAME=", 12)) {
            const char *from = line + 12;
            if (*from == '"') from++;
            SDL_strlcpy(name, from, sizeof name);
            for (size_t n = SDL_strlen(name); n && SDL_strchr("\"\n", name[n - 1]); n--) name[n - 1] = 0;
        }
    if (f) fclose(f);
    if (uname(&u)) SDL_snprintf(out, cap, "%s", name[0] ? name : "unknown system");
    else SDL_snprintf(out, cap, "%s%s%s %s", name, name[0] ? ", " : "", u.sysname, u.release);
}
#endif

/* Where the system has put the program, at each start somewhere else. The addresses after "blood crash: ..." count from there. */
#ifdef _WIN32
static uint64_t loaded_at(void) { return (uint64_t)(uintptr_t)GetModuleHandleW(NULL); }
#else
static int program(struct dl_phdr_info *first, size_t n, void *at) {
    (void)n;
    *(uint64_t *)at = first->dlpi_addr;
    return 1; /* the libraries come after it */
}
static uint64_t loaded_at(void) {
    uint64_t at = 0;
    dl_iterate_phdr(program, &at);
    return at;
}
#endif

/* "2026-12-30 05:12:33 +0100". Blood knows that too, but on Windows it asks with a function that Wine does not have. */
static void now(char out[40]) {
    SDL_Time t;
    SDL_DateTime d;
    SDL_strlcpy(out, "at an unknown time", 40);
    if (!SDL_GetCurrentTime(&t) || !SDL_TimeToDateTime(t, &d, true)) return;
    int east = SDL_abs(d.utc_offset) / 60;
    SDL_snprintf(out, 40, "%04d-%02d-%02d %02d:%02d:%02d %c%02d%02d", d.year, d.month, d.day, d.hour, d.minute, d.second, d.utc_offset < 0 ? '-' : '+', east / 60, east % 60);
}

/* Four lines, without an end of the last. Returns how many bytes they are. */
uint32_t plat_system(uint8_t *out, size_t cap) {
    char time[40], system[400], cpu[64];
    now(time);
    os(system, sizeof system);
    processor(cpu);
    int n = SDL_snprintf((char *)out, cap, "%s\n%s\n%s, %d threads, %d MB of memory\nThe program lies at 0x%" SDL_PRIx64, time, system, cpu, SDL_GetNumLogicalCPUCores(),
                         SDL_GetSystemRAM(), loaded_at());
    return n < 0 ? 0 : (uint32_t)SDL_min((size_t)n, cap - 1);
}
