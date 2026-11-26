/* R1's C host: drives libabi_probe through core's generated logos_types.h, as a host would
 * (stepSDK-plan §6.4): diagnostics per thread and cleared at the next entry, responses freed
 * on other threads, arena and boxed owners released through the header's own
 * logos_response_owner_clear, and the panic guard keeping the failed state (G611).
 *
 * Usage: abi_host LIBRARY. Prints one line per check and PASSED or FAILED last. */

#include "logos_types.h"

#include <dlfcn.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef logos_result_t (*fail_fn)(int, const uint8_t*, size_t, int);
typedef logos_result_t (*ok_fn)(void);
typedef logos_result_t (*store_fn)(const uint8_t*, size_t, uint8_t**, size_t*);
typedef void (*free_fn)(void*);
typedef logos_result_t (*arena_fn)(const char*, size_t, size_t, logos_response_owner_t*,
                                   const char**, const uint64_t**);
typedef void (*fail_alloc_fn)(size_t);
typedef intptr_t (*live_fn)(void);
typedef void (*box_fn)(int, logos_response_owner_t*);
typedef void* (*inst_new_fn)(void);
typedef void (*inst_free_fn)(void*);
typedef int (*inst_reason_fn)(const void*, uint8_t*, size_t);
typedef logos_result_t (*call_fn)(const void*, int, int*);
typedef logos_result_t (*init_fn)(int);
typedef int (*destroy_fn)(int);

static fail_fn p_fail;
static ok_fn p_ok;
static store_fn p_store;
static free_fn p_free;
static arena_fn p_arena;
static fail_alloc_fn p_fail_alloc;
static live_fn p_live;
static box_fn p_box;
static inst_new_fn p_inst_new;
static inst_free_fn p_inst_free;
static inst_reason_fn p_inst_reason;
static call_fn p_call;
static init_fn p_init;
static destroy_fn p_destroy;

static int failures;
static int passes;

static void check(int ok, const char* what)
{
    if (ok) {
        passes++;
        printf("ok   %s\n", what);
    } else {
        failures++;
        printf("FAIL %s\n", what);
    }
    fflush(stdout);
}

static void hex(const uint8_t* p, size_t n, char* out)
{
    static const char digits[] = "0123456789abcdef";
    for (size_t i = 0; i < n; i++) {
        out[2 * i] = digits[p[i] >> 4];
        out[2 * i + 1] = digits[p[i] & 15];
    }
    out[2 * n] = 0;
}

static int detail_is(logos_result_t r, const char* want)
{
    char got[2 * LOGOS_ERROR_DETAIL_MAX_LEN + 1];
    if (r.detail == NULL)
        return want == NULL;
    if (want == NULL)
        return 0;
    hex(r.detail, r.detail_len, got);
    return strcmp(got, want) == 0;
}

static int bare(logos_result_t r, logos_error_code_t code)
{
    return r.code == code && r.message == NULL && r.detail == NULL && r.detail_len == 0;
}

static int all_zero(const void* p, size_t n)
{
    const uint8_t* b = p;
    for (size_t i = 0; i < n; i++)
        if (b[i] != 0)
            return 0;
    return 1;
}

/* pthread barriers are not on macOS: a small one. */
typedef struct {
    pthread_mutex_t m;
    pthread_cond_t c;
    int n, waiting, generation;
} barrier_t;

static void barrier_init(barrier_t* b, int n)
{
    pthread_mutex_init(&b->m, NULL);
    pthread_cond_init(&b->c, NULL);
    b->n = n;
    b->waiting = 0;
    b->generation = 0;
}

static void barrier_wait(barrier_t* b)
{
    pthread_mutex_lock(&b->m);
    int gen = b->generation;
    if (++b->waiting == b->n) {
        b->waiting = 0;
        b->generation++;
        pthread_cond_broadcast(&b->c);
    } else {
        while (gen == b->generation)
            pthread_cond_wait(&b->c, &b->m);
    }
    pthread_mutex_unlock(&b->m);
}

static void barrier_destroy(barrier_t* b)
{
    pthread_cond_destroy(&b->c);
    pthread_mutex_destroy(&b->m);
}

/* -- Diagnostics -- */

