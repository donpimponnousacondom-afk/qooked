/* What a program without a terminal needs on Windows. Almost everything here happens before main(), so that a
 * message of the first line of Blood is not lost.
 *
 * - No black window beside the game, and a stack as large as on Linux or larger: Windows gives 1 MB.
 * - Started with a double click there is nowhere to write to. Then all text of the game goes to
 *   %APPDATA%\qooked\qooked.log, and that of the time before stays as qooked.previous.log.
 * - A server (-dedicated) has server.log instead, for whoever starts one often plays beside it, and a console window:
 *   there its text is to be seen, and commands are typed.
 * - A crash says so, in that file and in a message. */
#ifdef _WIN32
#define SDL_MAIN_HANDLED
#include <SDL3/SDL.h>
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <fcntl.h>
#include <io.h>
#include <stdio.h>
#include <stdlib.h>

/* Blood 0.0.22 refuses these in ld_flags, so the object file asks for them. */
#pragma comment(linker, "/SUBSYSTEM:WINDOWS")
#pragma comment(linker, "/ENTRY:mainCRTStartup")
#pragma comment(linker, "/STACK:16777216")

static bool usable(DWORD which) {
    HANDLE h = GetStdHandle(which);
    return h && h != INVALID_HANDLE_VALUE && GetFileType(h) != FILE_TYPE_UNKNOWN;
}

/* Whether a window can be seen at all. A service, or a task of a computer where nobody is logged on, has none, and nobody
 * there presses OK. */
static bool on_a_desktop(void) {
    USEROBJECTFLAGS f = {0};
    return GetUserObjectInformationW(GetProcessWindowStation(), UOI_FLAGS, &f, sizeof f, NULL) && f.dwFlags & WSF_VISIBLE;
}

static const char *log_name = "qooked";

