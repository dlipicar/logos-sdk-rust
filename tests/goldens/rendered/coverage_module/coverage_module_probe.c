/* coverage_module_probe.c: the C side of the coverage_module layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of coverage_module_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "coverage_module_types.h"

int main(void) {
    printf("typedef %s %zu %zu\n", "logos_tstr_size_8_t", sizeof(logos_tstr_size_8_t), alignof(logos_tstr_size_8_t));
    printf("struct %s %zu %zu\n", "logos_coverage_Flag_AR_False_t", sizeof(logos_coverage_Flag_AR_False_t), alignof(logos_coverage_Flag_AR_False_t));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Flag_AR_False_t", "n", offsetof(logos_coverage_Flag_AR_False_t, n), sizeof(((logos_coverage_Flag_AR_False_t *)0)->n));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Flag_AR_False_t", "on", offsetof(logos_coverage_Flag_AR_False_t, on), sizeof(((logos_coverage_Flag_AR_False_t *)0)->on));
    printf("struct %s %zu %zu\n", "logos_coverage_Flag_AR_True_t", sizeof(logos_coverage_Flag_AR_True_t), alignof(logos_coverage_Flag_AR_True_t));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Flag_AR_True_t", "n", offsetof(logos_coverage_Flag_AR_True_t, n), sizeof(((logos_coverage_Flag_AR_True_t *)0)->n));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Flag_AR_True_t", "on", offsetof(logos_coverage_Flag_AR_True_t, on), sizeof(((logos_coverage_Flag_AR_True_t *)0)->on));
    printf("typedef %s %zu %zu\n", "logos_coverage_Level_KIND_t", sizeof(logos_coverage_Level_KIND_t), alignof(logos_coverage_Level_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_coverage_Level_CASE_Neg1", (unsigned)(LOGOS_ARM_coverage_Level_CASE_Neg1));
    printf("case %s %u\n", "LOGOS_ARM_coverage_Level_CASE_Neg2", (unsigned)(LOGOS_ARM_coverage_Level_CASE_Neg2));
    printf("case %s %u\n", "LOGOS_ARM_coverage_Level_CASE_Num0", (unsigned)(LOGOS_ARM_coverage_Level_CASE_Num0));
    printf("struct %s %zu %zu\n", "logos_coverage_Level_t", sizeof(logos_coverage_Level_t), alignof(logos_coverage_Level_t));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Level_t", "kind", offsetof(logos_coverage_Level_t, kind), sizeof(((logos_coverage_Level_t *)0)->kind));
    printf("struct %s %zu %zu\n", "logos_coverage_Sign_AR_Neg1_t", sizeof(logos_coverage_Sign_AR_Neg1_t), alignof(logos_coverage_Sign_AR_Neg1_t));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Sign_AR_Neg1_t", "sign", offsetof(logos_coverage_Sign_AR_Neg1_t, sign), sizeof(((logos_coverage_Sign_AR_Neg1_t *)0)->sign));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Sign_AR_Neg1_t", "v", offsetof(logos_coverage_Sign_AR_Neg1_t, v), sizeof(((logos_coverage_Sign_AR_Neg1_t *)0)->v));
    printf("struct %s %zu %zu\n", "logos_coverage_Sign_AR_Num1_t", sizeof(logos_coverage_Sign_AR_Num1_t), alignof(logos_coverage_Sign_AR_Num1_t));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Sign_AR_Num1_t", "sign", offsetof(logos_coverage_Sign_AR_Num1_t, sign), sizeof(((logos_coverage_Sign_AR_Num1_t *)0)->sign));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Sign_AR_Num1_t", "v", offsetof(logos_coverage_Sign_AR_Num1_t, v), sizeof(((logos_coverage_Sign_AR_Num1_t *)0)->v));
    printf("struct %s %zu %zu\n", "logos_coverage_Widths_t", sizeof(logos_coverage_Widths_t), alignof(logos_coverage_Widths_t));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Widths_t", "code", offsetof(logos_coverage_Widths_t, code), sizeof(((logos_coverage_Widths_t *)0)->code));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Widths_t", "short_", offsetof(logos_coverage_Widths_t, short_), sizeof(((logos_coverage_Widths_t *)0)->short_));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Widths_t", "small", offsetof(logos_coverage_Widths_t, small), sizeof(((logos_coverage_Widths_t *)0)->small));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Widths_t", "word", offsetof(logos_coverage_Widths_t, word), sizeof(((logos_coverage_Widths_t *)0)->word));
    printf("typedef %s %zu %zu\n", "logos_coverage_Flag_KIND_t", sizeof(logos_coverage_Flag_KIND_t), alignof(logos_coverage_Flag_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_coverage_Flag_CASE_False", (unsigned)(LOGOS_ARM_coverage_Flag_CASE_False));
    printf("case %s %u\n", "LOGOS_ARM_coverage_Flag_CASE_True", (unsigned)(LOGOS_ARM_coverage_Flag_CASE_True));
    printf("struct %s %zu %zu\n", "logos_coverage_Flag_t", sizeof(logos_coverage_Flag_t), alignof(logos_coverage_Flag_t));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Flag_t", "kind", offsetof(logos_coverage_Flag_t, kind), sizeof(((logos_coverage_Flag_t *)0)->kind));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Flag_t", "value", offsetof(logos_coverage_Flag_t, value), sizeof(((logos_coverage_Flag_t *)0)->value));
    printf("member %s.value.%s %zu %zu\n", "logos_coverage_Flag_t", "arm_False", offsetof(logos_coverage_Flag_t, value.arm_False), sizeof(((logos_coverage_Flag_t *)0)->value.arm_False));
    printf("member %s.value.%s %zu %zu\n", "logos_coverage_Flag_t", "arm_True", offsetof(logos_coverage_Flag_t, value.arm_True), sizeof(((logos_coverage_Flag_t *)0)->value.arm_True));
    printf("typedef %s %zu %zu\n", "logos_coverage_Sign_KIND_t", sizeof(logos_coverage_Sign_KIND_t), alignof(logos_coverage_Sign_KIND_t));
    printf("case %s %u\n", "LOGOS_ARM_coverage_Sign_CASE_Neg1", (unsigned)(LOGOS_ARM_coverage_Sign_CASE_Neg1));
    printf("case %s %u\n", "LOGOS_ARM_coverage_Sign_CASE_Num1", (unsigned)(LOGOS_ARM_coverage_Sign_CASE_Num1));
    printf("struct %s %zu %zu\n", "logos_coverage_Sign_t", sizeof(logos_coverage_Sign_t), alignof(logos_coverage_Sign_t));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Sign_t", "kind", offsetof(logos_coverage_Sign_t, kind), sizeof(((logos_coverage_Sign_t *)0)->kind));
    printf("member %s.%s %zu %zu\n", "logos_coverage_Sign_t", "value", offsetof(logos_coverage_Sign_t, value), sizeof(((logos_coverage_Sign_t *)0)->value));
    printf("member %s.value.%s %zu %zu\n", "logos_coverage_Sign_t", "arm_Neg1", offsetof(logos_coverage_Sign_t, value.arm_Neg1), sizeof(((logos_coverage_Sign_t *)0)->value.arm_Neg1));
    printf("member %s.value.%s %zu %zu\n", "logos_coverage_Sign_t", "arm_Num1", offsetof(logos_coverage_Sign_t, value.arm_Num1), sizeof(((logos_coverage_Sign_t *)0)->value.arm_Num1));
    return 0;
}
