// The cmark side of each case. usage: bench CASE FILE ROUNDS
#include <cmark.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static uint64_t now(void) {
  struct timespec t;
  clock_gettime(CLOCK_MONOTONIC, &t);
  return (uint64_t)t.tv_sec * 1000000000u + (uint64_t)t.tv_nsec;
}

int main(int argc, char **argv) {
  if (argc != 4) return 2;
  FILE *f = fopen(argv[2], "rb");
  if (!f || fseek(f, 0, SEEK_END)) return 3;
  size_t n = (size_t)ftell(f);
  rewind(f);
  char *source = malloc(n);
  if (!source || fread(source, 1, n, f) != n) return 3;
  int rounds = atoi(argv[3]);
  char *html = NULL;
  uint64_t start = now();
  for (int i = 0; i < rounds; i++) {
    free(html);
    html = cmark_markdown_to_html(source, n, CMARK_OPT_UNSAFE);
  }
  uint64_t ns = now() - start, check = 0;
  size_t got = strlen(html);
  for (size_t i = 0; i < got; i++) check = check * 31 + (unsigned char)html[i];
  printf("{\"case\":\"%s\",\"rounds\":%d,\"ns\":%" PRIu64 ",\"got\":\"%zu\",\"check\":\"%" PRIu64 "\"}\n",
         argv[1], rounds, ns, got, check);
  return 0;
}
