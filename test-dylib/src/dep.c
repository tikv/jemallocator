#include <stdlib.h>

int dep_uses_malloc(void *(*allocator)(size_t)) {
    return allocator == malloc;
}

void* dep_malloc(size_t size) {
    return malloc(size);
}

void dep_free(void* ptr) {
    free(ptr);
}
