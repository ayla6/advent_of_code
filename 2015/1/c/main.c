#include <stdio.h>

int main() {
  static const char input[] = {
#embed "../input.txt"
  };

  {
    int floor = 0;
    const int size = sizeof(input);
    for (int i = 0; i < size; i++) {
      char c = input[i];
      if (c == '(') {
        floor++;
      } else {
        floor--;
      }
    }
    printf("Part 1: %d\n", floor);
  }

  {
    int floor = 0;
    const int size = sizeof(input);
    for (int i = 0; i < size; i++) {
      char c = input[i];
      if (c == '(') {
        floor++;
      } else {
        floor--;
      }

      if (floor < 0) {
        printf("Part 2: %d\n", i + 1);
        break;
      }
    }
  }
}
