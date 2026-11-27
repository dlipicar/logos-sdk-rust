/* logos_probe.c: the C side of the logos layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of logos_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "logos_types.h"

int main(void) {
    printf("typedef %s %zu %zu\n", "logos_bstr_size_1_4096_t", sizeof(logos_bstr_size_1_4096_t), alignof(logos_bstr_size_1_4096_t));
    printf("typedef %s %zu %zu\n", "logos_error_code_t", sizeof(logos_error_code_t), alignof(logos_error_code_t));
    printf("case %s %u\n", "LOGOS_OK", (unsigned)(LOGOS_OK));
    printf("case %s %u\n", "LOGOS_ERR_METHOD_NOT_FOUND", (unsigned)(LOGOS_ERR_METHOD_NOT_FOUND));
    printf("case %s %u\n", "LOGOS_ERR_INVALID_PARAMS", (unsigned)(LOGOS_ERR_INVALID_PARAMS));
    printf("case %s %u\n", "LOGOS_ERR_MODULE", (unsigned)(LOGOS_ERR_MODULE));
    printf("case %s %u\n", "LOGOS_ERR_NOT_AUTHORISED", (unsigned)(LOGOS_ERR_NOT_AUTHORISED));
    printf("case %s %u\n", "LOGOS_ERR_TRANSPORT", (unsigned)(LOGOS_ERR_TRANSPORT));
    printf("case %s %u\n", "LOGOS_ERR_TIMEOUT", (unsigned)(LOGOS_ERR_TIMEOUT));
    printf("case %s %u\n", "LOGOS_ERR_VERSION_MISMATCH", (unsigned)(LOGOS_ERR_VERSION_MISMATCH));
    printf("case %s %u\n", "LOGOS_ERR_NOT_READY", (unsigned)(LOGOS_ERR_NOT_READY));
    printf("case %s %u\n", "LOGOS_ERR_CANCELLED", (unsigned)(LOGOS_ERR_CANCELLED));
    printf("struct %s %zu %zu\n", "logos_error_detail_t", sizeof(logos_error_detail_t), alignof(logos_error_detail_t));
    printf("member %s.%s %zu %zu\n", "logos_error_detail_t", "data", offsetof(logos_error_detail_t, data), sizeof(((logos_error_detail_t *)0)->data));
    printf("member %s.%s %zu %zu\n", "logos_error_detail_t", "len", offsetof(logos_error_detail_t, len), sizeof(((logos_error_detail_t *)0)->len));
    printf("typedef %s %zu %zu\n", "logos_invalid_params_path_segment_kind_t", sizeof(logos_invalid_params_path_segment_kind_t), alignof(logos_invalid_params_path_segment_kind_t));
    printf("case %s %u\n", "LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_0", (unsigned)(LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_0));
    printf("case %s %u\n", "LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_1", (unsigned)(LOGOS_INVALID_PARAMS_PATH_SEGMENT_ARM_1));
    printf("struct %s %zu %zu\n", "logos_invalid_params_path_segment_t", sizeof(logos_invalid_params_path_segment_t), alignof(logos_invalid_params_path_segment_t));
    printf("member %s.%s %zu %zu\n", "logos_invalid_params_path_segment_t", "kind", offsetof(logos_invalid_params_path_segment_t, kind), sizeof(((logos_invalid_params_path_segment_t *)0)->kind));
    printf("member %s.%s %zu %zu\n", "logos_invalid_params_path_segment_t", "value", offsetof(logos_invalid_params_path_segment_t, value), sizeof(((logos_invalid_params_path_segment_t *)0)->value));
    printf("member %s.value.%s %zu %zu\n", "logos_invalid_params_path_segment_t", "arm_0", offsetof(logos_invalid_params_path_segment_t, value.arm_0), sizeof(((logos_invalid_params_path_segment_t *)0)->value.arm_0));
    printf("member %s.value.%s %zu %zu\n", "logos_invalid_params_path_segment_t", "arm_1", offsetof(logos_invalid_params_path_segment_t, value.arm_1), sizeof(((logos_invalid_params_path_segment_t *)0)->value.arm_1));
    printf("typedef %s %zu %zu\n", "logos_invalid_params_reason_kind_t", sizeof(logos_invalid_params_reason_kind_t), alignof(logos_invalid_params_reason_kind_t));
    printf("case %s %u\n", "LOGOS_INVALID_PARAMS_REASON_ARM_0", (unsigned)(LOGOS_INVALID_PARAMS_REASON_ARM_0));
    printf("case %s %u\n", "LOGOS_INVALID_PARAMS_REASON_ARM_1", (unsigned)(LOGOS_INVALID_PARAMS_REASON_ARM_1));
    printf("case %s %u\n", "LOGOS_INVALID_PARAMS_REASON_ARM_2", (unsigned)(LOGOS_INVALID_PARAMS_REASON_ARM_2));
    printf("case %s %u\n", "LOGOS_INVALID_PARAMS_REASON_ARM_3", (unsigned)(LOGOS_INVALID_PARAMS_REASON_ARM_3));
    printf("struct %s %zu %zu\n", "logos_invalid_params_reason_t", sizeof(logos_invalid_params_reason_t), alignof(logos_invalid_params_reason_t));
    printf("member %s.%s %zu %zu\n", "logos_invalid_params_reason_t", "kind", offsetof(logos_invalid_params_reason_t, kind), sizeof(((logos_invalid_params_reason_t *)0)->kind));
    printf("struct %s %zu %zu\n", "logos_schema_commitment_t", sizeof(logos_schema_commitment_t), alignof(logos_schema_commitment_t));
    printf("member %s.%s %zu %zu\n", "logos_schema_commitment_t", "commitment_model", offsetof(logos_schema_commitment_t, commitment_model), sizeof(((logos_schema_commitment_t *)0)->commitment_model));
    printf("member %s.%s %zu %zu\n", "logos_schema_commitment_t", "hash_profile", offsetof(logos_schema_commitment_t, hash_profile), sizeof(((logos_schema_commitment_t *)0)->hash_profile));
    printf("member %s.%s %zu %zu\n", "logos_schema_commitment_t", "hash_suite", offsetof(logos_schema_commitment_t, hash_suite), sizeof(((logos_schema_commitment_t *)0)->hash_suite));
    printf("member %s.%s %zu %zu\n", "logos_schema_commitment_t", "schema_root", offsetof(logos_schema_commitment_t, schema_root), sizeof(((logos_schema_commitment_t *)0)->schema_root));
    printf("struct %s %zu %zu\n", "logos_invalid_params_detail_t", sizeof(logos_invalid_params_detail_t), alignof(logos_invalid_params_detail_t));
    printf("member %s.%s %zu %zu\n", "logos_invalid_params_detail_t", "has_path", offsetof(logos_invalid_params_detail_t, has_path), sizeof(((logos_invalid_params_detail_t *)0)->has_path));
    printf("member %s.%s %zu %zu\n", "logos_invalid_params_detail_t", "path", offsetof(logos_invalid_params_detail_t, path), sizeof(((logos_invalid_params_detail_t *)0)->path));
    printf("member %s.%s %zu %zu\n", "logos_invalid_params_detail_t", "path_count", offsetof(logos_invalid_params_detail_t, path_count), sizeof(((logos_invalid_params_detail_t *)0)->path_count));
    printf("member %s.%s %zu %zu\n", "logos_invalid_params_detail_t", "reason", offsetof(logos_invalid_params_detail_t, reason), sizeof(((logos_invalid_params_detail_t *)0)->reason));
    return 0;
}
