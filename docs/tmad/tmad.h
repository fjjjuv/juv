/* Lecteur TMAD v0 header-only (voir SPEC.md) — C99, zéro dépendance.
 *
 *   tmad_buf b;
 *   if (tmad_read("v.tmad", &b) == 0) {
 *       for (uint64_t i = 0; i < b.count; i++)
 *           printf("%lld\n", b.i64[i]);   // ou b.f64[i]
 *       tmad_free(&b);
 *   }
 * Retours : 0 ok, 1 io, 2 magic/type, 3 ndims, 4 tronqué, 5 alloc.
 */
#ifndef TMAD_H
#define TMAD_H

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define TMAD_MAGIC "TMAD1"
#define TMAD_MAX_DIMS 8

typedef struct {
    uint8_t dtype;                 /* 1 = i64, 2 = f64 */
    uint8_t ndims;
    uint64_t dims[TMAD_MAX_DIMS];
    uint64_t count;                /* produit des dims */
    void *data;                    /* éléments contigus */
    union { int64_t *i64; double *f64; };
} tmad_buf;

static uint64_t tmad_u64(const unsigned char *p) {
    uint64_t v;
    memcpy(&v, p, 8);
    return v; /* suppose little-endian (x86/ARM courants) */
}

static int tmad_read(const char *path, tmad_buf *out) {
    FILE *f = fopen(path, "rb");
    if (!f) return 1;
    fseek(f, 0, SEEK_END);
    long size = ftell(f);
    fseek(f, 0, SEEK_SET);
    if (size < 16) { fclose(f); return 2; }
    unsigned char *raw = malloc((size_t)size);
    if (!raw) { fclose(f); return 5; }
    if (fread(raw, 1, (size_t)size, f) != (size_t)size) {
        free(raw); fclose(f); return 1;
    }
    fclose(f);
    if (memcmp(raw, TMAD_MAGIC, 5) != 0) { free(raw); return 2; }
    out->dtype = raw[5];
    out->ndims = raw[6];
    if (out->dtype != 1 && out->dtype != 2) { free(raw); return 2; }
    if (out->ndims < 1 || out->ndims > TMAD_MAX_DIMS ||
        size < 8 + (long)out->ndims * 8) { free(raw); return 3; }
    out->count = 1;
    for (int i = 0; i < out->ndims; i++)
        out->count *= out->dims[i] = tmad_u64(raw + 8 + i * 8);
    long data = 8 + (long)out->ndims * 8;
    if (size - data < (long)(out->count * 8)) { free(raw); return 4; }
    out->data = raw;
    out->i64 = (int64_t *)(raw + data);
    return 0;
}

static void tmad_free(tmad_buf *b) { free(b->data); }

#endif /* TMAD_H */
