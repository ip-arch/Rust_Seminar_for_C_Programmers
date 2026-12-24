#include <stdio.h>

struct Student {
    int id;
    double score;
    const char *name;
};

int main(void)
{
    struct Student students[] = {
        {101, 88.5, "Sato"},
        {102, 76.0, "Suzuki"},
        {103, 92.5, "Tanaka"}
    };

    printf("%s\n", students[0].name);
}