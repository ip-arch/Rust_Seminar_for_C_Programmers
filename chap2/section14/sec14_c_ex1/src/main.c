#include <stdio.h>

int clamp_score(int score) {
    if (score < 0) {
        return 0;
    }
    if (score > 100) {
        return 100;
    }
    return score;
}

int main(void) {
    printf("%d\n", clamp_score(-5));
    printf("%d\n", clamp_score(72));
    printf("%d\n", clamp_score(120));
    return 0;
}