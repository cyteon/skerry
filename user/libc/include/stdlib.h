#include <stddef.h>

void *malloc(size_t size);
void free(void *ptr);
void *realloc(void *ptr, size_t size);
void *calloc(size_t nmemb, size_t size);

void exit(int status);

int atoi(const char *nptr);
double atof(const char *nptr);
int abs(int j);

int system(const char *command);
char *getenv(const char *name);
