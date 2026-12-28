// minihttp — client HTTP minimal (sockets BSD) pour Android.
// Exporte : const char* mini_http_get(const char* url)
// Retour : "CODE|BODY" alloué par malloc (copié par juv).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/socket.h>
#include <sys/time.h>
#include <netdb.h>

static char *xstrdup(const char *s) {
    size_t n = strlen(s) + 1;
    char *p = malloc(n);
    if (p) memcpy(p, s, n);
    return p;
}

static int dial(const char *host, int port) {
    struct addrinfo hints, *res = NULL, *rp;
    memset(&hints, 0, sizeof hints);
    hints.ai_family = AF_UNSPEC;
    hints.ai_socktype = SOCK_STREAM;
    char ps[8];
    snprintf(ps, sizeof ps, "%d", port);
    if (getaddrinfo(host, ps, &hints, &res) != 0 || !res) return -1;
    int fd = -1;
    for (rp = res; rp; rp = rp->ai_next) {
        fd = socket(rp->ai_family, rp->ai_socktype, rp->ai_protocol);
        if (fd < 0) continue;
        struct timeval tv;
        tv.tv_sec = 5; tv.tv_usec = 0;
        setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, sizeof tv);
        setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &tv, sizeof tv);
        if (connect(fd, rp->ai_addr, rp->ai_addrlen) == 0) break;
        close(fd); fd = -1;
    }
    freeaddrinfo(res);
    return fd;
}

const char *mini_http_get(const char *url) {
    const char *p = strstr(url, "://");
    if (!p) return xstrdup("ERR|bad url");
    p += 3;
    const char *slash = strchr(p, '/');
    const char *path = slash ? slash : "/";
    int hlen = slash ? (int)(slash - p) : (int)strlen(p);
    char host[256];
    if (hlen > 255) hlen = 255;
    memcpy(host, p, (size_t)hlen); host[hlen] = 0;
    int port = 80;
    char *colon = strrchr(host, ':');
    if (colon) { *colon = 0; port = atoi(colon + 1); }
    if (!host[0]) return xstrdup("ERR|no host");
    int fd = dial(host, port);
    if (fd < 0) return xstrdup("ERR|connect failed");
    char req[1200];
    int rl = snprintf(req, sizeof req,
        "GET %s HTTP/1.0\r\nHost: %s\r\nUser-Agent: juv-mini/1.0\r\nConnection: close\r\n\r\n",
        path, host);
    if (rl <= 0 || send(fd, req, (size_t)rl, 0) < 0) {
        close(fd); return xstrdup("ERR|send failed");
    }
    size_t cap = 65536, len = 0;
    char *buf = malloc(cap);
    if (!buf) { close(fd); return xstrdup("ERR|oom"); }
    for (;;) {
        if (len + 2048 > cap) {
            cap *= 2;
            char *nb = realloc(buf, cap);
            if (!nb) { free(buf); close(fd); return xstrdup("ERR|oom"); }
            buf = nb;
        }
        ssize_t r = recv(fd, buf + len, cap - len - 1, 0);
        if (r <= 0) break;
        len += (size_t)r;
    }
    close(fd);
    buf[len] = 0;
    char *body = strstr(buf, "\r\n\r\n");
    if (body) body += 4;
    else { body = strstr(buf, "\n\n"); body = body ? body + 2 : buf; }
    int code = 0;
    if (buf[0] == 'H') sscanf(buf, "HTTP/%*d.%*d %d", &code);
    size_t bl = strlen(body);
    char *out = malloc(bl + 32);
    if (!out) { free(buf); return xstrdup("ERR|oom"); }
    snprintf(out, bl + 32, "%d|%s", code, body);
    free(buf);
    return out;
}
