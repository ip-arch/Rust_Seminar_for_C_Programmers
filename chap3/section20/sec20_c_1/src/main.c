#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    size_t cap = 2;   // 確保済みの要素数
    size_t len = 0;   // 実際に格納した要素数
    int *buf = (int *)malloc(cap * sizeof(int));
    if (buf == NULL) {
        return 1;
    }
    int inputs[] = {10, 20, 30};
    for (size_t i = 0; i < 3; i++) {
        if (len == cap) {
            cap *= 2;
            int *next = (int *)realloc(buf, cap * sizeof(int));
            if (next == NULL) {
                free(buf);
                return 1;
            }
            buf = next;
        }
        buf[len++] = inputs[i];
    }
    for (size_t i = 0; i < len; i++) {
        printf("buf[%zu] = %d\n", i, buf[i]);
    }
    free(buf);
    return 0;
}