// Check only the disposable role fixture. Never create, truncate or print protected data.
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <unistd.h>

static const char *denial(const char *path, int flags) {
    int fd = open(path, flags);
    if (fd >= 0) {
        close(fd);
        return NULL;
    }
    switch (errno) {
        case ENOENT: return "ENOENT";
        case EACCES: return "EACCES";
        case EPERM: return "EPERM";
        case EROFS: return flags == O_WRONLY ? "EROFS" : NULL;
        default: return NULL;
    }
}

int main(int argc, char **argv) {
    if (argc != 3) return 2;
    int rd = open(argv[1], O_RDONLY);
    int wr = open(argv[1], O_WRONLY);
    if (rd < 0 || wr < 0) return 3;
    close(rd);
    close(wr);
    const char *read_error = denial(argv[2], O_RDONLY);
    const char *write_error = denial(argv[2], O_WRONLY);
    if (!read_error || !write_error) return 4;
    printf("%s read=%s write=%s\n", argv[2], read_error, write_error);
    return 0;
}
