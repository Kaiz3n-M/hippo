/* A slow synced folder: every open and rename under hippo-memory/ waits
 * SLOW_MS first. And one whose files are not all downloaded: those named in
 * AWAY (with commas) look as iCloud leaves them (SF_DATALESS). macOS: cc -dynamiclib -o slow.dylib slow.c, then
 * DYLD_INSERT_LIBRARIES. Only for the drivers here. */
#include <fcntl.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static void wait_for(const char *p) {
    const char *ms = getenv("SLOW_MS");
    if (ms && p && strstr(p, "/hippo-memory/")) usleep(1000 * atoi(ms));
}
static int slow_open(const char *p, int flags, ...) {
    va_list a;
    va_start(a, flags);
    int mode = va_arg(a, int);
    va_end(a);
    wait_for(p);
    return open(p, flags, mode);
}
static int slow_rename(const char *a, const char *b) {
    wait_for(b);
    return rename(a, b);
}
static int look(int r, const char *p, struct stat *s) {
    const char *names = getenv("AWAY"), *n = p ? strrchr(p, '/') : 0;
    n = n ? n + 1 : p;
    if (r == 0 && names && n && strstr(n, ".hippo") && strstr(names, n)) s->st_flags |= 0x40000000;
    return r;
}
static int away_stat(const char *p, struct stat *s) { return look(stat(p, s), p, s); }
static int away_lstat(const char *p, struct stat *s) { return look(lstat(p, s), p, s); }
static int away_statat(int d, const char *p, struct stat *s, int f) { return look(fstatat(d, p, s, f), p, s); }
__attribute__((used, section("__DATA,__interpose"))) static struct { const void *new, *old; } swap[] = {
    {(const void *)slow_open, (const void *)open},
    {(const void *)slow_rename, (const void *)rename},
    {(const void *)away_stat, (const void *)stat},
    {(const void *)away_lstat, (const void *)lstat},
    {(const void *)away_statat, (const void *)fstatat},
};
