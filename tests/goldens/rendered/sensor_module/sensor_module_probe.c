/* sensor_module_probe.c: the C side of the sensor_module layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of sensor_module_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "sensor_module_types.h"

int main(void) {
    printf("typedef %s %zu %zu\n", "logos_metrics_types_Counter_t", sizeof(logos_metrics_types_Counter_t), alignof(logos_metrics_types_Counter_t));
    printf("struct %s %zu %zu\n", "logos_sensor_NS_control_Settings_t", sizeof(logos_sensor_NS_control_Settings_t), alignof(logos_sensor_NS_control_Settings_t));
    printf("member %s.%s %zu %zu\n", "logos_sensor_NS_control_Settings_t", "kind", offsetof(logos_sensor_NS_control_Settings_t, kind), sizeof(((logos_sensor_NS_control_Settings_t *)0)->kind));
    printf("member %s.%s %zu %zu\n", "logos_sensor_NS_control_Settings_t", "limit", offsetof(logos_sensor_NS_control_Settings_t, limit), sizeof(((logos_sensor_NS_control_Settings_t *)0)->limit));
    return 0;
}
