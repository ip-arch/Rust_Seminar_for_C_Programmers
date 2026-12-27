#include <stdio.h>
#include <stdlib.h>
#include <errno.h>

int parse_positive(const char *s, int *out)
{
    if (s == NULL || out == NULL || *s == '\0') {
        return -1;
    }
    errno = 0;
    char *end = NULL;
    long v = strtol(s, &end, 10);
    if (errno != 0 || *end != '\0' || v <= 0 || v > 1000000) {
        return -2;
    }
    *out = (int)v;
    return 0;
}

int main(void)
{
    int value = 0;
    int rc = parse_positive("abc", &value);
    if (rc == 0) {
        printf("value = %d\n", value);
    } else {
        printf("error code = %d\n", rc);
    }
    return 0;
}