/* tuner_module_probe.c: the C side of the tuner_module layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of tuner_module_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "tuner_module_types.h"

int main(void) {
    printf("typedef %s %zu %zu\n", "logos_radio_Band_KIND_t", sizeof(logos_radio_Band_KIND_t), alignof(logos_radio_Band_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_radio_Band_CASE_Am", (unsigned)(LOGOS_ARM_radio_Band_CASE_Am));
    printf("case %s %u\n", "LOGOS_ARM_radio_Band_CASE_Fm", (unsigned)(LOGOS_ARM_radio_Band_CASE_Fm));
    printf("struct %s %zu %zu\n", "logos_radio_Band_t", sizeof(logos_radio_Band_t), alignof(logos_radio_Band_t));
    printf("member %s.%s %zu %zu\n", "logos_radio_Band_t", "kind", offsetof(logos_radio_Band_t, kind), sizeof(((logos_radio_Band_t *)0)->kind));
    return 0;
}
