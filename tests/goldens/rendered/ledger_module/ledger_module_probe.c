/* ledger_module_probe.c: the C side of the ledger_module layout probe, rendered by logos-sdk-gen.
   It prints each size, alignment, offset and case value of ledger_module_types.h. Do not edit. */
#include <stdalign.h>
#include <stddef.h>
#include <stdio.h>

#include "ledger_module_types.h"

int main(void) {
    printf("typedef %s %zu %zu\n", "logos_bstr_size_1_256_t", sizeof(logos_bstr_size_1_256_t), alignof(logos_bstr_size_1_256_t));
    printf("typedef %s %zu %zu\n", "logos_tstr_size_0_256_t", sizeof(logos_tstr_size_0_256_t), alignof(logos_tstr_size_0_256_t));
    printf("typedef %s %zu %zu\n", "logos_tstr_size_1_64_t", sizeof(logos_tstr_size_1_64_t), alignof(logos_tstr_size_1_64_t));
    printf("struct %s %zu %zu\n", "logos_ledger_Posted_event_t", sizeof(logos_ledger_Posted_event_t), alignof(logos_ledger_Posted_event_t));
    printf("member %s.%s %zu %zu\n", "logos_ledger_Posted_event_t", "key", offsetof(logos_ledger_Posted_event_t, key), sizeof(((logos_ledger_Posted_event_t *)0)->key));
    printf("member %s.%s %zu %zu\n", "logos_ledger_Posted_event_t", "total", offsetof(logos_ledger_Posted_event_t, total), sizeof(((logos_ledger_Posted_event_t *)0)->total));
    return 0;
}