static void diagnostics(void)
{
    const uint8_t m[] = "no such thing";
    logos_result_t r = p_fail(LOGOS_ERR_METHOD_NOT_FOUND, m, sizeof m - 1, 0);
    check(r.code == LOGOS_ERR_METHOD_NOT_FOUND && r.message && strcmp(r.message, "no such thing") == 0 &&
              r.detail == NULL,
          "a failure's message is NUL-terminated in the library's buffer");

    r = p_fail(LOGOS_ERR_INVALID_PARAMS, NULL, 0, 1);
    check(r.code == LOGOS_ERR_INVALID_PARAMS && r.message == NULL &&
              detail_is(r, "a166726561736f6e6e6d616c666f726d65642d63626f72"),
          "INVALID_PARAMS carries {reason: malformed-cbor} with no message");

    r = p_fail(LOGOS_ERR_INVALID_PARAMS, NULL, 0, 2);
    check(detail_is(r, "a264706174688261610266726561736f6e6f736368656d612d6d69736d61746368"),
          "a detail with a path: {path: [\"a\", 2], reason: schema-mismatch}");

    r = p_fail(LOGOS_OK, m, sizeof m - 1, 0);
    check(bare(r, LOGOS_ERR_MODULE), "a failure with code OK becomes a bare MODULE_ERROR (I71)");

    const uint8_t nul[] = { 'a', 0, 'b' };
    r = p_fail(LOGOS_ERR_METHOD_NOT_FOUND, nul, sizeof nul, 0);
    check(bare(r, LOGOS_ERR_MODULE), "a message holding NUL becomes a bare MODULE_ERROR");

    r = p_fail(LOGOS_ERR_METHOD_NOT_FOUND, NULL, 0, 1);
    check(bare(r, LOGOS_ERR_MODULE), "a detail on a code other than INVALID_PARAMS: bare MODULE_ERROR");

    r = p_fail(LOGOS_ERR_INVALID_PARAMS, NULL, 0, 3);
    check(bare(r, LOGOS_ERR_MODULE), "a detail whose path key holds NUL: bare MODULE_ERROR");

    /* "a" then 300 two-byte characters: 601 bytes, cut at 512 inside a character, so 511. */
    uint8_t long_msg[601];
    long_msg[0] = 'a';
    for (int i = 0; i < 300; i++) {
        long_msg[1 + 2 * i] = 0xc3;
        long_msg[2 + 2 * i] = 0xa9;
    }
    r = p_fail(LOGOS_ERR_TIMEOUT, long_msg, sizeof long_msg, 0);
    check(r.code == LOGOS_ERR_TIMEOUT && r.message && strlen(r.message) == 511 &&
              memcmp(r.message, long_msg, 511) == 0,
          "a 601-byte message is clipped to 511 bytes, at the UTF-8 boundary below 512");

    const char* before = r.message;
    logos_result_t ok = p_ok();
    check(ok.code == LOGOS_OK && ok.message == NULL && ok.detail == NULL, "OK carries no diagnostics");
    check(all_zero(before, 512), "the next entry on the thread zeroes the last message (IF §2.7, G276)");
}

struct thread_diag {
    const char* text;
    barrier_t* barrier;
    int same;
    const char* message;
};

static void* diag_thread(void* arg)
{
    struct thread_diag* t = arg;
    logos_result_t r = p_fail(LOGOS_ERR_NOT_READY, (const uint8_t*)t->text, strlen(t->text), 0);
    t->message = r.message;
    barrier_wait(t->barrier); /* both threads hold their result */
    barrier_wait(t->barrier); /* both have compared */
    t->same = r.message && strcmp(r.message, t->text) == 0;
    return NULL;
}

static void diagnostics_per_thread(void)
{
    barrier_t b;
    barrier_init(&b, 3);
    struct thread_diag a = { "from thread a", &b, 0, NULL }, c = { "from thread c", &b, 0, NULL };
    pthread_t ta, tc;
    pthread_create(&ta, NULL, diag_thread, &a);
    pthread_create(&tc, NULL, diag_thread, &c);
    barrier_wait(&b);
    int distinct = a.message && c.message && a.message != c.message;
    barrier_wait(&b);
    pthread_join(ta, NULL);
    pthread_join(tc, NULL);
    barrier_destroy(&b);
    check(distinct && a.same && c.same, "two threads' failures live in distinct buffers, each intact");
}

