// LEGACY (pre-N59) — stubs POSIX shm absents de bionic, pour les
// anciens libjuv.so qui referenceaient shm_open directement.
// Depuis N59, juv utilise memfd_create sous Android : plus besoin.
#include <fcntl.h>
int shm_open(const char *n, int f, int m) { return -1; }
int shm_unlink(const char *n) { return -1; }
