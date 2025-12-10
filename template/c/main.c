#include <stdio.h>

int main() {
  static const char input[] = {
#embed "../input.txt"
  };

  printf("%s", input);
}
