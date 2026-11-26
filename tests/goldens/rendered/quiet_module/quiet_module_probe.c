/* quiet_module_probe.c: the C side of the quiet_module layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of quiet_module_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "quiet_module_types.h"

int main(void) {
    printf("typedef %s %zu %zu\n", "logos_hush_Level_t", sizeof(logos_hush_Level_t), alignof(logos_hush_Level_t));
    return 0;
}
