/* fetch_fake_module_probe.c: the C side of the fetch_fake_module layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of fetch_fake_module_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "fetch_fake_module_types.h"

int main(void) {
    printf("typedef %s %zu %zu\n", "logos_bstr_size_0_1048576_t", sizeof(logos_bstr_size_0_1048576_t), alignof(logos_bstr_size_0_1048576_t));
    printf("typedef %s %zu %zu\n", "logos_tstr_size_1_256_t", sizeof(logos_tstr_size_1_256_t), alignof(logos_tstr_size_1_256_t));
    printf("struct %s %zu %zu\n", "logos_fetch_fake_Set_readiness_request_Held_LI_t", sizeof(logos_fetch_fake_Set_readiness_request_Held_LI_t), alignof(logos_fetch_fake_Set_readiness_request_Held_LI_t));
    printf("member %s.%s %zu %zu\n", "logos_fetch_fake_Set_readiness_request_Held_LI_t", "data", offsetof(logos_fetch_fake_Set_readiness_request_Held_LI_t, data), sizeof(((logos_fetch_fake_Set_readiness_request_Held_LI_t *)0)->data));
    printf("member %s.%s %zu %zu\n", "logos_fetch_fake_Set_readiness_request_Held_LI_t", "len", offsetof(logos_fetch_fake_Set_readiness_request_Held_LI_t, len), sizeof(((logos_fetch_fake_Set_readiness_request_Held_LI_t *)0)->len));
    printf("typedef %s %zu %zu\n", "logos_fetch_fake_Set_readiness_request_Readiness_KIND_t", sizeof(logos_fetch_fake_Set_readiness_request_Readiness_KIND_t), alignof(logos_fetch_fake_Set_readiness_request_Readiness_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Offline", (unsigned)(LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Offline));
    printf("case %s %u\n", "LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Ready", (unsigned)(LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Ready));
    printf("case %s %u\n", "LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Starting", (unsigned)(LOGOS_ARM_fetch_fake_Set_readiness_request_Readiness_CASE_Starting));
    printf("struct %s %zu %zu\n", "logos_fetch_fake_Set_readiness_request_Readiness_t", sizeof(logos_fetch_fake_Set_readiness_request_Readiness_t), alignof(logos_fetch_fake_Set_readiness_request_Readiness_t));
    printf("member %s.%s %zu %zu\n", "logos_fetch_fake_Set_readiness_request_Readiness_t", "kind", offsetof(logos_fetch_fake_Set_readiness_request_Readiness_t, kind), sizeof(((logos_fetch_fake_Set_readiness_request_Readiness_t *)0)->kind));
    printf("typedef %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Failure_Code_KIND_t", sizeof(logos_lcn_NS_storage_fetch_Failure_Code_KIND_t), alignof(logos_lcn_NS_storage_fetch_Failure_Code_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Invalid_length", (unsigned)(LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Invalid_length));
    printf("case %s %u\n", "LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Invalid_locator", (unsigned)(LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Invalid_locator));
    printf("case %s %u\n", "LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Not_ready", (unsigned)(LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Not_ready));
    printf("case %s %u\n", "LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Out_of_range", (unsigned)(LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Out_of_range));
    printf("case %s %u\n", "LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Unavailable", (unsigned)(LOGOS_ARM_lcn_NS_storage_fetch_Failure_Code_CASE_Unavailable));
    printf("struct %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Failure_Code_t", sizeof(logos_lcn_NS_storage_fetch_Failure_Code_t), alignof(logos_lcn_NS_storage_fetch_Failure_Code_t));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Failure_Code_t", "kind", offsetof(logos_lcn_NS_storage_fetch_Failure_Code_t, kind), sizeof(((logos_lcn_NS_storage_fetch_Failure_Code_t *)0)->kind));
    printf("struct %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Locator_t", sizeof(logos_lcn_NS_storage_fetch_Locator_t), alignof(logos_lcn_NS_storage_fetch_Locator_t));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Locator_t", "data", offsetof(logos_lcn_NS_storage_fetch_Locator_t, data), sizeof(((logos_lcn_NS_storage_fetch_Locator_t *)0)->data));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Locator_t", "len", offsetof(logos_lcn_NS_storage_fetch_Locator_t, len), sizeof(((logos_lcn_NS_storage_fetch_Locator_t *)0)->len));
    printf("struct %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t", sizeof(logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t), alignof(logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t", "data", offsetof(logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t, data), sizeof(((logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t *)0)->data));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t", "data_len", offsetof(logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t, data_len), sizeof(((logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_data_t *)0)->data_len));
    printf("typedef %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Readiness_KIND_t", sizeof(logos_lcn_NS_storage_fetch_Readiness_KIND_t), alignof(logos_lcn_NS_storage_fetch_Readiness_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Offline", (unsigned)(LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Offline));
    printf("case %s %u\n", "LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Ready", (unsigned)(LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Ready));
    printf("case %s %u\n", "LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Starting", (unsigned)(LOGOS_ARM_lcn_NS_storage_fetch_Readiness_CASE_Starting));
    printf("struct %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Readiness_t", sizeof(logos_lcn_NS_storage_fetch_Readiness_t), alignof(logos_lcn_NS_storage_fetch_Readiness_t));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Readiness_t", "kind", offsetof(logos_lcn_NS_storage_fetch_Readiness_t, kind), sizeof(((logos_lcn_NS_storage_fetch_Readiness_t *)0)->kind));
    printf("struct %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t", sizeof(logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t), alignof(logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t", "size", offsetof(logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t, size), sizeof(((logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_size_t *)0)->size));
    printf("struct %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Failure_t", sizeof(logos_lcn_NS_storage_fetch_Failure_t), alignof(logos_lcn_NS_storage_fetch_Failure_t));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Failure_t", "code", offsetof(logos_lcn_NS_storage_fetch_Failure_t, code), sizeof(((logos_lcn_NS_storage_fetch_Failure_t *)0)->code));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Failure_t", "has_detail", offsetof(logos_lcn_NS_storage_fetch_Failure_t, has_detail), sizeof(((logos_lcn_NS_storage_fetch_Failure_t *)0)->has_detail));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Failure_t", "detail", offsetof(logos_lcn_NS_storage_fetch_Failure_t, detail), sizeof(((logos_lcn_NS_storage_fetch_Failure_t *)0)->detail));
    printf("struct %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t", sizeof(logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t), alignof(logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t", "readiness", offsetof(logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t, readiness), sizeof(((logos_lcn_NS_storage_fetch_Fetch_readiness_changed_event_t *)0)->readiness));
    printf("struct %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t", sizeof(logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t), alignof(logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t", "failure", offsetof(logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t, failure), sizeof(((logos_lcn_NS_storage_fetch_Read_object_response_AR_Map_failure_t *)0)->failure));
    printf("struct %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t", sizeof(logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t), alignof(logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t", "failure", offsetof(logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t, failure), sizeof(((logos_lcn_NS_storage_fetch_Stat_object_response_AR_Map_failure_t *)0)->failure));
    printf("typedef %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Read_object_response_KIND_t", sizeof(logos_lcn_NS_storage_fetch_Read_object_response_KIND_t), alignof(logos_lcn_NS_storage_fetch_Read_object_response_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_lcn_NS_storage_fetch_Read_object_response_CASE_Map_data", (unsigned)(LOGOS_ARM_lcn_NS_storage_fetch_Read_object_response_CASE_Map_data));
    printf("case %s %u\n", "LOGOS_ARM_lcn_NS_storage_fetch_Read_object_response_CASE_Map_failure", (unsigned)(LOGOS_ARM_lcn_NS_storage_fetch_Read_object_response_CASE_Map_failure));
    printf("struct %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Read_object_response_t", sizeof(logos_lcn_NS_storage_fetch_Read_object_response_t), alignof(logos_lcn_NS_storage_fetch_Read_object_response_t));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Read_object_response_t", "kind", offsetof(logos_lcn_NS_storage_fetch_Read_object_response_t, kind), sizeof(((logos_lcn_NS_storage_fetch_Read_object_response_t *)0)->kind));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Read_object_response_t", "value", offsetof(logos_lcn_NS_storage_fetch_Read_object_response_t, value), sizeof(((logos_lcn_NS_storage_fetch_Read_object_response_t *)0)->value));
    printf("member %s.value.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Read_object_response_t", "arm_Map_data", offsetof(logos_lcn_NS_storage_fetch_Read_object_response_t, value.arm_Map_data), sizeof(((logos_lcn_NS_storage_fetch_Read_object_response_t *)0)->value.arm_Map_data));
    printf("member %s.value.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Read_object_response_t", "arm_Map_failure", offsetof(logos_lcn_NS_storage_fetch_Read_object_response_t, value.arm_Map_failure), sizeof(((logos_lcn_NS_storage_fetch_Read_object_response_t *)0)->value.arm_Map_failure));
    printf("typedef %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Stat_object_response_KIND_t", sizeof(logos_lcn_NS_storage_fetch_Stat_object_response_KIND_t), alignof(logos_lcn_NS_storage_fetch_Stat_object_response_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_lcn_NS_storage_fetch_Stat_object_response_CASE_Map_failure", (unsigned)(LOGOS_ARM_lcn_NS_storage_fetch_Stat_object_response_CASE_Map_failure));
    printf("case %s %u\n", "LOGOS_ARM_lcn_NS_storage_fetch_Stat_object_response_CASE_Map_size", (unsigned)(LOGOS_ARM_lcn_NS_storage_fetch_Stat_object_response_CASE_Map_size));
    printf("struct %s %zu %zu\n", "logos_lcn_NS_storage_fetch_Stat_object_response_t", sizeof(logos_lcn_NS_storage_fetch_Stat_object_response_t), alignof(logos_lcn_NS_storage_fetch_Stat_object_response_t));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Stat_object_response_t", "kind", offsetof(logos_lcn_NS_storage_fetch_Stat_object_response_t, kind), sizeof(((logos_lcn_NS_storage_fetch_Stat_object_response_t *)0)->kind));
    printf("member %s.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Stat_object_response_t", "value", offsetof(logos_lcn_NS_storage_fetch_Stat_object_response_t, value), sizeof(((logos_lcn_NS_storage_fetch_Stat_object_response_t *)0)->value));
    printf("member %s.value.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Stat_object_response_t", "arm_Map_failure", offsetof(logos_lcn_NS_storage_fetch_Stat_object_response_t, value.arm_Map_failure), sizeof(((logos_lcn_NS_storage_fetch_Stat_object_response_t *)0)->value.arm_Map_failure));
    printf("member %s.value.%s %zu %zu\n", "logos_lcn_NS_storage_fetch_Stat_object_response_t", "arm_Map_size", offsetof(logos_lcn_NS_storage_fetch_Stat_object_response_t, value.arm_Map_size), sizeof(((logos_lcn_NS_storage_fetch_Stat_object_response_t *)0)->value.arm_Map_size));
    return 0;
}
