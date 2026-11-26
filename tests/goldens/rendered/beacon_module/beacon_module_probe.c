/* beacon_module_probe.c: the C side of the beacon_module layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of beacon_module_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "beacon_module_types.h"

int main(void) {
    printf("struct %s %zu %zu\n", "logos_beacon_Flashed_event_t", sizeof(logos_beacon_Flashed_event_t), alignof(logos_beacon_Flashed_event_t));
    printf("member %s.%s %zu %zu\n", "logos_beacon_Flashed_event_t", "count", offsetof(logos_beacon_Flashed_event_t, count), sizeof(((logos_beacon_Flashed_event_t *)0)->count));
    return 0;
}
