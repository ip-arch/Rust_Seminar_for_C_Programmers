#include <stdio.h>

int main(void) {
	int count = 0;
	
	while (1) {
	    count++;
	    printf("count = %d\n", count);
	    if (count == 5) {
	        break;
	    }
	}
	return 0;
}