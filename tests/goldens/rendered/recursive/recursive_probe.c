/* recursive_probe.c: the C side of the recursive layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of recursive_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "recursive_types.h"

int main(void) {
    printf("struct %s %zu %zu\n", "logos_recursive_Left_t", sizeof(logos_recursive_Left_t), alignof(logos_recursive_Left_t));
    printf("member %s.%s %zu %zu\n", "logos_recursive_Left_t", "has_right", offsetof(logos_recursive_Left_t, has_right), sizeof(((logos_recursive_Left_t *)0)->has_right));
    printf("member %s.%s %zu %zu\n", "logos_recursive_Left_t", "right", offsetof(logos_recursive_Left_t, right), sizeof(((logos_recursive_Left_t *)0)->right));
    printf("struct %s %zu %zu\n", "logos_recursive_Node_t", sizeof(logos_recursive_Node_t), alignof(logos_recursive_Node_t));
    printf("member %s.%s %zu %zu\n", "logos_recursive_Node_t", "has_next", offsetof(logos_recursive_Node_t, has_next), sizeof(((logos_recursive_Node_t *)0)->has_next));
    printf("member %s.%s %zu %zu\n", "logos_recursive_Node_t", "next", offsetof(logos_recursive_Node_t, next), sizeof(((logos_recursive_Node_t *)0)->next));
    printf("member %s.%s %zu %zu\n", "logos_recursive_Node_t", "value", offsetof(logos_recursive_Node_t, value), sizeof(((logos_recursive_Node_t *)0)->value));
    printf("struct %s %zu %zu\n", "logos_recursive_Right_t", sizeof(logos_recursive_Right_t), alignof(logos_recursive_Right_t));
    printf("member %s.%s %zu %zu\n", "logos_recursive_Right_t", "has_left", offsetof(logos_recursive_Right_t, has_left), sizeof(((logos_recursive_Right_t *)0)->has_left));
    printf("member %s.%s %zu %zu\n", "logos_recursive_Right_t", "left", offsetof(logos_recursive_Right_t, left), sizeof(((logos_recursive_Right_t *)0)->left));
    printf("struct %s %zu %zu\n", "logos_recursive_Branch_t", sizeof(logos_recursive_Branch_t), alignof(logos_recursive_Branch_t));
    printf("member %s.%s %zu %zu\n", "logos_recursive_Branch_t", "node", offsetof(logos_recursive_Branch_t, node), sizeof(((logos_recursive_Branch_t *)0)->node));
    return 0;
}
