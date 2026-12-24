/* What a program without a terminal needs on Windows. Everything here happens before main(), so that a message
 * of the first line of Blood is not lost.
 *
 * - No black window beside the game, and a stack as large as on Linux or larger: Windows gives 1 MB.
 * - Started with a double click there is nowhere to write to. Then all text of the game goes to
 *   %APPDATA%\qooked\qooked.log, and that of the time before stays as qooked.previous.log.
 * - A crash says so, in that file and in a message. */
#ifdef _WIN32
#define SDL_MAIN_HANDLED
#include <SDL3/SDL.h>
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <fcntl.h>
#include <io.h>
#include <stdio.h>

/* Blood 0.0.22 refuses these in ld_flags, so the object file asks for them. */
#pragma comment(linker, "/SUBSYSTEM:WINDOWS")
#pragma comment(linker, "/ENTRY:mainCRTStartup")
#pragma comment(linker, "/STACK:16777216")

/* Without these the program needs VCRUNTIME140.dll, which a fresh Windows does not have (anomalyco/blood#1470). The rest
 * of the C library, ucrtbase.dll, is a part of Windows. */
#pragma comment(linker, "/NODEFAULTLIB:msvcrt")
#pragma comment(linker, "/NODEFAULTLIB:vcruntime")
#pragma comment(linker, "/NODEFAULTLIB:libucrt")
#pragma comment(linker, "/DEFAULTLIB:libcmt")
#pragma comment(linker, "/DEFAULTLIB:libvcruntime")
#pragma comment(linker, "/DEFAULTLIB:ucrt")

static bool writable(DWORD which) {
    HANDLE h = GetStdHandle(which);
    return h && h != INVALID_HANDLE_VALUE && GetFileType(h) != FILE_TYPE_UNKNOWN;
}

static HANDLE open_log(void) {
    WCHAR now[1024], before[1024];
    char *dir = SDL_GetPrefPath("", "qooked");
    int n = dir ? MultiByteToWideChar(CP_UTF8, 0, dir, -1, now, 900) : 0;
    SDL_free(dir);
    if (!n) return INVALID_HANDLE_VALUE;
    lstrcpyW(before, now);
    lstrcatW(before, L"qooked.previous.log");
    lstrcatW(now, L"qooked.log");
    MoveFileExW(now, before, MOVEFILE_REPLACE_EXISTING);
    return CreateFileW(now, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL, CREATE_ALWAYS,
                       FILE_ATTRIBUTE_NORMAL, NULL);
}

/* Both kinds of output are led to the file: that of the system and that of the C library, whose stdout and stderr
 * are dead when the program began without them. */
static void write_to_log(void) {
    HANDLE h = open_log();
    if (h == INVALID_HANDLE_VALUE) return;
    int fd = _open_osfhandle((intptr_t)h, _O_APPEND | _O_BINARY);
    if (fd >= 0) {
        if (freopen("NUL", "w", stdout)) _dup2(fd, _fileno(stdout));
        if (freopen("NUL", "w", stderr)) _dup2(fd, _fileno(stderr));
        _dup2(fd, 1);
        _dup2(fd, 2);
        setvbuf(stdout, NULL, _IONBF, 0);
        setvbuf(stderr, NULL, _IONBF, 0);
    }
    SetStdHandle(STD_OUTPUT_HANDLE, h);
    SetStdHandle(STD_ERROR_HANDLE, h);
}

static LONG WINAPI crashed(EXCEPTION_POINTERS *e) {
    static char path[1024], text[1600];
    void *at = e->ExceptionRecord->ExceptionAddress;
    HMODULE m = NULL;
    DWORD done;
    GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, (LPCWSTR)at, &m);
    if (!m || !GetModuleFileNameA(m, path, sizeof path)) SDL_strlcpy(path, "?", sizeof path);
    const char *name = SDL_strrchr(path, '\\');
    SDL_snprintf(text, sizeof text, "Qooked crashed: exception %08lx in %s at %llx.\n", (unsigned long)e->ExceptionRecord->ExceptionCode,
                 name ? name + 1 : path, (unsigned long long)((uintptr_t)at - (uintptr_t)m));
    WriteFile(GetStdHandle(STD_ERROR_HANDLE), text, (DWORD)SDL_strlen(text), &done, NULL);
    SDL_strlcat(text, "\nPlease report it with the file qooked.log. It is in the folder\n%APPDATA%\\qooked", sizeof text);
    MessageBoxA(NULL, text, "Qooked", MB_ICONERROR | MB_SETFOREGROUND | MB_TOPMOST);
    return EXCEPTION_EXECUTE_HANDLER;
}

__attribute__((constructor)) static void before_main(void) {
    ULONG spare = 65536; /* for crashed(), when it is the stack that ran out */
    SetThreadStackGuarantee(&spare);
    SetUnhandledExceptionFilter(crashed);
    if (!writable(STD_OUTPUT_HANDLE) && !writable(STD_ERROR_HANDLE)) write_to_log();
}
#endif
