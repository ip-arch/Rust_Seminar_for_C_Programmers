#include <stdio.h>

int main(void)
{
    int number;
    printf("整数を入力してください: ");
    if (scanf("%d", &number) != 1) {
        printf("入力エラー\n");
        return 1;
    }
    printf("number = %d\n", number);
    return 0;
}