/* -- Responses -- */

struct freeing {
    uint8_t* ptr;
};

static void* free_thread(void* arg)
{
    struct freeing* f = arg;
    p_free(f->ptr);
    return NULL;
}

static void responses(void)
{
    uint8_t data[1000];
    for (int i = 0; i < 1000; i++)
        data[i] = (uint8_t)i;
    uint8_t* p = NULL;
    size_t n = 0;
    logos_result_t r = p_store(data, sizeof data, &p, &n);
    check(r.code == LOGOS_OK && p && n == 1000 && memcmp(p, data, 1000) == 0 && ((uintptr_t)p % 16) == 0,
          "a response buffer holds the bytes, 16-aligned");
    struct freeing f = { p };
    pthread_t t;
    pthread_create(&t, NULL, free_thread, &f);
    pthread_join(t, NULL);
    check(1, "a response buffer is freed on another thread");

    uint8_t* e = NULL;
    r = p_store(NULL, 0, &e, &n);
    check(r.code == LOGOS_OK && e != NULL && n == 0, "an empty response is a non-null buffer of length 0");
    p_free(e);
    p_free(NULL);
    check(1, "freeing null is a no-op");
}

/* -- Owners -- */

struct clearing {
    logos_response_owner_t* owner;
};

static void* clear_thread(void* arg)
{
    struct clearing* c = arg;
    logos_response_owner_clear(c->owner);
    return NULL;
}

static void owners(void)
{
    intptr_t live0 = p_live();
    logos_response_owner_t owner;
    const char* text = NULL;
    const uint64_t* list = NULL;
    logos_result_t r = p_arena("arena text", 3, 1000, &owner, &text, &list);
    int listed = list != NULL;
    for (int i = 0; listed && i < 1000; i++)
        listed = list[i] == (uint64_t)i;
    check(r.code == LOGOS_OK && owner.release != NULL && text && strcmp(text, "arena text") == 0 && listed,
          "an arena response: texts and a list, transferred to an owner");
    check(p_live() == live0 + 4, "the arena holds one block per allocation");
    check(((uintptr_t)text % 16) == 0 && ((uintptr_t)list % 16) == 0, "arena allocations are 16-aligned");
    struct clearing c = { &owner };
    pthread_t t;
    pthread_create(&t, NULL, clear_thread, &c);
    pthread_join(t, NULL);
    check(owner.state == NULL && owner.release == NULL && p_live() == live0,
          "logos_response_owner_clear on another thread releases every block and empties the owner");
    logos_response_owner_clear(&owner);
    check(1, "clearing an empty owner again is a no-op");

    r = p_arena("x", 0, 0, &owner, &text, &list);
    check(r.code == LOGOS_OK && owner.state == NULL && owner.release == NULL && list != NULL &&
              p_live() == live0,
          "an empty arena transfers as the empty owner; an empty list is non-null");

    p_fail_alloc(3);
    r = p_arena("arena text", 3, 10, &owner, &text, &list);
    check(r.code == LOGOS_ERR_MODULE && r.message && strstr(r.message, "out of memory") &&
              owner.release == NULL && p_live() == live0,
          "an allocation failure mid-response releases the arena and answers MODULE_ERROR");

    p_box(0, &owner);
    check(owner.release != NULL, "a boxed Rust value transfers as an owner");
    pthread_create(&t, NULL, clear_thread, &c);
    pthread_join(t, NULL);
    check(owner.release == NULL, "its release drops it on another thread");

    p_box(1, &owner);
    logos_response_owner_clear(&owner);
    check(owner.release == NULL, "a release whose drop panics returns: the panic does not cross the ABI");
}

/* -- Panics -- */

struct calling {
    void* inst;
    barrier_t* barrier;
    int guarded;
    logos_result_t r;
};

static void* call_thread(void* arg)
{
    struct calling* c = arg;
    barrier_wait(c->barrier);
    c->r = p_call(c->inst, 1, &c->guarded);
    c->r.message = NULL; /* the buffer is the thread's; compare codes only */
    return NULL;
}

