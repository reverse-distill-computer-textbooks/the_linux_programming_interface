/* Original, isolated Linux lab: queued bytes survive writer closure. */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/epoll.h>
#include <unistd.h>

#define REQUIRE(expr) do { \
    if (!(expr)) { fprintf(stderr, "failed: %s\n", #expr); return EXIT_FAILURE; } \
} while (0)

static int wait_ready(int ep, struct epoll_event *observed, int milliseconds) {
    int result;
    do { result = epoll_wait(ep, observed, 1, milliseconds); }
    while (result == -1 && errno == EINTR);
    return result;
}

int main(void) {
    int ends[2];
    REQUIRE(pipe2(ends, O_CLOEXEC | O_NONBLOCK) == 0);
    int ep = epoll_create1(EPOLL_CLOEXEC);
    REQUIRE(ep >= 0);
    struct epoll_event interest = {.events = EPOLLIN, .data.fd = ends[0]};
    struct epoll_event event;
    REQUIRE(epoll_ctl(ep, EPOLL_CTL_ADD, ends[0], &interest) == 0);
    REQUIRE(wait_ready(ep, &event, 0) == 0);
    char data[8];
    REQUIRE(read(ends[0], data, sizeof data) == -1 && errno == EAGAIN);
    REQUIRE(write(ends[1], "abc", 3) == 3);
    REQUIRE(wait_ready(ep, &event, 0) == 1);
    REQUIRE(event.data.fd == ends[0] && (event.events & EPOLLIN));
    REQUIRE(close(ends[1]) == 0);
    REQUIRE(wait_ready(ep, &event, 0) == 1);
    REQUIRE((event.events & (EPOLLIN | EPOLLHUP)) == (EPOLLIN | EPOLLHUP));
    REQUIRE(read(ends[0], data, sizeof data) == 3);
    REQUIRE(memcmp(data, "abc", 3) == 0);
    REQUIRE(wait_ready(ep, &event, 0) == 1);
    REQUIRE((event.events & EPOLLHUP) && !(event.events & EPOLLIN));
    REQUIRE(read(ends[0], data, sizeof data) == 0);
    REQUIRE(close(ends[0]) == 0);
    REQUIRE(close(ep) == 0);
    puts("empty -> readable -> readable and hung up -> EOF");
    return EXIT_SUCCESS;
}
