/* watch_module_probe.c: the C side of the watch_module layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of watch_module_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "watch_module_types.h"

int main(void) {
    printf("typedef %s %zu %zu\n", "logos_tstr_size_0_512_t", sizeof(logos_tstr_size_0_512_t), alignof(logos_tstr_size_0_512_t));
    return 0;
}
