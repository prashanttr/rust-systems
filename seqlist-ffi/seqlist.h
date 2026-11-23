#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
typedef struct SeqQueue SeqQueue;
SeqQueue *seq_queue_new(void);
void seq_queue_free(SeqQueue *q);
void seq_queue_push_back(SeqQueue *q, int64_t value);
bool seq_queue_pop_front(SeqQueue *q, int64_t *out);
size_t seq_queue_len(const SeqQueue *q);
