/* What a program without a terminal needs on Windows. Almost everything here happens before main(), so that a
 * message of the first line of Blood is not lost.
 *
 * - No black window beside the game, and a stack as large as on Linux or larger: Windows gives 1 MB.
 * - All text of the game goes to qooked.log in the player's folder, however it was started, and that of the time before stays as
 *   qooked.previous.log. log.c writes it. What somebody has led into a file or a pipe goes there as well.
 * - A server (-dedicated) writes to server.log, for whoever starts one often plays beside it. Threads copy that text to where it is wanted:
 *   into a console window, in which commands are typed, and into the file or the pipe that it was led to.
 * - Whoever signs out, or ends the program from outside without killing it, is heard, so that it can say goodbye.
 * - A crash says so, in that file and in a message. */
#ifdef _WIN32
#define SDL_MAIN_HANDLED
#include <SDL3/SDL.h>
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>
#include <fcntl.h>
#include <io.h>
#include <stdio.h>
#include <stdlib.h>
#include <wchar.h>
#include "plat.h"

/* Blood 0.0.22 refuses these in ld_flags, so the object file asks for them. */
#pragma comment(linker, "/SUBSYSTEM:WINDOWS")
#pragma comment(linker, "/ENTRY:mainCRTStartup")
#pragma comment(linker, "/STACK:16777216")

static DWORD kind(DWORD which) {
    HANDLE h = GetStdHandle(which);
    return h && h != INVALID_HANDLE_VALUE ? GetFileType(h) : FILE_TYPE_UNKNOWN;
}

/* The file or the pipe that somebody led the text or the commands of this program to, or NULL. It is a copy, for the C library closes
 * the handles that it began with when it gets others. */
static HANDLE led(DWORD which) {
    DWORD k = kind(which);
    HANDLE h = NULL, me = GetCurrentProcess();
    if (k == FILE_TYPE_DISK || k == FILE_TYPE_PIPE) DuplicateHandle(me, GetStdHandle(which), me, &h, 0, FALSE, DUPLICATE_SAME_ACCESS);
    return h;
}

/* The player's folder: the one after -savedir, or `player` beside the program. Everything that the game writes lies there. The log begins
 * before Blood does, so this finds the same folder as app/src/folders.blood. It is made if it is missing. Ends with a separator, for
 * SDL_free, or NULL. */
static char *player_folder(void) {
    char *named = NULL, *dir = NULL;
    const char *program = SDL_GetBasePath();
    int n = 0;
    WCHAR **word = CommandLineToArgvW(GetCommandLineW(), &n);
    for (int i = 2; word && i < n; i++) {
        if (wcscmp(word[i - 1], L"-savedir") || !*word[i] || *word[i] == '-' || *word[i] == '+') continue;
        SDL_free(named);
        named = SDL_iconv_string("UTF-8", "UTF-16LE", (const char *)word[i], (wcslen(word[i]) + 1) * sizeof(WCHAR));
    }
    LocalFree(word);
    if (named) SDL_asprintf(&dir, "%s\\", named);
    else if (program) SDL_asprintf(&dir, "%splayer\\", program);
    SDL_free(named);
    if (dir) SDL_CreateDirectory(dir);
    return dir;
}

/* The log ------------------------------------------------------------------------------------- */

static char log_name[16] = "qooked", log_folder[900] = "?";
static HANDLE log_file = INVALID_HANDLE_VALUE;

