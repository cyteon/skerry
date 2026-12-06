#include "printf.h"
#define BUFSIZ 1024

typedef struct FILE FILE;

extern FILE *stdin;
extern FILE *stdout;
extern FILE *stderr;

#define EOF (-1)
#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2

int fprintf(FILE *file, const char *format, ...);
int vfprintf(FILE *file, const char *format, va_list va);
int sscanf(const char *str, const char *format, ...);

FILE *fopen(const char *path, const char *mode);
int fclose(FILE *file);
size_t fread(void *ptr, size_t size, size_t n, FILE *file);
size_t fwrite(const void *ptr, size_t size, size_t n, FILE *file);
int fseek(FILE *file, long offset, int whence);
long ftell(FILE *file);
int fflush(FILE *file);
int remove(const char *path);
int rename(const char *oldpath, const char *newpath);

int puts(const char *s);
int putchar(int c);
void _putchar(char c);

int getc(FILE *file);
int feof(FILE *file);
int ferror(FILE *file);
FILE *freopen(const char *path, const char *mode, FILE *file);
