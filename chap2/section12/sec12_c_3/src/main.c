#include <stdio.h>
int main(void) {
	int number = 3;
	
	while (number != 0) {
	    printf("%d!\n", number);
	    number--;
	}
	
	printf("発射！\n");
	return 0;
}