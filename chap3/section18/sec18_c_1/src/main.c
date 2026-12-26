#include <stdio.h>

int find_index(int data[], int size, int value)
{
    for (int i = 0; i < size; i++) {
        if (data[i] == value) {
            return i;
        }
    }
    return -1;
}

int main(void)
{
    int data[] = {10, 20, 30, 40};
    int index = find_index(data, 4, 30);
    if (index != -1) {
        printf("見つかりました: %d\n", index);
    } else {
        printf("見つかりませんでした\n");
    }
    return 0;
}