/* gauge_module_probe.c: the C side of the gauge_module layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of gauge_module_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "gauge_module_types.h"

int main(void) {
    printf("struct %s %zu %zu\n", "logos_gauge_Alarm_event_t", sizeof(logos_gauge_Alarm_event_t), alignof(logos_gauge_Alarm_event_t));
    printf("member %s.%s %zu %zu\n", "logos_gauge_Alarm_event_t", "bound", offsetof(logos_gauge_Alarm_event_t, bound), sizeof(((logos_gauge_Alarm_event_t *)0)->bound));
    printf("member %s.%s %zu %zu\n", "logos_gauge_Alarm_event_t", "level", offsetof(logos_gauge_Alarm_event_t, level), sizeof(((logos_gauge_Alarm_event_t *)0)->level));
    printf("struct %s %zu %zu\n", "logos_gauge_Level_event_t", sizeof(logos_gauge_Level_event_t), alignof(logos_gauge_Level_event_t));
    printf("member %s.%s %zu %zu\n", "logos_gauge_Level_event_t", "level", offsetof(logos_gauge_Level_event_t, level), sizeof(((logos_gauge_Level_event_t *)0)->level));
    return 0;
}
