/* R2's export host: loads one binding's module library, built from the goldens' staticlib with
 * the binding's rendered export list applied, and checks the symbols the module file completes
 * from description data (planning's ruling for R2, 2026-11-26):
 *   - `_MODULE_name` returns the binding's module name;
 *   - `_MODULE_call_surface` returns the binding's call-surface descriptor, for a provider;
 *   - `_MODULE_init` reaches the stub hooks and fails with LOGOS_ERR_MODULE and their message.
 * The expected data comes from the description, by the kit's reader (desc_tools binding).
 *
 * Usage: exports_host LIBRARY PREFIX MODULE SURFACE_HEX|-
 * where PREFIX is `logos_<module-C>`. Prints one line per check and PASSED or FAILED last. */

#include "logos_types.h"

#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef const char* (*name_fn)(void);
typedef const uint8_t* (*surface_fn)(size_t*);
typedef logos_result_t (*init_fn)(const logos_module_init_input_t*, logos_module_context_t**);

static int failures;

static void check(int ok, const char* what) {
    printf("%s %s\n", ok ? "ok  " : "FAIL", what);
    if (!ok) {
        failures++;
    }
}

static void* symbol(void* lib, const char* prefix, const char* suffix) {
    char name[512];
    snprintf(name, sizeof name, "%s_%s", prefix, suffix);
    return dlsym(lib, name);
}

static int hex_digit(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    return -1;
}

int main(int argc, char** argv) {
    if (argc != 5) {
        fprintf(stderr, "usage: exports_host LIBRARY PREFIX MODULE SURFACE_HEX|-\n");
        return 2;
    }
    void* lib = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (lib == NULL) {
        printf("FAIL dlopen: %s\nFAILED\n", dlerror());
        return 1;
    }
    const char* prefix = argv[2];

    name_fn name = (name_fn)symbol(lib, prefix, "MODULE_name");
    check(name != NULL, "_MODULE_name is exported");
    if (name != NULL) {
        const char* n = name();
        check(n != NULL && strcmp(n, argv[3]) == 0, "_MODULE_name returns the binding's module name");
    }

    surface_fn surface = (surface_fn)symbol(lib, prefix, "MODULE_call_surface");
    if (strcmp(argv[4], "-") == 0) {
        check(surface == NULL, "no _MODULE_call_surface for a binding that is no provider");
    } else {
        size_t want = strlen(argv[4]) / 2;
        uint8_t* bytes = malloc(want + 1);
        for (size_t i = 0; i < want; i++) {
            bytes[i] = (uint8_t)(hex_digit(argv[4][2 * i]) << 4 | hex_digit(argv[4][2 * i + 1]));
        }
        check(surface != NULL, "_MODULE_call_surface is exported");
        if (surface != NULL) {
            size_t len = 0;
            const uint8_t* got = surface(&len);
            check(got != NULL && len == want && memcmp(got, bytes, want) == 0,
                  "_MODULE_call_surface returns the binding's descriptor");
        }
        free(bytes);
    }

    init_fn init = (init_fn)symbol(lib, prefix, "MODULE_init");
    check(init != NULL, "_MODULE_init is exported");
    if (init != NULL) {
        logos_module_context_t* ctx = NULL;
        logos_result_t r = init(NULL, &ctx);
        char want[600];
        snprintf(want, sizeof want, "%s: init has no implementation", argv[3]);
        check(r.code == LOGOS_ERR_MODULE && r.message != NULL && strcmp(r.message, want) == 0 &&
                  ctx == NULL,
              "_MODULE_init reaches the stub hooks");
    }

    printf("%s\n", failures == 0 ? "PASSED" : "FAILED");
    return failures == 0 ? 0 : 1;
}
