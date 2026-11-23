#include <stdio.h>
#include "seqlist.h"
int main(void) {
    SeqQueue *q = seq_queue_new();
    for (int64_t i = 1; i <= 3; i++) seq_queue_push_back(q, i * 10);
    printf("len = %zu\n", seq_queue_len(q));
    int64_t v;
    while (seq_queue_pop_front(q, &v)) printf("popped %lld\n", (long long)v);
    seq_queue_free(q);
    return 0;
}
