#include <stdio.h>
#include <string.h>

int main() {
  static const char input_a[] = {
#embed "../input.txt"
  };
  char *input = strtok(*input_a, '\n');

  printf("%s", input);
}
