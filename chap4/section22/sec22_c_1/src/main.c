#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void)
{
    char *s = (char *)malloc(16);
    if (s == NULL) {
        return 1;
    }

    strcpy(s, "hello");
    printf("%s\n", s);

    free(s);

    // free(s) を忘れるとメモリリーク
    // もう一度 free(s) すると二重解放（未定義動作）
    // free(s) 後に printf("%s\n", s) とすると解放後参照

    return 0;
}