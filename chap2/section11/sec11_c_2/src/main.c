#include <stdio.h>

int main(void) {
    int code = 200;
    switch (code) {
        case 200:
            printf("OK\n");
            break;
        case 404:
            printf("Not Found\n");
            break;
        case 500:
        case 502:
        case 503:
            printf("Server Error\n");
            break;
        default:
            printf("Other Status\n");
            break;
    }
    return 0;
}