static HANDLE open_log(void) {
    char path[1024];
    WCHAR now[1024], before[1024];
    char *dir = SDL_GetPrefPath("", "qooked");
    if (!dir) return INVALID_HANDLE_VALUE;
    SDL_snprintf(path, sizeof path, "%s%s.log", dir, log_name);
    int n = MultiByteToWideChar(CP_UTF8, 0, path, -1, now, ARRAYSIZE(now));
    SDL_snprintf(path, sizeof path, "%s%s.previous.log", dir, log_name);
    int m = MultiByteToWideChar(CP_UTF8, 0, path, -1, before, ARRAYSIZE(before));
    SDL_free(dir);
    if (!n || !m) return INVALID_HANDLE_VALUE;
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

/* The window of a server. Only its text (stdout) is shown there: errors stay with the log, and app/src/dedicated.blood
 * writes its text to both, for the window is gone when the server ends. */
static void open_console(void) {
    HANDLE log = GetStdHandle(STD_ERROR_HANDLE), led = usable(STD_INPUT_HANDLE) ? GetStdHandle(STD_INPUT_HANDLE) : NULL;
    if (!AllocConsole()) return;
    SetConsoleTitleW(L"Qooked server");
    HANDLE in = CreateFileW(L"CONIN$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    HANDLE out = CreateFileW(L"CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    /* Otherwise a click into the window marks text, and the server stands still until somebody presses a key. */
    DWORD mode;
    if (GetConsoleMode(in, &mode)) SetConsoleMode(in, (mode | ENABLE_EXTENDED_FLAGS) & ~(DWORD)ENABLE_QUICK_EDIT_MODE);
    SetStdHandle(STD_INPUT_HANDLE, led ? led : in); /* commands from a file or a pipe stay */
    SetStdHandle(STD_OUTPUT_HANDLE, out);
    SetStdHandle(STD_ERROR_HANDLE, log);
}

/* What is typed for a server, or comes through a pipe. Blood's Poll watches only sockets on Windows, and Windows does not say
 * whether a line is complete. So a thread waits for it. It holds one piece at a time and goes on when that was taken. */
static struct {
    char text[4096];
    volatile LONG n; /* bytes in `text`, -1: nothing will come any more */
    HANDLE taken;
} typed;

static DWORD WINAPI wait_for_typing(void *nothing) {
    HANDLE in = GetStdHandle(STD_INPUT_HANDLE);
    WCHAR wide[sizeof typed.text / 3];
    DWORD mode, n;
    bool console = GetConsoleMode(in, &mode), pipe = GetFileType(in) == FILE_TYPE_PIPE;
    (void)nothing;
    while (console ? ReadConsoleW(in, wide, ARRAYSIZE(wide), &n, NULL) : ReadFile(in, typed.text, sizeof typed.text, &n, NULL)) {
        if (console && n) n = (DWORD)WideCharToMultiByte(CP_UTF8, 0, wide, (int)n, typed.text, sizeof typed.text, NULL, NULL);
        if (!n && (console || pipe)) continue; /* Ctrl+C, or somebody wrote nothing into the pipe */
        if (!n) break;
        InterlockedExchange(&typed.n, (LONG)n);
        WaitForSingleObject(typed.taken, INFINITE);
    }
    InterlockedExchange(&typed.n, -1);
    return 0;
}

/* Never waits. How many bytes went to `out`, 0: nothing yet, -1: nothing will come any more. */
int64_t plat_typed(uint8_t *out, size_t cap) {
    if (!typed.taken) {
        typed.taken = CreateEventW(NULL, FALSE, FALSE, NULL);
        HANDLE thread = CreateThread(NULL, 0, wait_for_typing, NULL, 0, NULL);
        if (!thread) return -1;
        CloseHandle(thread);
    }
    LONG n = InterlockedCompareExchange(&typed.n, 0, 0);
    if (n <= 0 || (size_t)n > cap) return n < 0 ? -1 : 0;
    SDL_memcpy(out, typed.text, (size_t)n);
    InterlockedExchange(&typed.n, 0);
    SetEvent(typed.taken);
    return n;
}

/* SDL's own messages go where the text of the game goes. The way they take otherwise attaches the program to the terminal that it was
 * started from, if there is one, and from then on the system sends everything there instead of into the file. */
static void SDLCALL sdl_says(void *nothing, int category, SDL_LogPriority priority, const char *message) {
    (void)nothing, (void)category, (void)priority;
    fprintf(stderr, "SDL: %s\n", message);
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
    size_t end = SDL_strlen(text);
    SDL_snprintf(text + end, sizeof text - end, "\nPlease report it with the file %s.log. It is in the folder\n%%APPDATA%%\\qooked", log_name);
    if (on_a_desktop()) MessageBoxA(NULL, text, "Qooked", MB_ICONERROR | MB_SETFOREGROUND | MB_TOPMOST);
    return EXCEPTION_EXECUTE_HANDLER;
}

/* Windows counts this in steps of about 16 ms: good for a whole demo, not for one frame. */
uint64_t plat_worked_ns(void) {
    FILETIME began, ended, kernel, user;
    if (!GetThreadTimes(GetCurrentThread(), &began, &ended, &kernel, &user)) return 0;
    return ((((uint64_t)kernel.dwHighDateTime << 32) | kernel.dwLowDateTime) + (((uint64_t)user.dwHighDateTime << 32) | user.dwLowDateTime)) * 100;
}

__attribute__((constructor)) static void before_main(void) {
    ULONG spare = 65536; /* for crashed(), when it is the stack that ran out */
    SetThreadStackGuarantee(&spare);
    SetUnhandledExceptionFilter(crashed);
    bool out = usable(STD_OUTPUT_HANDLE), errors = usable(STD_ERROR_HANDLE);
    if (!out && !errors) {
        bool server = false;
        for (int i = 1; i < __argc; i++) server |= !SDL_strcmp(__argv[i], "-dedicated");
        if (server) log_name = "server";
        write_to_log();
        if (server && on_a_desktop()) open_console();
    }
    /* Somebody led only one of them into a file. The other one goes along, for there is no terminal that would show it. */
    if (out != errors) SetStdHandle(out ? STD_ERROR_HANDLE : STD_OUTPUT_HANDLE, GetStdHandle(out ? STD_OUTPUT_HANDLE : STD_ERROR_HANDLE));
    SDL_SetLogOutputFunction(sdl_says, NULL);
}
#endif
