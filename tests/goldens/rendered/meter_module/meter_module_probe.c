/* meter_module_probe.c: the C side of the meter_module layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of meter_module_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "meter_module_types.h"

int main(void) {
    printf("typedef %s %zu %zu\n", "logos_tstr_size_1_64_t", sizeof(logos_tstr_size_1_64_t), alignof(logos_tstr_size_1_64_t));
    printf("struct %s %zu %zu\n", "logos_meter_Changed_event_t", sizeof(logos_meter_Changed_event_t), alignof(logos_meter_Changed_event_t));
    printf("member %s.%s %zu %zu\n", "logos_meter_Changed_event_t", "value", offsetof(logos_meter_Changed_event_t, value), sizeof(((logos_meter_Changed_event_t *)0)->value));
    printf("struct %s %zu %zu\n", "logos_meter_Reading_t", sizeof(logos_meter_Reading_t), alignof(logos_meter_Reading_t));
    printf("member %s.%s %zu %zu\n", "logos_meter_Reading_t", "has_label", offsetof(logos_meter_Reading_t, has_label), sizeof(((logos_meter_Reading_t *)0)->has_label));
    printf("member %s.%s %zu %zu\n", "logos_meter_Reading_t", "label", offsetof(logos_meter_Reading_t, label), sizeof(((logos_meter_Reading_t *)0)->label));
    printf("member %s.%s %zu %zu\n", "logos_meter_Reading_t", "value", offsetof(logos_meter_Reading_t, value), sizeof(((logos_meter_Reading_t *)0)->value));
    return 0;
}
