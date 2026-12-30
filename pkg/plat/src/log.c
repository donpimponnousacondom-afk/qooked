/* qooked.log and server.log: what the game says, what its parts in C complain about, and what anybody writes to stderr.
 *
 * - A text is in the file when the call returns, so no crash takes it away. A thread then has it brought to the disk within a third of a second,
 *   for a graphics driver can freeze the whole computer. The game does not wait for that.
 * - Whatever goes to stderr is in the log too. This is how the last words of Blood get there: "blood trap: ...".
 * - The name of the player's home folder becomes ~, for he sends this file to strangers.
 * - An hour of play stays below a megabyte, whatever a mod or a driver has to say. */
#define _GNU_SOURCE /* flock, F_DUPFD_CLOEXEC */
#include <SDL3/SDL.h>
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#else
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <signal.h>
#include <stdio.h>
#include <sys/file.h>
#include <sys/ioctl.h>
#include <sys/prctl.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>
#endif
#include "plat.h"

/* Files ---------------------------------------------------------------------------------------- */

#ifdef _WIN32
typedef HANDLE File;
#define NO_FILE INVALID_HANDLE_VALUE
static void put(File f, const char *text, size_t n) {
    DWORD done;
    for (; n; text += done, n -= done)
        if (!WriteFile(f, text, n < 65536 ? (DWORD)n : 65536, &done, NULL) || !done) return;
}
static size_t get(File f, char *text, size_t cap) {
    DWORD n;
    return ReadFile(f, text, (DWORD)cap, &n, NULL) ? n : 0;
}
static bool is_empty(File pipe) {
    DWORD n = 0;
    return !PeekNamedPipe(pipe, NULL, 0, NULL, &n, NULL) || !n;
}
static void to_disk(File f) { FlushFileBuffers(f); }
#else
typedef int File;
#define NO_FILE (-1)
static void put(File f, const char *text, size_t n) {
    while (n) {
        ssize_t done = write(f, text, n);
        if (done < 0 && errno == EINTR) continue;
        if (done <= 0) return;
        text += done, n -= (size_t)done;
    }
}
static size_t get(File f, char *text, size_t cap) {
    ssize_t n;
    do n = read(f, text, cap);
    while (n < 0 && errno == EINTR);
    return n > 0 ? (size_t)n : 0;
}
static bool is_empty(File f) {
    int n = 0;
    return ioctl(f, FIONREAD, &n) || !n;
}
static void to_disk(File f) { fdatasync(f); }
#endif

static File file = NO_FILE, before = NO_FILE; /* the log, and where stderr led before that */
static SDL_Mutex *lock;
static SDL_Semaphore *fresh; /* something was written that is not on the disk yet */

/* A disk may need a tenth of a second for this, and a picture is due every few milliseconds. Windows lets whoever writes to the file wait
 * meanwhile. So this begins when nobody has written for a moment, but not later than a third of a second after the first text. */
static int SDLCALL keep(void *nothing) {
    (void)nothing;
    for (;;) {
        SDL_WaitSemaphore(fresh);
        Uint64 last = SDL_GetTicks() + 300;
        while (SDL_GetTicks() < last && SDL_WaitSemaphoreTimeout(fresh, 30)) {}
        while (SDL_TryWaitSemaphore(fresh)) {}
        to_disk(file);
    }
    return 0;
}

static void begin(File f) {
    file = f;
    if (lock) return;
    lock = SDL_CreateMutex();
    fresh = SDL_CreateSemaphore(0);
    SDL_DetachThread(SDL_CreateThread(keep, "log", NULL));
}

/* Names that are nobody's business ------------------------------------------------------------- */

static struct { char text[300]; size_t n; } hidden[5]; /* so many come from app/src/report.blood */
static uint32_t nhidden;

/* Wherever this folder stands in a text for the log, ~ takes its place. */
void plat_log_hide(const uint8_t *folder, size_t n) {
    if (n < 3 || n > sizeof hidden[0].text || nhidden == SDL_arraysize(hidden)) return;
    SDL_memcpy(hidden[nhidden].text, folder, n);
    hidden[nhidden++].n = n;
}

static char folded(char c) {
#ifdef _WIN32 /* c:/users/max is C:\Users\Max there */
    if (c == '/') return '\\';
    if (c >= 'A' && c <= 'Z') return (char)(c + 'a' - 'A');
#endif
    return c;
}

static bool in_a_name(char c) { return (unsigned char)c > 127 || SDL_isalnum(c) || c == '_' || c == '-' || c == '.'; }

