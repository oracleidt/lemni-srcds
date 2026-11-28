#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>

static void (*lemni_emit)(const char *text, int level);
static struct timespec lemni_start;
static int lemni_started;

static void lemni_clock_init(void) {
    if (!lemni_started) {
        clock_gettime(CLOCK_MONOTONIC, &lemni_start);
        lemni_started = 1;
    }
}

void lemni_native_set_emit(void (*emit)(const char *, int)) {
    lemni_emit = emit;
    lemni_clock_init();
}

static void lemni_vout(int level, const char *fmt, va_list ap) {
    char buf[8192];
    if (!fmt) {
        return;
    }
    vsnprintf(buf, sizeof buf, fmt, ap);
    if (lemni_emit) {
        lemni_emit(buf, level);
    } else {
        fputs(buf, stdout);
    }
}

void lemni_t0_msg(const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    lemni_vout(0, fmt, ap);
    va_end(ap);
}

void lemni_t0_warning(const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    lemni_vout(1, fmt, ap);
    va_end(ap);
}

void lemni_t0_error(const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    lemni_vout(2, fmt, ap);
    va_end(ap);
}

void lemni_t0_color_msg(const void *color, const char *fmt, ...) {
    va_list ap;
    (void)color;
    va_start(ap, fmt);
    lemni_vout(0, fmt, ap);
    va_end(ap);
}

void lemni_t0_dev_msg_level(int level, const char *fmt, ...) {
    va_list ap;
    (void)level;
    va_start(ap, fmt);
    lemni_vout(0, fmt, ap);
    va_end(ap);
}

void lemni_t0_dev_warning_level(int level, const char *fmt, ...) {
    va_list ap;
    (void)level;
    va_start(ap, fmt);
    lemni_vout(1, fmt, ap);
    va_end(ap);
}

static uint64_t lemni_elapsed_ns(void) {
    struct timespec now;
    lemni_clock_init();
    clock_gettime(CLOCK_MONOTONIC, &now);
    return (uint64_t)(now.tv_sec - lemni_start.tv_sec) * 1000000000ull + (uint64_t)(now.tv_nsec - lemni_start.tv_nsec);
}

double lemni_plat_float_time(void) {
    return (double)lemni_elapsed_ns() / 1e9;
}

unsigned int lemni_plat_ms_time(void) {
    return (unsigned int)(lemni_elapsed_ns() / 1000000ull);
}

uint64_t lemni_plat_us_time(void) {
    return lemni_elapsed_ns() / 1000ull;
}

unsigned long lemni_thread_get_current_id(void) {
    return (unsigned long)syscall(SYS_gettid);
}

void lemni_thread_sleep(unsigned int ms) {
    usleep((useconds_t)ms * 1000u);
}