static void panics(void)
{
    char reason[600];
    void* inst = p_inst_new();
    int g = -1;
    logos_result_t r = p_call(inst, 0, &g);
    check(r.code == LOGOS_OK && g == 0, "a call that returns runs");
    r = p_call(inst, 3, &g);
    check(r.code == LOGOS_ERR_NOT_AUTHORISED && g == 0 && !p_inst_reason(inst, (uint8_t*)reason, sizeof reason),
          "a failure the author returns does not fail the instance");
    r = p_call(inst, 1, &g);
    check(r.code == LOGOS_ERR_MODULE && r.message && strcmp(r.message, "panic in `probe`") == 0 && g == 2,
          "a panic answers MODULE_ERROR \"panic in `probe`\", the instance's first failure (G611)");
    check(p_inst_reason(inst, (uint8_t*)reason, sizeof reason) && strcmp(reason, "panic in `probe`") == 0,
          "the instance keeps the failed state and its first reason");
    r = p_call(inst, 0, &g);
    check(r.code == LOGOS_ERR_MODULE && r.message &&
              strcmp(r.message, "the module instance has failed") == 0 && g == 1,
          "a failed instance answers MODULE_ERROR without running the call");
    p_inst_free(inst);

    inst = p_inst_new();
    enum { N = 8 };
    barrier_t b;
    barrier_init(&b, N);
    struct calling cs[N];
    pthread_t ts[N];
    for (int i = 0; i < N; i++) {
        cs[i] = (struct calling){ inst, &b, -1, { 0 } };
        pthread_create(&ts[i], NULL, call_thread, &cs[i]);
    }
    int first = 0, others = 0;
    for (int i = 0; i < N; i++) {
        pthread_join(ts[i], NULL);
        first += cs[i].guarded == 2;
        others += (cs[i].guarded == 1 || cs[i].guarded == 3) && cs[i].r.code == LOGOS_ERR_MODULE;
    }
    barrier_destroy(&b);
    check(first == 1 && others == N - 1, "eight threads panicking at once: exactly one first failure");
    p_inst_free(inst);

    inst = p_inst_new();
    r = p_call(inst, 2, &g);
    check(r.code == LOGOS_ERR_MODULE && g == 2, "a panic payload whose drop panics is contained");
    p_inst_free(inst);

    r = p_init(1);
    check(r.code == LOGOS_ERR_MODULE && r.message && strcmp(r.message, "panic in `init`") == 0,
          "a panic in init fails init with MODULE_ERROR");
    r = p_init(2);
    check(r.code == LOGOS_ERR_NOT_AUTHORISED, "init's own failure is kept");
    r = p_init(0);
    check(r.code == LOGOS_OK, "init succeeds");
    check(p_destroy(1) == 1, "a panic in destroy is logged and destroy completes");
}

#define LOAD(var, name)                                                                            \
    do {                                                                                           \
        *(void**)&var = dlsym(lib, name);                                                          \
        if (!var) {                                                                                \
            printf("FAIL no symbol %s\n", name);                                                   \
            return 1;                                                                              \
        }                                                                                          \
    } while (0)

int main(int argc, char** argv)
{
    if (argc != 2) {
        fprintf(stderr, "usage: abi_host LIBRARY\n");
        return 2;
    }
    void* lib = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (!lib) {
        printf("FAIL dlopen: %s\n", dlerror());
        return 1;
    }
    LOAD(p_fail, "probe_fail");
    LOAD(p_ok, "probe_ok");
    LOAD(p_store, "probe_store");
    LOAD(p_free, "probe_free");
    LOAD(p_arena, "probe_arena");
    LOAD(p_fail_alloc, "probe_fail_arena_allocation");
    LOAD(p_live, "probe_live_blocks");
    LOAD(p_box, "probe_box_owner");
    LOAD(p_inst_new, "probe_instance_new");
    LOAD(p_inst_free, "probe_instance_free");
    LOAD(p_inst_reason, "probe_instance_reason");
    LOAD(p_call, "probe_call");
    LOAD(p_init, "probe_init");
    LOAD(p_destroy, "probe_destroy");

    printf("== diagnostics\n");
    diagnostics();
    diagnostics_per_thread();
    printf("== responses\n");
    responses();
    printf("== owners\n");
    owners();
    printf("== panics\n");
    panics();
    printf("%s: %d pass, %d fail\n", failures ? "FAILED" : "PASSED", passes, failures);
    return failures != 0;
}
