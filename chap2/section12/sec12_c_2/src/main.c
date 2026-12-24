#include <stdio.h>

int main(void) {
	int count = 0;
	int result;
	
	while (1) {
	    count++;
	    if (count == 5) {
	        result = count * 2;
	        break;
	    }
	}
    printf("result = %d\n", result);
    return 0;
}