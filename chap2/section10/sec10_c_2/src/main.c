#include <stdio.h>

int main(void)
{
    char buf[100];
    printf("文字列を入力してください: ");
    fgets(buf, sizeof(buf), stdin);
    printf("入力結果: %s", buf);
    return 0;
}