/* The length of such a name that begins at `at`, 0: none does. "/home/max" is no part of "/home/maxwell" or "/srv/home/max". */
static size_t hidden_at(const char *t, size_t at, size_t n) {
    if (at && in_a_name(t[at - 1])) return 0;
    for (uint32_t i = 0; i < nhidden; i++) {
        size_t len = hidden[i].n, k = 0;
        if (at + len > n) continue;
        while (k < len && folded(t[at + k]) == folded(hidden[i].text[k])) k++;
        if (k == len && (at + len == n || !in_a_name(t[at + len]))) return len;
    }
    return 0;
}

/* Writing -------------------------------------------------------------------------------------- */

/* From here on `lock` is held, up to the functions that others call. */

static void emit(const char *t, size_t n) {
    size_t from = 0;
    for (size_t i = 0; nhidden && i < n; i++) {
        size_t len = hidden_at(t, i, n);
        if (!len) continue;
        put(file, t + from, i - from);
        put(file, "~", 1);
        from = i + len, i = from - 1;
    }
    put(file, t + from, n - from);
    SDL_SignalSemaphore(fresh);
}

/* A line of the log's own, with the time. The text of the console has none, so that it looks as in the console. */
static void line(const char *t, size_t n) {
    char at[32] = "";
    SDL_Time now;
    SDL_DateTime d;
    if (SDL_GetCurrentTime(&now) && SDL_TimeToDateTime(now, &d, true))
        SDL_snprintf(at, sizeof at, "[%02d:%02d:%02d.%03d] ", d.hour, d.minute, d.second, d.nanosecond / 1000000);
    put(file, at, SDL_strlen(at));
    emit(t, n);
    put(file, "\n", 1);
}

static void linef(SDL_PRINTF_FORMAT_STRING const char *fmt, ...) SDL_PRINTF_VARARG_FUNC(1);
static void linef(const char *fmt, ...) {
    char t[512];
    va_list ap;
    va_start(ap, fmt);
    SDL_vsnprintf(t, sizeof t, fmt, ap);
    va_end(ap);
    line(t, SDL_strlen(t));
}

/* How much the console and stderr may still say. Lists such as that of `cvarlist` fit easily, but a mod that prints something in every frame
 * would write a megabyte every few minutes. */
#define ROOM (448u << 10)
#define ROOM_PER_MINUTE (8u << 10)
static double room = ROOM;
static Uint64 room_at, left_out;
static bool all; /* there is no such limit */

static bool fits(size_t n) {
    if (all) return true;
    Uint64 now = SDL_GetTicks();
    room = SDL_min((double)ROOM, room + (double)(now - room_at) * ROOM_PER_MINUTE / 60000.0);
    room_at = now;
    /* Once it is full a little room does not count, or every second line would be about lines that are left out. */
    if ((double)n > room || (left_out && room < ROOM_PER_MINUTE / 2)) {
        if (!left_out) linef("(Too much text for this log. The next part is missing here; -condebug writes all of it into qconsole.log.)");
        left_out += n;
        return false;
    }
    if (left_out) linef("(%" SDL_PRIu64 " KB are missing here.)", left_out / 1024 + 1);
    left_out = 0;
    room -= (double)n;
    return true;
}

/* Faults, each told once and then counted: something that fails in every frame would fill the log. */
static struct { char text[240]; uint32_t times, told; } faults[40];
static uint32_t nfaults;

static void fault(const char *t) {
    uint32_t i = 0;
    while (i < nfaults && SDL_strncmp(faults[i].text, t, sizeof faults[i].text - 1)) i++;
    if (i >= SDL_arraysize(faults) - 1) i = SDL_arraysize(faults) - 1, t = "other faults";
    if (i == nfaults) SDL_strlcpy(faults[nfaults++].text, t, sizeof faults[i].text);
    uint32_t times = ++faults[i].times, ten = 1;
    while (ten < times && ten < 1000000000) ten *= 10;
    if (ten != times) return;
    faults[i].told = times;
    if (times == 1) linef("Fault: %s", faults[i].text);
    else linef("%u times by now: %s", (unsigned)times, faults[i].text);
}

/* For the game and the other parts in C -------------------------------------------------------- */

/* The text of the console, as it is. False: there is no log. */
bool plat_log_write(const uint8_t *text, size_t n) {
    if (file == NO_FILE) return false;
    SDL_LockMutex(lock);
    if (fits(n)) emit((const char *)text, n);
    SDL_UnlockMutex(lock);
    return true;
}

/* What the program itself says on stderr. It takes the short way there, for on Windows the system writes whatever goes through stderr into the log
 * as it is, with the name of the home folder. */
bool plat_log_error(const uint8_t *text, size_t n) {
    if (file == NO_FILE) return false;
    SDL_LockMutex(lock);
    emit((const char *)text, n);
    SDL_UnlockMutex(lock);
    if (before != NO_FILE) put(before, (const char *)text, n);
    return true;
}

