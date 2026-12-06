#include <stddef.h>

void *malloc(size_t size);
void free(void *ptr);
void *realloc(void *ptr, size_t size);
void *calloc(size_t nmemb, size_t size);

void exit(int status);
_Noreturn void abort(void);

int atoi(const char *nptr);
double atof(const char *nptr);
int abs(int j);

int system(const char *command);
char *getenv(const char *name);

double strtod(const char *s, char **end);