/* NAME.log, and what was in it becomes NAME.previous.log. Where another Qooked still writes to that one, it is NAME-2.log, and so on. */
static HANDLE open_log(const char *name) {
    char path[1024];
    WCHAR now[1024], before[1024];
    char *dir = player_folder();
    HANDLE h = INVALID_HANDLE_VALUE;
    SDL_strlcpy(log_name, name, sizeof log_name);
    if (dir) SDL_strlcpy(log_folder, dir, sizeof log_folder);
    for (int i = 2; dir && h == INVALID_HANDLE_VALUE && i < 10; i++) {
        SDL_snprintf(path, sizeof path, "%s%s.log", dir, log_name);
        int n = MultiByteToWideChar(CP_UTF8, 0, path, -1, now, ARRAYSIZE(now));
        SDL_snprintf(path, sizeof path, "%s%s.previous.log", dir, log_name);
        int m = MultiByteToWideChar(CP_UTF8, 0, path, -1, before, ARRAYSIZE(before));
        if (!n || !m) break;
        MoveFileExW(now, before, MOVEFILE_REPLACE_EXISTING);
        h = CreateFileW(now, FILE_APPEND_DATA, FILE_SHARE_READ, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
        if (h == INVALID_HANDLE_VALUE) SDL_snprintf(log_name, sizeof log_name, "%s-%d", name, i);
    }
    SDL_free(dir);
    return h;
}

/* The C library writes there too, whose stdout and stderr are dead when the program began without them, and so does the system for whoever asks
 * it for stderr. The game writes its text into the file itself, not to stdout: when the Explorer starts a program for a double click, it sets
 * the flag 0x400 ("hStdOutput is the screen that was clicked on"), and then GetStdHandle(STD_OUTPUT_HANDLE) stays NULL on Windows 11, whatever
 * SetStdHandle was told. */
static void write_to_log(const char *name, bool server) {
    log_file = open_log(name);
    if (log_file == INVALID_HANDLE_VALUE) return;
    plat_log_use(log_file, log_name, server);
    int fd = _open_osfhandle((intptr_t)log_file, _O_APPEND | _O_BINARY);
    if (fd >= 0) {
        if (freopen("NUL", "w", stdout)) _dup2(fd, _fileno(stdout));
        if (freopen("NUL", "w", stderr)) _dup2(fd, _fileno(stderr));
        _dup2(fd, 1);
        _dup2(fd, 2);
        setvbuf(stdout, NULL, _IONBF, 0);
        setvbuf(stderr, NULL, _IONBF, 0);
    }
    SetStdHandle(STD_OUTPUT_HANDLE, CreateFileW(L"NUL", GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL));
    SetStdHandle(STD_ERROR_HANDLE, log_file);
}

/* SDL's own messages go where errors go. The way they take otherwise attaches the program to the terminal that it was started from, if there
 * is one, and from then on the system sends everything there instead of into the file. */
static void SDLCALL sdl_says(void *nothing, int category, SDL_LogPriority priority, const char *message) {
    char text[1100];
    DWORD done;
    (void)nothing, (void)category, (void)priority;
    SDL_snprintf(text, sizeof text, "SDL: %s\n", message);
    WriteFile(GetStdHandle(STD_ERROR_HANDLE), text, (DWORD)SDL_strlen(text), &done, NULL);
}

/* A server ------------------------------------------------------------------------------------ */

static HANDLE ending, copying;

/* Copies what the server says from its log to somewhere else. Whoever marks text in the window, or does not read from the pipe, stops
 * this thread and not the server. */
static DWORD WINAPI copy_text(void *to) {
    HANDLE from = ReOpenFile(log_file, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, 0);
    char text[4096];
    DWORD n, done;
    for (bool last = false; !last;) {
        last = WaitForSingleObject(ending, 50) != WAIT_TIMEOUT;
        while (ReadFile(from, text, sizeof text, &n, NULL) && n) WriteFile(to, text, n, &done, NULL);
    }
    return 0;
}

static HANDLE copy_to(HANDLE to) {
    if (log_file != INVALID_HANDLE_VALUE) return CreateThread(NULL, 0, copy_text, to, 0, NULL);
    /* There is no log to copy from. */
    SetStdHandle(STD_OUTPUT_HANDLE, to);
    SetStdHandle(STD_ERROR_HANDLE, to);
    return NULL;
}

/* What the server said last still has to arrive in the file or the pipe. */
void plat_server_finish(void) {
    if (!ending) return;
    SetEvent(ending);
    if (copying) WaitForSingleObject(copying, 1000);
}

/* What comes from a file or a pipe, and what is typed in the window. Blood's Poll watches only sockets on Windows, and Windows does not
 * say whether a line is complete. So a thread waits for each of the two. It holds one piece at a time and goes on when that was taken. */
static struct typing {
    HANDLE from;
    char text[4096];
    volatile LONG n; /* bytes in `text`, -1: nothing will come any more */
    HANDLE taken;
} typing[2];

static DWORD WINAPI wait_for_typing(void *which) {
    struct typing *t = which;
    WCHAR wide[sizeof t->text / 3];
    DWORD mode, n;
    bool console = GetConsoleMode(t->from, &mode), pipe = GetFileType(t->from) == FILE_TYPE_PIPE;
    while (console ? ReadConsoleW(t->from, wide, ARRAYSIZE(wide), &n, NULL) : ReadFile(t->from, t->text, sizeof t->text, &n, NULL)) {
        if (console && n) n = (DWORD)WideCharToMultiByte(CP_UTF8, 0, wide, (int)n, t->text, sizeof t->text, NULL, NULL);
        if (!n && (console || pipe)) continue; /* Ctrl+C, or somebody wrote nothing into the pipe */
        if (!n) break;
        InterlockedExchange(&t->n, (LONG)n);
        WaitForSingleObject(t->taken, INFINITE);
    }
    InterlockedExchange(&t->n, -1);
    return 0;
}

/* Never waits. How many bytes went to `out`, 0: nothing yet, -1: nothing will come any more. */
int64_t plat_typed(uint32_t which, uint8_t *out, size_t cap) {
    struct typing *t = &typing[which];
    if (!t->from) return -1;
    if (!t->taken) {
        t->taken = CreateEventW(NULL, FALSE, FALSE, NULL);
        HANDLE thread = CreateThread(NULL, 0, wait_for_typing, t, 0, NULL);
        if (!thread) return -1;
        CloseHandle(thread);
    }
    LONG n = InterlockedCompareExchange(&t->n, 0, 0);
    if (n <= 0 || (size_t)n > cap) return n < 0 ? -1 : 0;
    SDL_memcpy(out, t->text, (size_t)n);
    InterlockedExchange(&t->n, 0);
    SetEvent(t->taken);
    return n;
}

/* Whether a window can be seen at all. A service, or a task of a computer where nobody is logged on, has none. */
static bool on_a_desktop(void) {
    USEROBJECTFLAGS f = {0};
    return GetUserObjectInformationW(GetProcessWindowStation(), UOI_FLAGS, &f, sizeof f, NULL) && f.dwFlags & WSF_VISIBLE;
}

static bool unattended;

/* Whether somebody can click a message away. Behind a server whose text is led elsewhere there may be a program that waits for its end. */
bool plat_attended(void) { return !unattended && on_a_desktop(); }

static void before_server(void) {
    HANDLE out = led(STD_OUTPUT_HANDLE), errors = led(STD_ERROR_HANDLE);
    typing[0].from = led(STD_INPUT_HANDLE);
    unattended = out || errors;
    /* Without the window nobody can type to a server, or end it as it should be. Only a program that reads its text and gives it commands
     * does not need that. */
    bool window = on_a_desktop() && !(out && typing[0].from) && AllocConsole();
    write_to_log("server", true);
    ending = CreateEventW(NULL, TRUE, FALSE, NULL);
    if (window) {
        SetConsoleTitleW(L"Qooked server");
        SetConsoleOutputCP(CP_UTF8);
        typing[1].from = CreateFileW(L"CONIN$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
        copy_to(CreateFileW(L"CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL));
    }
    if (out) copying = copy_to(out);
    if (errors) SetStdHandle(STD_ERROR_HANDLE, errors), plat_log_overhear(errors);
    SetStdHandle(STD_INPUT_HANDLE, typing[1].from); /* so that the server knows whether it has the window */
}

/* The end ------------------------------------------------------------------------------------- */

/* When somebody signs out, Windows tells the windows of a program and ends it as soon as they have answered. The window of a server does
 * not pass that on, and that of the game answers before anybody could say goodbye. `taskkill` tells them too, and a server without its
 * window has none. So there is one more, which nobody sees, with a thread of its own. When somebody signs out, its answer waits until the
 * program has ended itself. */
static volatile LONG told;

static LRESULT CALLBACK hear(HWND w, UINT what, WPARAM a, LPARAM b) {
    if (what != WM_CLOSE && !(what == WM_ENDSESSION && a)) return DefWindowProcW(w, what, a, b);
    InterlockedExchange(&told, 1);
    if (what == WM_ENDSESSION) Sleep(4500); /* Windows itself waits 5 seconds */
    return 0;
}

static DWORD WINAPI listen_for_the_end(void *nothing) {
    WNDCLASSW c = {.lpfnWndProc = hear, .hInstance = GetModuleHandleW(NULL), .lpszClassName = L"Qooked listens"};
    MSG m;
    (void)nothing;
    RegisterClassW(&c);
    CreateWindowExW(0, c.lpszClassName, c.lpszClassName, 0, 0, 0, 0, 0, NULL, NULL, c.hInstance, NULL);
    while (GetMessageW(&m, NULL, 0, 0) > 0) DispatchMessageW(&m);
    return 0;
}

/* Never waits. Whether the system wants the program to end. The first call begins to listen. */
bool plat_told_to_end(void) {
    static HANDLE thread;
    if (!thread) thread = CreateThread(NULL, 0, listen_for_the_end, NULL, 0, NULL);
    return InterlockedCompareExchange(&told, 0, 0) != 0;
}

/* Blood has written into the log already what happened and where, "blood crash: exception 0xc0000005 ..." with the names of the modules, or
 * "blood trap: ...". Whoever plays sees nothing of that: his window is gone. */
void plat_say_it_crashed(void) {
    static char text[1200];
    static WCHAR shown[1200];
    if (!plat_attended()) return;
    size_t n = (size_t)SDL_snprintf(text, sizeof text, "Qooked crashed.");
    if (log_file != INVALID_HANDLE_VALUE)
        SDL_snprintf(text + n, sizeof text - n, "\n\nPlease report it with the file %s.log. It is in the folder\n%s", log_name, log_folder);
    MultiByteToWideChar(CP_UTF8, 0, text, -1, shown, ARRAYSIZE(shown));
    MessageBoxW(NULL, shown, L"Qooked", MB_ICONERROR | MB_SETFOREGROUND | MB_TOPMOST);
}

/* Windows counts this in steps of about 16 ms: good for a whole demo, not for one frame. */
uint64_t plat_worked_ns(void) {
    FILETIME began, ended, kernel, user;
    if (!GetThreadTimes(GetCurrentThread(), &began, &ended, &kernel, &user)) return 0;
    return ((((uint64_t)kernel.dwHighDateTime << 32) | kernel.dwLowDateTime) + (((uint64_t)user.dwHighDateTime << 32) | user.dwLowDateTime)) * 100;
}

__attribute__((constructor)) static void before_main(void) {
    ULONG spare = 65536; /* for the message after a crash, when it is the stack that ran out */
    SetThreadStackGuarantee(&spare);
    SDL_SetLogOutputFunction(sdl_says, NULL);
    for (int i = 1; i < __argc; i++)
        if (!SDL_strcmp(__argv[i], "-dedicated")) {
            before_server();
            return;
        }
    HANDLE out = led(STD_OUTPUT_HANDLE), errors = led(STD_ERROR_HANDLE);
    write_to_log("qooked", false);
    /* Somebody led only one of them into a file or a pipe. The other one goes along, for there is no terminal that would show it. */
    if (!out) out = errors;
    if (!errors) errors = out;
    if (out) SetStdHandle(STD_OUTPUT_HANDLE, out), SetStdHandle(STD_ERROR_HANDLE, errors), plat_log_overhear(errors);
}
#endif