/* A line for the log alone. */
void plat_log_note(const uint8_t *text, size_t n) {
    if (file == NO_FILE) return;
    SDL_LockMutex(lock);
    line((const char *)text, n);
    SDL_UnlockMutex(lock);
}
void plat_note(const char *text) { plat_log_note((const uint8_t *)text, SDL_strlen(text)); }

void plat_fault(const char *text) {
    if (file == NO_FILE) return;
    SDL_LockMutex(lock);
    fault(text);
    SDL_UnlockMutex(lock);
}

/* stderr --------------------------------------------------------------------------------------- */

/* What anybody writes to stderr goes into the log and to where it led before. Mostly that is Blood, which says "blood trap: ..." and ends the
 * program in the same moment. */
static File heard = NO_FILE; /* our end of the pipe */
static bool listening;

#ifdef _WIN32
static SDL_AtomicInt over; /* nobody writes into the pipe any more, and all of it is in the log */
static bool all_heard(void) { return SDL_GetAtomicInt(&over); }

static int SDLCALL overhear(void *nothing) {
    char t[4096];
    (void)nothing;
    for (size_t n; (n = get(heard, t, sizeof t)) > 0;) {
        plat_log_write((const uint8_t *)t, n);
        put(before, t, n);
    }
    SDL_SetAtomicInt(&over, 1);
    return 0;
}

/* Only for a stderr that somebody has led into a file or a pipe. Otherwise the system writes straight into the log. */
void plat_log_overhear(HANDLE was) {
    HANDLE to;
    if (file == NO_FILE || !CreatePipe(&heard, &to, NULL, 0)) return;
    SetStdHandle(STD_ERROR_HANDLE, to);
    before = was, listening = true;
    SDL_Thread *t = SDL_CreateThread(overhear, "stderr", NULL);
    if (!t) plat_log_overhear_no_more(); /* or somebody waits for a full pipe */
    SDL_DetachThread(t);
}
static void give_back(void) {
    HANDLE to = GetStdHandle(STD_ERROR_HANDLE);
    SetStdHandle(STD_ERROR_HANDLE, file);
    CloseHandle(to);
}
#else
/* Nothing in the program could still read what is said in its last moment. So this is another process: a copy of the program from before it has
 * loaded anything, which hears it out and ends with it. */
static pid_t listener;
static bool all_heard(void) { return waitpid(listener, NULL, WNOHANG); }

static void overhear(pid_t game) {
    char t[4096];
    size_t most = 256u << 10; /* a driver may complain in every frame */
    for (int s = 1; s < 32; s++) signal(s, SIG_IGN); /* Ctrl+C is meant for the game, and its goodbye is still to come */
    prctl(PR_SET_NAME, "qooked-log");
    close(0), close(1), close(2);
    for (;;) {
        struct pollfd p = {heard, POLLIN, 0};
        /* The pipe ends when nobody holds it any more. Some other program that the desktop has started may hold it for ever. */
        if (!poll(&p, 1, 1000) && getppid() != game) break;
        if (!p.revents) continue;
        size_t n = get(heard, t, sizeof t);
        if (!n) break;
        if (!most && SDL_strnstr(t, "blood ", n)) most = 32u << 10; /* but the last words of Blood always count */
        if (most) emit(t, n);
        if (most && n >= most) line("(Too much on stderr for this log. The rest is missing here.)", 59);
        if (before != NO_FILE) put(before, t, n);
        if (most) to_disk(file); /* last, for it may take its time */
        most = n < most ? most - n : 0;
    }
    _exit(0);
}

static void overhear_stderr(void) {
    int p[2];
    pid_t game = getpid();
    before = fcntl(2, F_DUPFD_CLOEXEC, 3);
    if (game == 1) return; /* in a container the system ends everybody else together with the first process, so nobody would hear it out */
    if (pipe(p)) return;
    heard = p[0];
    fcntl(heard, F_SETFD, FD_CLOEXEC);
    listener = fork();
    if (!listener) close(p[1]), overhear(game);
    listening = listener > 0;
    if (listening) dup2(p[1], 2);
    close(p[1]);
}
static void give_back(void) {
    if (before != NO_FILE) dup2(before, 2);
    else close(2);
}
#endif

/* stderr leads to where it led before, and what was said so far is in the log. Also called after a crash, so it does only what is allowed
 * there. Another program may still hold the pipe, so an empty one is enough. */
void plat_log_overhear_no_more(void) {
    if (!listening) return;
    listening = false;
    give_back();
    for (int i = 0, idle = 0; i < 500 && idle < 20 && !all_heard(); i++) {
        SDL_Delay(1);
        idle = is_empty(heard) ? idle + 1 : 0;
    }
}

