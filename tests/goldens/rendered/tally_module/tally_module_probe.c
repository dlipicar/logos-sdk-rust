/* tally_module_probe.c: the C side of the tally_module layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of tally_module_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "tally_module_types.h"

int main(void) {
    printf("typedef %s %zu %zu\n", "logos_tally_Step_t", sizeof(logos_tally_Step_t), alignof(logos_tally_Step_t));
    return 0;
}
