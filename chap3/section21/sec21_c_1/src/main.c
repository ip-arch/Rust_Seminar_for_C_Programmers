#include <stdio.h>
#include <string.h>

typedef struct {
    const char *name;
    int score;
} ScoreEntry;

const int *find_score(
    const ScoreEntry *table,
    size_t len,
    const char *name)
{
    for (size_t i = 0; i < len; i++) {
        if (strcmp(table[i].name, name) == 0) {
            return &table[i].score;
        }
    }
    return NULL;
}

int main(void)
{
    ScoreEntry table[] = {
        {"Alice", 90},
        {"Bob", 75},
        {"Carol", 88},
    };
    const int *s = find_score(table, 3, "Bob");
    if (s != NULL) {
        printf("Bob = %d\n", *s);
    } else {
        printf("not found\n");
    }
    return 0;
}