/* The beginning and the end -------------------------------------------------------------------- */

static char name[40];
/* The name of the file without ".log", empty if there is none. */
const char *plat_log_name(void) { return file == NO_FILE ? "" : name; }

#ifdef _WIN32
/* windows.c opens it before main(), so that a message of the first line of Blood is not lost. The window of a server, and whoever reads its text,
 * get that from this file, so all of it has to be there. */
void plat_log_use(HANDLE f, const char *called, bool server) {
    SDL_strlcpy(name, called, sizeof name);
    all = server;
    begin(f);
}
bool plat_log_open(const uint8_t *dir, size_t dir_len, const uint8_t *called, size_t called_len) {
    (void)dir, (void)dir_len, (void)called, (void)called_len;
    return file != NO_FILE;
}
#else
static int open_file(const char *path) { return open(path, O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0644); }

/* NAME.log in this folder, and what was in it becomes NAME.previous.log. Where another Qooked still writes to that one, it is NAME-2.log, and
 * so on. False if nothing can be written there. */
bool plat_log_open(const uint8_t *dir, size_t dir_len, const uint8_t *called, size_t called_len) {
    char now[1100], old[1100];
    if (file != NO_FILE) return true;
    if (dir_len > 1000 || called_len > 16) return false;
    /* Whoever starts it with one of the first three files closed (`<&-`) would have the log or the pipe in that place. */
    int spare;
    do spare = open("/dev/null", O_RDWR);
    while (spare >= 0 && spare < 3);
    if (spare >= 0) close(spare);
    for (int i = 1; i < 10; i++) {
        struct stat s;
        SDL_snprintf(name, sizeof name, i > 1 ? "%.*s-%d" : "%.*s", (int)called_len, (const char *)called, i);
        SDL_snprintf(now, sizeof now, "%.*s/%s.log", (int)dir_len, (const char *)dir, name);
        SDL_snprintf(old, sizeof old, "%.*s/%s.previous.log", (int)dir_len, (const char *)dir, name);
        int f = open_file(now);
        if (f < 0 && errno == EACCES) continue; /* it belongs to somebody else, after a start with sudo for example */
        if (f < 0) return false;
        /* Whoever writes to it holds this lock until he ends, however he ends. A disk that knows no locks gives another reason. */
        if (flock(f, LOCK_EX | LOCK_NB) && errno == EWOULDBLOCK) {
            close(f);
            continue;
        }
        if (!fstat(f, &s) && s.st_size > 0) {
            rename(now, old);
            int next = open_file(now);
            if (next >= 0) flock(next, LOCK_EX | LOCK_NB);
            close(f);
            if ((f = next) < 0) return false;
        }
        file = f;
        overhear_stderr(); /* before this program has any threads */
        begin(f);
        return true;
    }
    return false;
}
#endif

void plat_log_sum_up(void) {
    if (file == NO_FILE) return;
    SDL_LockMutex(lock);
    for (uint32_t i = 0; i < nfaults; i++)
        if (faults[i].told != faults[i].times) {
            linef("%u times in all: %s", (unsigned)faults[i].times, faults[i].text);
            faults[i].told = faults[i].times;
        }
    SDL_UnlockMutex(lock);
}

/* For tests: as if nobody had opened a log. */
void plat_log_forget(void) {
    if (file == NO_FILE) return;
    plat_log_overhear_no_more();
    SDL_LockMutex(lock);
#ifndef _WIN32
    close(file);
    file = NO_FILE;
#endif
    nhidden = nfaults = 0, room = ROOM, left_out = 0;
    SDL_UnlockMutex(lock);
}

/* The last thing that the program does. */
void plat_finish(void) {
    plat_log_overhear_no_more();
    if (file == NO_FILE) return;
    plat_log_sum_up();
#ifdef _WIN32
    plat_server_finish();
#endif
    to_disk(file);
}

void plat_leave(uint8_t code) {
#ifdef _WIN32
    TerminateProcess(GetCurrentProcess(), code); /* ExitProcess would tell the libraries of the driver, and those wait for their threads */
#else
    _exit(code);
#endif
}

#ifdef _WIN32
/* Blood calls the first of these when it ends the program because of a mistake of ours, after "blood trap: ...", and the second one after a
 * crash, when it has written down where that was. */
void blood_restore_abnormal_exit(void);
void blood_restore_abnormal_exit_async(void);
void blood_restore_abnormal_exit(void) {
    plat_finish();
    plat_say_it_crashed();
}
void blood_restore_abnormal_exit_async(void) {
    plat_log_overhear_no_more();
    if (file != NO_FILE) to_disk(file);
    plat_server_finish();
    plat_say_it_crashed();
}
#endif
